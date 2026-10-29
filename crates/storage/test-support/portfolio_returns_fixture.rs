#![allow(dead_code, unused_imports, clippy::duplicate_mod)]
#[path = "portfolio_aggregation_fixture.rs"]
mod aggregate_fixture;
#[path = "../../core/tests/support/portfolio_returns_fixture.rs"]
mod core_fixture;
#[path = "fx_reporting_fixture.rs"]
mod fx_fixture;
pub use core_fixture::{DAY, END, FROM, KNOWN, LATE, MID, context, evidence, id, pair};
use nanfeng_core::{events::Command, portfolio_projection::ProjectionActor, portfolio_returns::*};
use nanfeng_storage::{
    events, fx_rates, fx_reporting, portfolio_projection, portfolio_returns as store, securities,
    strict_returns,
    vault::{EncryptedDatabase, Migration},
};
pub fn human() -> ProjectionActor {
    ProjectionActor::Human { user_id: id(15000) }
}
pub fn request() -> PortfolioReturnRequest {
    core_fixture::fixture(None).0
}
pub fn cross_day_request() -> PortfolioReturnRequest {
    core_fixture::cross_day_fixture().0
}
pub fn fee_tax_request() -> PortfolioReturnRequest {
    core_fixture::fee_tax_request()
}
fn replace_text(value: &mut serde_json::Value, from: &str, to: &str) {
    match value {
        serde_json::Value::String(text) if text == from => *text = to.into(),
        serde_json::Value::Array(values) => {
            for value in values {
                replace_text(value, from, to);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                replace_text(value, from, to);
            }
        }
        _ => {}
    }
}
fn replace_json<T: serde::Serialize + serde::de::DeserializeOwned>(
    value: T,
    from: &str,
    to: &str,
) -> T {
    let mut json = serde_json::to_value(value).unwrap();
    replace_text(&mut json, from, to);
    serde_json::from_value(json).unwrap()
}
fn fee_tax_context(n: u32) -> nanfeng_core::events::AccountContext {
    let mut context = context(n);
    if n == 1 {
        context.currency = "USD".into();
    }
    context
}
fn prepare_mode(db: &mut EncryptedDatabase, cross_day: bool, fee_tax: bool) {
    let fx = if cross_day {
        core_fixture::cross_day_fx()
    } else {
        core_fixture::fx(false)
    };
    for r in fx.rates {
        fx_rates::save(db, &r).unwrap();
    }
    for c in fx.contexts {
        fx_reporting::save_context(db, &c, &human()).unwrap();
    }
    for n in 0..2 {
        let context = if fee_tax {
            fee_tax_context(n)
        } else {
            context(n)
        };
        let mut b = core_fixture::book(n);
        if fee_tax && n == 1 {
            for listing in &mut b.listing_versions {
                listing.currency = "USD".into();
            }
        }
        securities::create_catalog(db, b.catalog).unwrap();
        for e in b.evidence {
            securities::save_evidence(db, e).unwrap();
        }
        for v in b.instruments {
            securities::save_instrument(db, v).unwrap();
        }
        for v in b.listing_versions {
            securities::save_listing(db, v).unwrap();
        }
        fx_fixture::ready(db, &context);
        let h = if fee_tax && n == 1 {
            replace_json(core_fixture::holding(n), "EUR", "USD")
        } else {
            core_fixture::holding(n)
        };
        let mut c = h.command;
        c.expected_fingerprint = portfolio_projection::inspect(db, &c.request)
            .unwrap()
            .input_fingerprint;
        portfolio_projection::save_snapshot(db, &c, &human()).unwrap();
        let (j, mut s) = if fee_tax && n == 0 {
            core_fixture::fee_tax_native(n)
        } else if fee_tax {
            core_fixture::fee_tax_credit_native()
        } else if cross_day {
            core_fixture::cross_day_native(n)
        } else {
            core_fixture::native(n, None)
        };
        let mut seq = 0;
        for r in j.records() {
            let receipt = events::append(
                db,
                &Command {
                    context: context.clone(),
                    id: id(60000 + n * 10 + r.seq as u32),
                    events: vec![r.event.clone()],
                },
                || Ok(r.recorded_ms),
            )
            .unwrap();
            seq = receipt.sequences.last().unwrap().parse().unwrap();
        }
        s.analysis.balance.known_seq = seq;
        strict_returns::save(db, &s).unwrap();
        let q = nanfeng_core::fx_reporting::FxReportRequest {
            owner: id(15000),
            report_currency: "EUR".into(),
            at_ms: END,
            known_ms: KNOWN,
            max_fx_age_ms: 1000,
            holding_snapshots: vec![c.id],
            action_market_value_bindings: vec![],
            cash: vec![s.analysis.balance],
            returns: vec![nanfeng_core::fx_reporting::ReturnReference {
                context,
                report_id: s.analysis.id,
            }],
            paths: vec![],
        };
        let r = fx_reporting::inspect(db, &q).unwrap();
        if !cross_day || n == 0 {
            assert_eq!(
                r.status,
                nanfeng_core::fx_reporting::FxReportStatus::Ready,
                "{:?}",
                r.issues
            );
        }
        fx_reporting::save_snapshot(
            db,
            &fx_reporting::SaveSnapshot {
                id: id(51001 + n),
                request: q,
                expected_fingerprint: r.input_fingerprint,
                confirmed_ms: KNOWN + 1,
                reason: "Human confirmed synthetic account sources".into(),
            },
            &human(),
        )
        .unwrap();
    }
}
pub fn prepare(db: &mut EncryptedDatabase) {
    prepare_mode(db, false, false)
}
pub fn prepare_cross_day(db: &mut EncryptedDatabase) {
    prepare_mode(db, true, false)
}
pub fn prepare_fee_tax(db: &mut EncryptedDatabase) {
    prepare_mode(db, false, true)
}
pub fn transfer_command(db: &EncryptedDatabase) -> ConfirmTransfer {
    let pair = pair();
    ConfirmTransfer {
        id: id(51300),
        expected_fingerprint: store::preview_transfer(db, &pair)
            .unwrap()
            .input_fingerprint,
        pair,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed both settled legs".into(),
    }
}
pub fn fee_tax_transfer_command(db: &EncryptedDatabase) -> ConfirmTransfer {
    let mut pair = pair();
    pair.portfolio.members[1].context = fee_tax_context(1);
    pair.credit.currency = "USD".into();
    pair.zero_fees_confirmed = false;
    pair.fee_tax_legs = Some(
        transfer_fee_tax_legs(
            "USD",
            "100".parse().unwrap(),
            "2".parse().unwrap(),
            "3".parse().unwrap(),
        )
        .unwrap(),
    );
    ConfirmTransfer {
        id: id(51300),
        expected_fingerprint: store::preview_transfer(db, &pair)
            .unwrap()
            .input_fingerprint,
        pair,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed the settled principal and explicit debit fee and tax legs".into(),
    }
}
pub fn fee_tax_revision_command(db: &EncryptedDatabase) -> ConfirmTransferRevision {
    let mut replacement = fee_tax_transfer_command(db);
    replacement.id = id(51301);
    replacement.confirmed_ms = KNOWN + 3;
    replacement.reason = "Human confirmed the corrected fee and tax replacement binding".into();
    let request = TransferRevisionRequest {
        owner: id(15000),
        revoke_approval_id: id(51300),
        replacement: Some(replacement),
    };
    ConfirmTransferRevision {
        id: id(51310),
        expected_fingerprint: store::preview_transfer_revision(db, &request)
            .unwrap()
            .input_fingerprint,
        request,
        confirmed_ms: KNOWN + 3,
        reason: "Human atomically replaced the one fee and tax binding".into(),
    }
}
pub fn fee_tax_revised_request() -> PortfolioReturnRequest {
    let mut request = fee_tax_request();
    request.approval_ids = vec![id(51301)];
    for flow in &mut request.flows[..2] {
        flow.kind = BoundaryKind::Internal {
            approval_id: id(51301),
        };
    }
    request
}
pub fn revised_request() -> PortfolioReturnRequest {
    let mut q = request();
    q.approval_ids = vec![id(51301)];
    for flow in &mut q.flows[..2] {
        flow.kind = BoundaryKind::Internal {
            approval_id: id(51301),
        };
    }
    q
}
pub fn revision_command(db: &EncryptedDatabase) -> ConfirmTransferRevision {
    let mut replacement = transfer_command(db);
    replacement.id = id(51301);
    replacement.confirmed_ms = KNOWN + 3;
    replacement.reason = "Human confirmed corrected replacement binding".into();
    let request = TransferRevisionRequest {
        owner: id(15000),
        revoke_approval_id: id(51300),
        replacement: Some(replacement),
    };
    ConfirmTransferRevision {
        id: id(51310),
        expected_fingerprint: store::preview_transfer_revision(db, &request)
            .unwrap()
            .input_fingerprint,
        request,
        confirmed_ms: KNOWN + 3,
        reason: "Human revoked the old binding and replaced it atomically".into(),
    }
}
pub fn cross_day_transfer_command(db: &EncryptedDatabase) -> ConfirmTransfer {
    let pair = core_fixture::cross_day_pair();
    ConfirmTransfer {
        id: id(51300),
        expected_fingerprint: store::preview_transfer(db, &pair)
            .unwrap()
            .input_fingerprint,
        pair,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed both cross-day legs and the continuous transit asset".into(),
    }
}
pub fn command(db: &EncryptedDatabase, q: &PortfolioReturnRequest, n: u32) -> store::SaveSnapshot {
    store::SaveSnapshot {
        id: id(n),
        request: q.clone(),
        expected_fingerprint: store::inspect(db, q).unwrap().input_fingerprint,
        confirmed_ms: KNOWN + 3,
        reason: "Human reviewed portfolio valuation grid and flow boundary".into(),
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> store::PortfolioReturnSnapshot {
    prepare(db);
    let c = transfer_command(db);
    store::confirm_transfer(db, &c, &human()).unwrap();
    let c = command(db, &request(), 51400);
    store::save_snapshot(db, &c, &human()).unwrap()
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let (dir, mut db) = aggregate_fixture::database();
    let mut m = fx_fixture::migrations();
    m.extend([
        Migration {
            version: 18,
            name: "aggregate snapshots",
            sql: nanfeng_storage::portfolio_aggregation::FACT_SCHEMA,
        },
        Migration {
            version: 19,
            name: "aggregate cache",
            sql: nanfeng_storage::portfolio_aggregation::CACHE_SCHEMA,
        },
        Migration {
            version: 20,
            name: "portfolio return facts",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 21,
            name: "portfolio return cache",
            sql: store::CACHE_SCHEMA,
        },
    ]);
    db.migrate(&m).unwrap();
    (dir, db)
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM trade_executions),(SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM fx_reporting_snapshots),(SELECT COUNT(*) FROM portfolio_transfer_approvals),(SELECT COUNT(*) FROM portfolio_return_snapshots)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?]))).unwrap()
}
pub fn late_fx(db: &mut EncryptedDatabase) {
    let mut r = core_fixture::fx(false).rates.remove(1);
    r.id = id(51250);
    r.rate = Some("0.8".parse().unwrap());
    r.recorded_ms = KNOWN - 1;
    let c = fx_fixture::context(&r, 51251);
    fx_rates::save(db, &r).unwrap();
    fx_reporting::save_context(db, &c, &human()).unwrap();
}
pub fn append_account(db: &mut EncryptedDatabase) {
    fx_fixture::ready(
        db,
        &nanfeng_core::events::AccountContext {
            owner: id(15000),
            account: id(61999),
            currency: "USD".into(),
        },
    );
}
#[derive(serde::Serialize, serde::Deserialize)]
struct AggregateCursor {
    accounts: i64,
    currencies: i64,
    fx: i64,
    contexts: i64,
    snapshots: i64,
    trades: i64,
    cash: i64,
    positions: i64,
    returns: i64,
    #[serde(default)]
    term_deposits: i64,
    #[serde(default)]
    term_settlements: i64,
    #[serde(default)]
    term_maturity_revisions: i64,
    #[serde(default)]
    term_settlement_revisions: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    term_funding_revisions: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    term_settled_cash_corrections: i64,
}
fn is_zero(value: &i64) -> bool { *value == 0 }
#[derive(serde::Serialize, serde::Deserialize)]
struct Cursor {
    portfolio: AggregateCursor,
    transfers: i64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct ApprovalWire {
    cursor: AggregateCursor,
    approval: TransferApproval,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct RevisionWire {
    cursor: AggregateCursor,
    prior_transfers: i64,
    revision: TransferRevision,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SnapshotWire {
    cursor: Cursor,
    snapshot: store::PortfolioReturnSnapshot,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct CacheWire {
    cursor: Cursor,
    id: String,
    report: PortfolioReturnReport,
}
pub fn replace_approval(db: &mut EncryptedDatabase, approval: TransferApproval) {
    db.write(|tx| {
        let body: Vec<u8> = tx.query_row(
            "SELECT body_json FROM portfolio_transfer_approvals WHERE id=?1",
            [approval.command.id.clone()],
            |r| r.get(0),
        )?;
        let mut wire: ApprovalWire = serde_json::from_slice(&body).unwrap();
        wire.approval = approval;
        let body = serde_json::to_vec(&wire).unwrap();
        let ddl: String = tx.query_row(
            "SELECT sql FROM sqlite_schema WHERE name='portfolio_transfer_no_update'",
            [],
            |r| r.get(0),
        )?;
        tx.execute_batch("DROP TRIGGER portfolio_transfer_no_update")?;
        tx.execute(
            "UPDATE portfolio_transfer_approvals SET body_json=?1,body_sha256=?2 WHERE id=?3",
            rusqlite::params![
                body,
                nanfeng_core::research::bytes_hash(&body),
                wire.approval.command.id
            ],
        )?;
        tx.execute_batch(&ddl)?;
        Ok(())
    })
    .unwrap();
}
pub fn forge(db: &mut EncryptedDatabase, kind: &str) {
    db.write(|tx| {
        let (table, key, trigger) = match kind {
            "cache" => ("portfolio_return_cache", id(51450), None),
            "approval" => (
                "portfolio_transfer_approvals",
                id(51300),
                Some("portfolio_transfer_no_update"),
            ),
            _ => (
                "portfolio_return_snapshots",
                id(51400),
                Some("portfolio_return_no_update"),
            ),
        };
        let b: Vec<u8> = tx.query_row(
            &format!("SELECT body_json FROM {table} WHERE id=?1"),
            [&key],
            |r| r.get(0),
        )?;
        let b = match kind {
            "approval" => {
                let mut v: ApprovalWire = serde_json::from_slice(&b).unwrap();
                v.approval.confirmed_by = id(42);
                serde_json::to_vec(&v).unwrap()
            }
            "cache" => {
                let mut v: CacheWire = serde_json::from_slice(&b).unwrap();
                v.report.money_pnl = Some("999".parse().unwrap());
                serde_json::to_vec(&v).unwrap()
            }
            _ => {
                let mut v: SnapshotWire = serde_json::from_slice(&b).unwrap();
                if kind == "omission" {
                    let mut i = v.snapshot.report.inputs.clone();
                    i.approvals.clear();
                    let r =
                        nanfeng_core::portfolio_returns::calculate(&v.snapshot.command.request, &i);
                    v.snapshot.command.expected_fingerprint = r.input_fingerprint.clone();
                    v.snapshot.report = r;
                } else {
                    v.snapshot.report.money_pnl = Some("999".parse().unwrap());
                }
                serde_json::to_vec(&v).unwrap()
            }
        };
        let ddl = if let Some(trigger) = trigger {
            let ddl: String = tx.query_row(
                "SELECT sql FROM sqlite_schema WHERE name=?1",
                [trigger],
                |r| r.get(0),
            )?;
            tx.execute_batch(&format!("DROP TRIGGER {trigger}"))?;
            Some(ddl)
        } else {
            None
        };
        tx.execute(
            &format!("UPDATE {table} SET body_json=?1,body_sha256=?2 WHERE id=?3"),
            rusqlite::params![b, nanfeng_core::research::bytes_hash(&b), key],
        )?;
        if let Some(ddl) = ddl {
            tx.execute_batch(&ddl)?;
        }
        Ok(())
    })
    .unwrap();
}
pub fn forge_revision_actor(db: &mut EncryptedDatabase) {
    db.write(|tx| {
        let body: Vec<u8> = tx.query_row(
            "SELECT body_json FROM portfolio_transfer_approvals WHERE id=?1",
            [id(51310)],
            |r| r.get(0),
        )?;
        let mut wire: RevisionWire = serde_json::from_slice(&body).unwrap();
        wire.revision.confirmed_by = id(42);
        let body = serde_json::to_vec(&wire).unwrap();
        let ddl: String = tx.query_row(
            "SELECT sql FROM sqlite_schema WHERE name='portfolio_transfer_no_update'",
            [],
            |r| r.get(0),
        )?;
        tx.execute_batch("DROP TRIGGER portfolio_transfer_no_update")?;
        tx.execute(
            "UPDATE portfolio_transfer_approvals SET body_json=?1,body_sha256=?2 WHERE id=?3",
            rusqlite::params![body, nanfeng_core::research::bytes_hash(&body), id(51310)],
        )?;
        tx.execute_batch(&ddl)?;
        Ok(())
    })
    .unwrap();
}
