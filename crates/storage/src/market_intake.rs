//! Local input archive and human-acknowledged snapshots. No financial commands or network.
use crate::{
    fund_nav, market_prices, market_sessions, securities,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{market_intake::*, research::bytes_hash};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("market_intake_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("market_intake_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] IntakeError),
    #[error(transparent)]
    Price(#[from] market_prices::MarketPriceStoreError),
    #[error(transparent)]
    Session(#[from] market_sessions::MarketSessionStoreError),
    #[error(transparent)]
    Nav(#[from] fund_nav::StoreError),
    #[error("market input, canonical source, snapshot or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
type Scope = (String, String, String, u32);
struct History {
    rows: Vec<(i64, MarketFact)>,
    inputs: Vec<MarketRecord>,
    snapshots: Vec<MarketSnapshot>,
}
fn scope(q: &MarketQuery) -> Scope {
    (
        q.owner.clone(),
        q.catalog.clone(),
        q.listing.clone(),
        q.listing_revision,
    )
}
fn verify_sources(cn: &Connection, s: &MarketSnapshot) -> Result<()> {
    let q = &s.command.query;
    let prices = if s
        .view
        .records
        .iter()
        .any(|r| matches!(r.observation, Some(Observation::Quote(_))))
    {
        market_prices::validated_list(cn, &q.catalog, &q.listing, q.listing_revision)?
    } else {
        vec![]
    };
    let sessions = if s
        .view
        .records
        .iter()
        .any(|r| matches!(r.observation, Some(Observation::Session(_))))
    {
        market_sessions::validated_list(cn, &q.catalog, &q.listing, q.listing_revision)?
    } else {
        vec![]
    };
    let navs = if s
        .view
        .records
        .iter()
        .any(|r| matches!(r.observation, Some(Observation::Nav(_))))
    {
        fund_nav::list_connection(cn, &q.catalog, &s.view.instrument.id, &q.currency)?
    } else {
        vec![]
    };
    for r in &s.view.records {
        let found = match &r.observation {
            Some(Observation::Quote(v)) => prices.contains(v),
            Some(Observation::Session(v)) => sessions.contains(v),
            Some(Observation::Nav(v)) => navs.contains(v),
            None => false,
        };
        if !found {
            return Err(StoreError::Invalid);
        }
    }
    Ok(())
}
fn history(cn: &Connection, scope: &Scope) -> Result<History> {
    let rows=cn.prepare("SELECT seq,id,kind,recorded_ms,fact_json,fact_sha256 FROM market_intake_facts WHERE owner=?1 AND catalog=?2 AND listing=?3 AND listing_revision=?4 ORDER BY seq")?.query_map(params![scope.0,scope.1,scope.2,scope.3],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let book = securities::load_book(cn, &scope.1)
        .map_err(|_| StoreError::Invalid)?
        .snapshot();
    let mut out = History {
        rows: vec![],
        inputs: vec![],
        snapshots: vec![],
    };
    for (seq, id, kind, time, bytes, hash) in rows {
        let f: MarketFact = serde_json::from_slice(&bytes)?;
        if seq <= 0
            || bytes_hash(&bytes) != hash
            || serde_json::to_vec(&f)? != bytes
            || f.id() != id
            || f.kind() != kind
            || f.recorded_ms() != time
            || f.scope() != (&scope.0, &scope.1, &scope.2, scope.3)
        {
            return Err(StoreError::Invalid);
        }
        match &f {
            MarketFact::Input(r) => {
                validate_record(r)?;
                out.inputs.push(r.as_ref().clone());
            }
            MarketFact::Snapshot(s) => {
                // Replay the complete input prefix, including rejected/conflicting records.
                // Later backdated arrivals cannot rewrite an earlier acknowledged snapshot.
                validate_snapshot(
                    &participating(cn, &out.inputs, s.command.query.known_at_ms)?,
                    &book,
                    s,
                )?;
                verify_sources(cn, s)?;
                out.snapshots.push(s.as_ref().clone());
            }
        }
        out.rows.push((seq, f));
    }
    Ok(out)
}
fn read_snapshot<T>(
    db: &EncryptedDatabase,
    read: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    db.read(|cn| {
        // Share an existing frozen read snapshot without ending its transaction.
        let tx = if cn.is_autocommit() { Some(cn.unchecked_transaction()?) } else { None };
        let out = read(cn);
        if let Some(tx) = tx { tx.commit()?; }
        Ok(out)
    })?
}
fn insert(cn: &Connection, f: &MarketFact) -> Result<()> {
    let b = serde_json::to_vec(f)?;
    let s = f.scope();
    cn.execute("INSERT INTO market_intake_facts(id,owner,catalog,listing,listing_revision,kind,recorded_ms,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![f.id(),s.0,s.1,s.2,s.3,f.kind(),f.recorded_ms(),b,bytes_hash(&b)])?;
    Ok(())
}
fn locate(cn: &Connection, id: &str) -> Result<Option<MarketFact>> {
    let s = cn
        .query_row(
            "SELECT owner,catalog,listing,listing_revision FROM market_intake_facts WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    if let Some(s) = s {
        Ok(history(cn, &s)?
            .rows
            .into_iter()
            .find(|(_, f)| f.id() == id)
            .map(|(_, f)| f))
    } else {
        Ok(None)
    }
}
pub fn archive_input(
    db: &mut EncryptedDatabase,
    req: &InputRequest,
    raw: &[u8],
) -> Result<MarketRecord> {
    archive_with_checkpoint(db, req, raw, || {})
}
#[doc(hidden)]
pub fn archive_with_checkpoint(
    db: &mut EncryptedDatabase,
    req: &InputRequest,
    raw: &[u8],
    checkpoint: impl FnOnce(),
) -> Result<MarketRecord> {
    let r = ingest(req, raw)?;
    db.write_domain(|tx| {
        if let Some(f) = locate(tx, &req.id)? {
            return match f {
                MarketFact::Input(old) if *old == r => Ok(r),
                _ => Err(StoreError::Invalid),
            };
        }
        insert(tx, &MarketFact::Input(Box::new(r.clone())))?;
        checkpoint();
        Ok(r)
    })
}
pub(crate) fn input_connection(cn: &Connection, id: &str) -> Result<MarketRecord> {
    let (kind, time, b, h): (String, i64, Vec<u8>, String) = cn.query_row(
        "SELECT kind,recorded_ms,fact_json,fact_sha256 FROM market_intake_facts WHERE id=?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    let f: MarketFact = serde_json::from_slice(&b)?;
    if f.id() != id
        || f.kind() != kind
        || f.recorded_ms() != time
        || bytes_hash(&b) != h
        || serde_json::to_vec(&f)? != b
    {
        return Err(StoreError::Invalid);
    }
    match f {
        MarketFact::Input(r) => {
            validate_record(&r)?;
            Ok(*r)
        }
        _ => Err(StoreError::Invalid),
    }
}
pub(crate) fn reviewed_prefix(
    db: &EncryptedDatabase,
    q: &MarketQuery,
    input_end: i64,
    decision_end: i64,
) -> Result<Vec<crate::market_review::ReviewedInput>> {
    let mut rows = reviewed_inputs(db, q)?;
    let (ids, decisions) = db.read(|cn| {
        let ids = cn
            .prepare("SELECT id FROM market_intake_facts WHERE seq<=?1")?
            .query_map([input_end], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<std::collections::BTreeSet<_>, _>>()?;
        let decisions = cn
            .prepare("SELECT id FROM market_input_decisions WHERE seq<=?1")?
            .query_map([decision_end], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<std::collections::BTreeSet<_>, _>>()?;
        Ok((ids, decisions))
    })?;
    rows.retain(|r| ids.contains(&r.input.request.id));
    for r in &mut rows {
        r.decisions.retain(|d| decisions.contains(&d.id));
        r.excluded = r
            .decisions
            .last()
            .is_some_and(|d| d.choice == crate::market_review::Choice::Exclude);
    }
    Ok(rows)
}
fn participating(
    cn: &Connection,
    inputs: &[MarketRecord],
    known: i64,
) -> Result<Vec<MarketRecord>> {
    Ok(crate::market_review::reviewed(cn, inputs, known)
        .map_err(|_| StoreError::Invalid)?
        .into_iter()
        .filter(|r| !r.excluded)
        .map(|r| r.input)
        .collect())
}
pub fn reviewed_inputs(
    db: &EncryptedDatabase,
    q: &MarketQuery,
) -> Result<Vec<crate::market_review::ReviewedInput>> {
    read_snapshot(db, |cn| {
        let h = history(cn, &scope(q))?;
        crate::market_review::reviewed(cn, &h.inputs, q.known_at_ms)
            .map_err(|_| StoreError::Invalid)
    })
}
pub(crate) struct ReviewedPage {
    pub total: usize,
    pub items: Vec<crate::market_review::ReviewedInput>,
    pub has_more: bool,
}
struct ExplicitSelectionAudit {
    total: usize,
    selected: Vec<MarketRecord>,
    proof: nanfeng_core::market_intake::UnselectedInputProof,
}

fn audited_explicit_selection(cn: &Connection, q: &MarketQuery) -> Result<ExplicitSelectionAudit> {
    let ids = q.input_ids.as_ref().ok_or(StoreError::Invalid)?;
    let wanted: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
    if wanted.len() != ids.len()
        || wanted.len() > 256
        || wanted
            .iter()
            .any(|id| !nanfeng_core::identity::valid_id(id))
    {
        return Err(StoreError::Invalid);
    }
    let mut latest = std::collections::BTreeMap::new();
    for decision in crate::market_review::history(cn).map_err(|_| StoreError::Invalid)? {
        if decision.recorded_ms <= q.known_at_ms {
            latest.insert(decision.input_id, decision.choice);
        }
    }
    let mut statement = cn.prepare(
        "SELECT seq,id,kind,recorded_ms,fact_json,fact_sha256 \
         FROM market_intake_facts \
         WHERE owner=?1 AND catalog=?2 AND listing=?3 AND listing_revision=?4 AND kind='input' \
         ORDER BY id",
    )?;
    let mut rows = statement.query(params![q.owner, q.catalog, q.listing, q.listing_revision])?;
    let mut total = 0usize;
    let mut selected = Vec::with_capacity(wanted.len());
    let mut builder = nanfeng_core::market_intake::UnselectedInputProof::builder();
    while let Some(row) = rows.next()? {
        let seq: i64 = row.get(0)?;
        let id: String = row.get(1)?;
        let kind: String = row.get(2)?;
        let recorded_ms: i64 = row.get(3)?;
        let bytes: Vec<u8> = row.get(4)?;
        let hash: String = row.get(5)?;
        let fact: MarketFact = serde_json::from_slice(&bytes)?;
        if seq <= 0
            || bytes_hash(&bytes) != hash
            || serde_json::to_vec(&fact)? != bytes
            || fact.id() != id
            || fact.kind() != kind
            || fact.recorded_ms() != recorded_ms
            || fact.scope() != (&q.owner, &q.catalog, &q.listing, q.listing_revision)
        {
            return Err(StoreError::Invalid);
        }
        let MarketFact::Input(record) = fact else {
            return Err(StoreError::Invalid);
        };
        validate_record(&record)?;
        let request = &record.request;
        if request.received_ms <= q.known_at_ms
            && (request.source.kind == q.kind
                || (q.kind == DataKind::Quote && request.source.kind == DataKind::Session))
            && !matches!(
                latest.get(&request.id),
                Some(crate::market_review::Choice::Exclude)
            )
        {
            total = total.checked_add(1).ok_or(StoreError::Invalid)?;
            if wanted.contains(&request.id) {
                selected.push(*record);
            } else {
                builder.push(&request.id)?;
            }
        }
    }
    if selected.len() != wanted.len() {
        return Err(StoreError::Invalid);
    }
    Ok(ExplicitSelectionAudit {
        total,
        selected,
        proof: builder.finish(),
    })
}

// The candidate directory must audit the entire immutable input prefix, but it
// must not copy that prefix merely to show one page.  Snapshot replay remains
// owned by `inspect`/`confirm`; this seam only exposes reviewed candidates.
pub(crate) fn reviewed_inputs_page(
    db: &EncryptedDatabase,
    q: &MarketQuery,
    after: Option<&str>,
    limit: usize,
) -> Result<ReviewedPage> {
    read_snapshot(db, |cn| {
        // Preserve the old all-workspace review-chain integrity gate.  The
        // input prefix itself is deliberately not collected below.
        crate::market_review::history(cn).map_err(|_| StoreError::Invalid)?;
        let mut statement = cn.prepare(
            "SELECT seq,id,kind,recorded_ms,fact_json,fact_sha256 \
             FROM market_intake_facts \
             WHERE owner=?1 AND catalog=?2 AND listing=?3 AND listing_revision=?4 AND kind='input' \
             ORDER BY id",
        )?;
        let mut rows =
            statement.query(params![q.owner, q.catalog, q.listing, q.listing_revision])?;
        let mut total = 0usize;
        let mut records = Vec::with_capacity(limit.saturating_add(1));
        while let Some(row) = rows.next()? {
            let seq: i64 = row.get(0)?;
            let id: String = row.get(1)?;
            let kind: String = row.get(2)?;
            let recorded_ms: i64 = row.get(3)?;
            let bytes: Vec<u8> = row.get(4)?;
            let hash: String = row.get(5)?;
            let fact: MarketFact = serde_json::from_slice(&bytes)?;
            if seq <= 0
                || bytes_hash(&bytes) != hash
                || serde_json::to_vec(&fact)? != bytes
                || fact.id() != id
                || fact.kind() != kind
                || fact.recorded_ms() != recorded_ms
                || fact.scope() != (&q.owner, &q.catalog, &q.listing, q.listing_revision)
            {
                return Err(StoreError::Invalid);
            }
            let MarketFact::Input(record) = fact else {
                return Err(StoreError::Invalid);
            };
            validate_record(&record)?;
            let request = &record.request;
            if request.received_ms <= q.known_at_ms
                && (request.source.kind == q.kind
                    || (q.kind == DataKind::Quote && request.source.kind == DataKind::Session))
            {
                total = total.checked_add(1).ok_or(StoreError::Invalid)?;
                if after.is_none_or(|cursor| request.id.as_str() > cursor) && records.len() <= limit
                {
                    records.push(*record);
                }
            }
        }
        drop(rows);
        drop(statement);
        let has_more = records.len() > limit;
        records.truncate(limit);
        let items = records
            .iter()
            .map(|record| {
                crate::market_review::reviewed_for_input(cn, record, q.known_at_ms)
                    .map_err(|_| StoreError::Invalid)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(ReviewedPage {
            total,
            items,
            has_more,
        })
    })
}
pub fn load_input(db: &EncryptedDatabase, id: &str) -> Result<MarketRecord> {
    read_snapshot(db, |cn| match locate(cn, id)? {
        Some(MarketFact::Input(r)) => Ok(*r),
        _ => Err(StoreError::Invalid),
    })
}
pub(crate) fn load_snapshot_connection(cn: &Connection, id: &str) -> Result<MarketSnapshot> {
    match locate(cn, id)? {
        Some(MarketFact::Snapshot(s)) => Ok(*s),
        _ => Err(StoreError::Invalid),
    }
}
pub fn load_snapshot(db: &EncryptedDatabase, id: &str) -> Result<MarketSnapshot> {
    read_snapshot(db, |cn| match locate(cn, id)? {
        Some(MarketFact::Snapshot(s)) => Ok(*s),
        _ => Err(StoreError::Invalid),
    })
}
pub(crate) fn find_snapshot(db: &EncryptedDatabase, id: &str) -> Result<Option<MarketSnapshot>> {
    read_snapshot(db, |cn| match locate(cn, id)? {
        Some(MarketFact::Snapshot(s)) => Ok(Some(*s)),
        None => Ok(None),
        _ => Err(StoreError::Invalid),
    })
}
pub(crate) fn post_action_snapshot_prefix(
    db: &EncryptedDatabase, view: &MarketView, end: i64,
) -> Result<Option<String>> {
    read_snapshot(db, |cn| {
        let ids = cn.prepare("SELECT id FROM market_intake_facts WHERE owner=?1 AND catalog=?2 AND listing=?3 AND listing_revision=?4 AND kind='snapshot' AND seq<=?5 AND recorded_ms<=?6 ORDER BY seq DESC")?
            .query_map(params![view.query.owner, view.query.catalog, view.query.listing, view.query.listing_revision, end, view.query.known_at_ms], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for id in ids {
            let snapshot = load_snapshot_connection(cn, &id)?;
            if snapshot.command.quote_action_basis == QuoteActionBasis::PostCorporateActions
                && snapshot.command.query.target_ms == view.query.target_ms
                && snapshot.command.query.currency == view.query.currency
                && snapshot.view.selected_ids == view.selected_ids
                && snapshot.view.value == view.value && snapshot.view.effective_ms == view.effective_ms
                && !snapshot.view.blocked {
                return Ok(Some(id));
            }
        }
        Ok(None)
    })
}
fn source(cn: &Connection, q: &MarketQuery) -> Result<MarketView> {
    let h = history(cn, &scope(q))?;
    let b = securities::load_book(cn, &q.catalog)
        .map_err(|_| StoreError::Invalid)?
        .snapshot();
    let reviewed = crate::market_review::reviewed(cn, &h.inputs, q.known_at_ms)
        .map_err(|_| StoreError::Invalid)?;
    let participating: Vec<_> = reviewed
        .into_iter()
        .filter(|r| !r.excluded)
        .map(|r| r.input)
        .collect();
    Ok(preview(&participating, &b, q)?)
}
pub fn inspect(db: &EncryptedDatabase, q: &MarketQuery) -> Result<MarketView> {
    read_snapshot(db, |cn| {
        if q.input_ids.is_none() {
            return source(cn, q);
        }
        let audit = audited_explicit_selection(cn, q)?;
        if audit.total <= 65_536 {
            return source(cn, q);
        }
        let book = securities::load_book(cn, &q.catalog)
            .map_err(|_| StoreError::Invalid)?
            .snapshot();
        nanfeng_core::market_intake::preview_audited_explicit_selection(
            &audit.selected,
            &book,
            q,
            audit.proof,
        )
        .map_err(StoreError::Domain)
    })
}
pub fn confirm_snapshot(
    db: &mut EncryptedDatabase,
    cmd: &ConfirmMarket,
    actor: &MarketActor,
) -> Result<MarketSnapshot> {
    confirm_with_checkpoint(db, cmd, actor, |_| {})
}
#[doc(hidden)]
pub fn confirm_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &ConfirmMarket,
    actor: &MarketActor,
    checkpoint: impl FnMut(usize),
) -> Result<MarketSnapshot> {
    confirm_guarded_inner(db, cmd, actor, None, checkpoint)
}
pub(crate) fn current_prefix(cn: &Connection) -> std::result::Result<[i64; 2], rusqlite::Error> {
    Ok([
        cn.query_row(
            "SELECT COALESCE(max(seq),0) FROM market_intake_facts",
            [],
            |r| r.get(0),
        )?,
        cn.query_row(
            "SELECT COALESCE(max(seq),0) FROM market_input_decisions",
            [],
            |r| r.get(0),
        )?,
    ])
}
pub(crate) fn confirm_snapshot_guarded(
    db: &mut EncryptedDatabase,
    cmd: &ConfirmMarket,
    actor: &MarketActor,
    prefix: [i64; 2],
) -> Result<MarketSnapshot> {
    confirm_guarded_inner(db, cmd, actor, Some(prefix), |_| {})
}
fn confirm_guarded_inner(
    db: &mut EncryptedDatabase,
    cmd: &ConfirmMarket,
    actor: &MarketActor,
    prefix: Option<[i64; 2]>,
    mut checkpoint: impl FnMut(usize),
) -> Result<MarketSnapshot> {
    require_human(actor, &cmd.query.owner)?;
    db.write_domain(|tx| {
        if let Some(f) = locate(tx, &cmd.id)? {
            return match f {
                MarketFact::Snapshot(s) if s.command == *cmd => Ok(*s),
                _ => Err(StoreError::Invalid),
            };
        }
        if let Some(expected) = prefix {
            if current_prefix(tx)? != expected {
                return Err(StoreError::Invalid);
            }
        }
        let h = history(tx, &scope(&cmd.query))?;
        let book = securities::load_book(tx, &cmd.query.catalog)
            .map_err(|_| StoreError::Invalid)?
            .snapshot();
        let s = confirm(
            &participating(tx, &h.inputs, cmd.query.known_at_ms)?,
            &book,
            cmd,
            actor,
        )?;
        for (i, r) in s.view.records.iter().enumerate() {
            match &r.observation {
                Some(Observation::Quote(v)) => {
                    market_prices::save_tx(tx, v)?;
                }
                Some(Observation::Session(v)) => {
                    market_sessions::save_tx(tx, v)?;
                }
                Some(Observation::Nav(v)) => {
                    fund_nav::save_tx(tx, v)?;
                }
                None => return Err(StoreError::Invalid),
            }
            checkpoint(i);
        }
        insert(tx, &MarketFact::Snapshot(Box::new(s.clone())))?;
        checkpoint(s.view.records.len());
        Ok(s)
    })
}
pub fn refresh_preview(db: &mut EncryptedDatabase, q: &MarketQuery) -> Result<MarketView> {
    refresh_with_checkpoint(db, q, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    q: &MarketQuery,
    checkpoint: impl FnOnce(),
) -> Result<MarketView> {
    db.write_domain(|tx|{let v=source(tx,q)?;let qb=serde_json::to_vec(q)?;let b=serde_json::to_vec(&v)?;
        tx.execute("INSERT INTO market_intake_preview_cache VALUES(?1,?2,?3,?4) ON CONFLICT(query_key) DO UPDATE SET query_json=excluded.query_json,report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![bytes_hash(&qb),qb,b,bytes_hash(&b)])?;checkpoint();Ok(v)
    })
}
fn load_cache(cn: &Connection, q: &MarketQuery) -> Result<MarketView> {
    let qb = serde_json::to_vec(q)?;
    let(qbytes,b,h)=cn.query_row("SELECT query_json,report_json,report_sha256 FROM market_intake_preview_cache WHERE query_key=?1",[bytes_hash(&qb)],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?))).optional()?.ok_or(StoreError::Invalid)?;
    if qbytes != qb || bytes_hash(&b) != h {
        return Err(StoreError::Invalid);
    }
    let v: MarketView = serde_json::from_slice(&b)?;
    if serde_json::to_vec(&v)? != b || v != source(cn, q)? {
        return Err(StoreError::Invalid);
    }
    Ok(v)
}
pub fn load_preview(db: &EncryptedDatabase, q: &MarketQuery) -> Result<MarketView> {
    read_snapshot(db, |cn| load_cache(cn, q))
}
pub(crate) struct MarketAudit {
    pub inputs: u64,
    pub snapshots: u64,
    pub canonical: Vec<u8>,
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<MarketAudit> {
    let scopes=cn.prepare("SELECT DISTINCT owner,catalog,listing,listing_revision FROM market_intake_facts ORDER BY owner,catalog,listing,listing_revision")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let (mut rows, mut inputs, mut snapshots) = (vec![], 0, 0);
    for s in scopes {
        let h = history(cn, &s)?;
        inputs += h.inputs.len() as u64;
        snapshots += h.snapshots.len() as u64;
        rows.extend(h.rows)
    }
    rows.sort_by_key(|r| r.0);
    let mut canonical = b"nanfeng/market-intake-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&rows)?);
    Ok(MarketAudit {
        inputs,
        snapshots,
        canonical,
    })
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let rows = cn
        .prepare("SELECT query_key,query_json FROM market_intake_preview_cache ORDER BY query_key")?
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (k, qb) in &rows {
        let q: MarketQuery = serde_json::from_slice(qb)?;
        if bytes_hash(qb) != *k || serde_json::to_vec(&q)? != *qb {
            return Err(StoreError::Invalid);
        }
        reports.push(load_cache(cn, &q)?)
    }
    let mut canonical = b"nanfeng/market-intake-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&reports)?);
    Ok((rows.len() as u64, canonical))
}
