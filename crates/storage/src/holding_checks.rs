//! Source set comparison is separate from the cash reconciliation JSON contract.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
};
use nanfeng_core::{
    broker_csv,
    cash_reconciliation::{Reconciliation, compare_derived},
    decimal::DecimalValue,
    holding_source::{self, HoldingDocument},
    research::bytes_hash,
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub raw_sha256: String,
    pub document: HoldingDocument,
    pub cutoff_ms: i64,
    pub offset_minutes: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceSummary {
    pub id: String,
    pub name: String,
    pub raw_sha256: String,
    pub cutoff_ms: i64,
    pub offset_minutes: i32,
    pub row_count: usize,
    pub issue_count: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub source_account: String,
    pub account: String,
    pub complete: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub line: usize,
    pub listing: Option<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QuantityBasis {
    Settled,
    TradeDate,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Compare {
    pub file_id: String,
    pub scopes: Vec<Scope>,
    pub mappings: Vec<Mapping>,
    pub basis: QuantityBasis,
    pub cost_compatible: bool,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comparison {
    pub status: String,
    pub derived: Option<DecimalValue>,
    pub stated: Option<DecimalValue>,
    pub difference: Option<DecimalValue>,
    pub reason: String,
}
fn unknown(reason: &str) -> Comparison {
    Comparison {
        status: "unknown".into(),
        derived: None,
        stated: None,
        difference: None,
        reason: reason.into(),
    }
}
fn numeric(derived: DecimalValue, stated: DecimalValue) -> Result<Comparison, String> {
    Ok(match compare_derived(derived, stated).map_err(err)? {
        Reconciliation::Matched { derived } => Comparison {
            status: "matched".into(),
            derived: Some(derived),
            stated: Some(stated),
            difference: None,
            reason: String::new(),
        },
        Reconciliation::Difference {
            derived,
            stated,
            difference,
        } => Comparison {
            status: "difference".into(),
            derived: Some(derived),
            stated: Some(stated),
            difference: Some(difference),
            reason: String::new(),
        },
        _ => unknown("数值无法比较"),
    })
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Row {
    pub source_line: Option<usize>,
    pub source_account: String,
    pub account: Option<String>,
    pub symbol: String,
    pub currency: String,
    pub listing: Option<String>,
    pub presence: String,
    pub quantity: Comparison,
    pub cost: Comparison,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub id: String,
    pub file: Source,
    pub request: Compare,
    pub known_ms: i64,
    pub status: String,
    pub issues: Vec<String>,
    pub rows: Vec<Row>,
}
impl<K: KeyRepository> Ledger<K> {
    pub fn archive_holdings_from_financial_file(
        &mut self,
        file_id: &str,
        cutoff_ms: i64,
        offset_minutes: i32,
        now: i64,
    ) -> Result<Source, String> {
        self.financial_writable()?;
        let (name, raw, normalized) = self.file(file_id)?;
        if !matches!(normalized.document.version.as_str(),
            broker_csv::ACTIVITY_V1 | broker_csv::ACTIVITY_V2 | broker_csv::ACTIVITY_V3 | broker_csv::ACTIVITY_V4 | broker_csv::ACTIVITY_V5)
        {
            return Err("仅活动报表归档可直接交接到持仓核对".into());
        }
        let document = holding_source::parse(&raw)?;
        if document.version != holding_source::ACTIVITY_VERSION {
            return Err("活动报表没有可识别的持仓来源格式".into());
        }
        if cutoff_ms < 1 || cutoff_ms > now || !(-840..=840).contains(&offset_minutes) {
            return Err("持仓截止或来源 UTC 偏移无效".into());
        }
        let report_date = nanfeng_core::market_sessions::market_date_at(cutoff_ms, offset_minutes as i16)
            .map_err(err)?.replace('-', "");
        if document.rows.iter().any(|row| row.report_date != report_date) {
            return Err("来源报告日期与明确截止本地日期不一致".into());
        }
        let hash = bytes_hash(&raw);
        let prior: Option<String> = self.vault.database().read(|cn| {
            cn.query_row(
                "SELECT id FROM holding_source_files WHERE raw_sha256=?1 AND raw=?2 AND cutoff_ms=?3 AND offset_minutes=?4 ORDER BY rowid ASC LIMIT 1",
                params![hash, &raw, cutoff_ms, offset_minutes],
                |row| row.get(0),
            ).optional()
        }).map_err(err)?;
        if let Some(id) = prior { return self.holding_source(&id); }
        self.archive_holdings(name, raw, cutoff_ms, offset_minutes, now)
    }
    pub fn archive_holdings(
        &mut self,
        name: String,
        raw: Vec<u8>,
        cutoff_ms: i64,
        offset_minutes: i32,
        now: i64,
    ) -> Result<Source, String> {
        self.financial_writable()?;
        if name.trim().is_empty()
            || name.len() > 256
            || cutoff_ms < 1
            || cutoff_ms > now
            || !(-840..=840).contains(&offset_minutes)
        {
            return Err("持仓文件名称/截止/偏移无效".into());
        }
        let doc = holding_source::parse(&raw)?;
        let report_date =
            nanfeng_core::market_sessions::market_date_at(cutoff_ms, offset_minutes as i16)
                .map_err(err)?
                .replace('-', "");
        if doc.rows.iter().any(|r| r.report_date != report_date) {
            return Err("来源报告日期与明确截止本地日期不一致".into());
        }
        let b = serde_json::to_vec(&doc).map_err(err)?;
        let id = KeyId::generate().map_err(err)?.to_string();
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO holding_source_files VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
                    params![
                        id,
                        name,
                        raw,
                        bytes_hash(&raw),
                        b,
                        bytes_hash(&b),
                        cutoff_ms,
                        offset_minutes
                    ],
                )
            })
            .map_err(err)?;
        self.holding_source(&id)
    }
    pub fn holding_source(&mut self, id: &str) -> Result<Source, String> {
        HoldingReader {
            db: self.vault.database(),
        }
        .holding_source(id)
    }
    pub fn holding_sources_page(&mut self, offset: u32) -> Result<Vec<SourceSummary>, String> {
        HoldingReader { db: self.vault.database() }.holding_sources_page(offset)
    }
    pub fn holding_reports(&mut self) -> Result<Vec<Report>, String> {
        self.holding_reports_page(0)
    }
    pub fn holding_reports_page(&mut self, offset: u32) -> Result<Vec<Report>, String> {
        HoldingReader {
            db: self.vault.database(),
        }
        .holding_reports_page(offset)
    }
    pub fn compare_holdings(&mut self, request: Compare, now: i64) -> Result<Report, String> {
        self.financial_writable()?;
        let file = self.holding_source(&request.file_id)?;
        if request.evidence.trim().is_empty()
            || request.evidence.len() > 1000
            || request.scopes.is_empty()
        {
            return Err("明确来源范围、数量口径及依据后才能核对".into());
        }
        let securities = self.securities()?;
        let mut issues = file.document.issues.clone();
        let mut scope_map = BTreeMap::new();
        let mut targets = BTreeSet::new();
        let mut snapshots = BTreeMap::new();
        for scope in &request.scopes {
            let a = self.account(&scope.account)?;
            if file.document.version == holding_source::ACTIVITY_VERSION {
                self.ensure_activity_cash_mapping(&scope.source_account, &a.currency, &a.id)?;
            }
            if scope.source_account.trim().is_empty()
                || !targets.insert(a.id.clone())
                || scope_map
                    .insert((scope.source_account.clone(), a.currency.clone()), scope)
                    .is_some()
            {
                return Err("来源范围重复或不明确".into());
            }
            if file.cutoff_ms <= a.opening_ms {
                return Err("截止早于明确期初，不能核对".into());
            }
            if !scope.complete {
                issues.push(format!(
                    "{} {} 来源未声明全量",
                    scope.source_account, a.currency
                ));
            }
            snapshots.insert(a.id.clone(), self.read_at(&a.id, file.cutoff_ms, now)?);
        }
        let mut rows = vec![];
        let mut seen = BTreeSet::new();
        let mut mappings = BTreeMap::new();
        for m in &request.mappings {
            if mappings.insert(m.line, m).is_some() {
                return Err("同一来源行重复映射".into());
            }
        }
        if mappings
            .keys()
            .any(|line| !file.document.rows.iter().any(|r| r.line == *line))
        {
            return Err("映射引用不存在的来源行".into());
        }
        for source in &file.document.rows {
            let scope = scope_map.get(&(source.account.clone(), source.currency.clone()));
            let selected = mappings
                .get(&source.line)
                .and_then(|m| m.listing.as_ref())
                .and_then(|id| {
                    securities.iter().find(|s| {
                        &s.listing == id
                            && s.symbol == source.symbol
                            && s.currency == source.currency
                    })
                });
            let mut row = Row {
                source_line: Some(source.line),
                source_account: source.account.clone(),
                account: scope.map(|s| s.account.clone()),
                symbol: source.symbol.clone(),
                currency: source.currency.clone(),
                listing: selected.map(|s| s.listing.clone()),
                presence: "unrecognized".into(),
                quantity: unknown("未识别来源范围或证券"),
                cost: unknown("未确认相同成本算法及费税口径"),
            };
            if let (Some(scope), Some(sec)) = (scope, selected) {
                if !source.issues.is_empty() {
                    row.quantity = unknown(&source.issues.join("；"));
                } else if source.asset_class == "ETF"
                    && sec.kind != nanfeng_core::securities::InstrumentKind::Etf
                {
                    row.quantity = unknown("来源ETF与映射类型冲突");
                } else if !seen.insert((scope.account.clone(), sec.instrument.clone())) {
                    row.quantity = unknown("同一账户证券重复来源行，不能静默求和");
                } else {
                    let local = snapshots[&scope.account]
                        .view
                        .positions
                        .iter()
                        .find(|p| p.instrument == sec.instrument);
                    row.presence = if local.is_some() {
                        "both"
                    } else {
                        "source_only"
                    }
                    .into();
                    let zero = "0".parse::<DecimalValue>().unwrap();
                    let derived = match local {
                        Some(p) => {
                            if request.basis == QuantityBasis::Settled {
                                p.settled_quantity
                            } else {
                                DecimalValue::checked_sum_exact(&[
                                    p.settled_quantity,
                                    p.unsettled_quantity,
                                ])
                                .map_err(err)?
                            }
                        }
                        None => zero,
                    };
                    row.quantity = source
                        .quantity
                        .map(|q| numeric(derived, q))
                        .transpose()?
                        .unwrap_or_else(|| unknown("来源数量无效"));
                    if request.cost_compatible && request.basis == QuantityBasis::TradeDate {
                        row.cost = source
                            .cost
                            .map(|c| numeric(local.map_or(zero, |p| p.book_cost), c))
                            .transpose()?
                            .unwrap_or_else(|| unknown("来源成本缺失"));
                    }
                }
            }
            rows.push(row);
        }
        let coverage_ok = issues.is_empty() && rows.iter().all(|r| r.quantity.status != "unknown");
        for scope in &request.scopes {
            let snapshot = &snapshots[&scope.account];
            for p in &snapshot.view.positions {
                let zero = "0".parse::<DecimalValue>().unwrap();
                let q = if request.basis == QuantityBasis::Settled {
                    p.settled_quantity
                } else {
                    DecimalValue::checked_sum_exact(&[p.settled_quantity, p.unsettled_quantity])
                        .map_err(err)?
                };
                if seen.contains(&(scope.account.clone(), p.instrument.clone())) || q == zero {
                    continue;
                }
                let sec = securities.iter().find(|s| s.instrument == p.instrument);
                rows.push(Row {
                    source_line: None,
                    source_account: scope.source_account.clone(),
                    account: Some(scope.account.clone()),
                    symbol: sec.map_or(p.instrument.clone(), |s| s.symbol.clone()),
                    currency: p.currency.clone(),
                    listing: sec.map(|s| s.listing.clone()),
                    presence: "local_only".into(),
                    quantity: if scope.complete && coverage_ok {
                        numeric(q, zero)?
                    } else {
                        unknown("来源非全量或解析映射未完整，缺行不能按零持仓比较")
                    },
                    cost: unknown("缺少来源成本"),
                });
            }
        }
        let status = if !issues.is_empty()
            || rows.iter().any(|r| {
                r.quantity.status == "unknown"
                    || (request.cost_compatible && r.cost.status == "unknown")
            }) {
            "unknown"
        } else if rows.iter().any(|r| {
            r.quantity.status == "difference"
                || (request.cost_compatible && r.cost.status == "difference")
        }) {
            "difference"
        } else {
            "matched"
        };
        let report = Report {
            id: KeyId::generate().map_err(err)?.to_string(),
            file,
            request,
            known_ms: now,
            status: status.into(),
            issues,
            rows,
        };
        let b = serde_json::to_vec(&report).map_err(err)?;
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO holding_checks VALUES(?1,?2,?3,?4)",
                    params![report.id, report.file.id, b, bytes_hash(&b)],
                )
            })
            .map_err(err)?;
        Ok(report)
    }
}

pub(crate) struct HoldingReader<'a> {
    pub(crate) db: &'a crate::vault::EncryptedDatabase,
}
impl HoldingReader<'_> {
    pub(crate) fn holding_sources_page(&self, offset: u32) -> Result<Vec<SourceSummary>, String> {
        let ids: Vec<String> = self.db.read(|cn| cn.prepare(
            "SELECT id FROM holding_source_files ORDER BY rowid DESC LIMIT 20 OFFSET ?1"
        )?.query_map([i64::from(offset)], |row| row.get(0))?.collect()).map_err(err)?;
        ids.into_iter().map(|id| {
            let source = self.holding_source(&id)?;
            Ok(SourceSummary { id, name: source.name, raw_sha256: source.raw_sha256,
                cutoff_ms: source.cutoff_ms, offset_minutes: source.offset_minutes,
                row_count: source.document.rows.len(), issue_count: source.document.issues.len() })
        }).collect()
    }
    pub fn holding_source(&self, id: &str) -> Result<Source, String> {
        let (name,raw,hash,b,h,cutoff,offset):(String,Vec<u8>,String,Vec<u8>,String,i64,i32)=self.db.read(|cn|cn.query_row("SELECT name,raw,raw_sha256,document,document_sha256,cutoff_ms,offset_minutes FROM holding_source_files WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))).map_err(err)?;
        if bytes_hash(&raw) != hash
            || bytes_hash(&b) != h
            || serde_json::to_vec(&holding_source::parse(&raw)?).map_err(err)? != b
        {
            return Err("持仓来源原文/解析校验失败".into());
        }
        Ok(Source {
            id: id.into(),
            name,
            raw_sha256: hash,
            document: serde_json::from_slice(&b).map_err(err)?,
            cutoff_ms: cutoff,
            offset_minutes: offset,
        })
    }
    pub(crate) fn holding_reports(&self, limit: i64) -> Result<Vec<Report>, String> {
        let rows:Vec<(String,String,Vec<u8>,String)>=self.db.read(|cn|cn.prepare("SELECT id,file_id,report,report_sha256 FROM holding_checks ORDER BY rowid DESC LIMIT ?1")?.query_map([limit],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?.collect()).map_err(err)?;
        self.decode_holding_reports(rows)
    }
    pub(crate) fn holding_reports_page(&self, offset: u32) -> Result<Vec<Report>, String> {
        let rows:Vec<(String,String,Vec<u8>,String)>=self.db.read(|cn|cn.prepare("SELECT id,file_id,report,report_sha256 FROM holding_checks ORDER BY rowid DESC LIMIT 20 OFFSET ?1")?.query_map([i64::from(offset)],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?.collect()).map_err(err)?;
        self.decode_holding_reports(rows)
    }
    fn decode_holding_reports(&self, rows: Vec<(String,String,Vec<u8>,String)>) -> Result<Vec<Report>, String> {
        rows.into_iter()
            .map(|(id, file, b, h)| {
                if bytes_hash(&b) != h {
                    return Err("持仓核对记录损坏".into());
                }
                let report: Report = serde_json::from_slice(&b).map_err(err)?;
                if report.id != id
                    || report.file.id != file
                    || report.request.file_id != file
                    || serde_json::to_vec(&report.file).map_err(err)?
                        != serde_json::to_vec(&self.holding_source(&file)?).map_err(err)?
                {
                    return Err("持仓核对与独立来源记录不一致".into());
                }
                Ok(report)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::{DatabaseKey, EncryptedDatabase};
    #[test]
    fn self_hashed_report_with_wrong_embedded_source_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = EncryptedDatabase::create(
            &dir.path().join("holdings.db"),
            Some(&DatabaseKey::from_bytes([47; 32])),
        )
        .unwrap();
        db.write(|c| c.execute_batch(include_str!("holding_checks.sql")))
            .unwrap();
        let raw=b"ClientAccountID,CurrencyPrimary,AssetClass,Symbol,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nU_SYN,USD,STK,AAPL,123,19700101,2,201,SUMMARY\n";
        let document = holding_source::parse(raw).unwrap();
        let doc = serde_json::to_vec(&document).unwrap();
        db.write(|c| {
            c.execute(
                "INSERT INTO holding_source_files VALUES('source','synthetic',?1,?2,?3,?4,118,0)",
                params![raw, bytes_hash(raw), doc, bytes_hash(&doc)],
            )
        })
        .unwrap();
        let source = HoldingReader { db: &db }.holding_source("source").unwrap();
        let mut report = Report {
            id: "report".into(),
            file: source,
            request: Compare {
                file_id: "source".into(),
                scopes: vec![],
                mappings: vec![],
                basis: QuantityBasis::TradeDate,
                cost_compatible: false,
                evidence: "synthetic audit fixture".into(),
            },
            known_ms: 120,
            status: "unknown".into(),
            issues: vec!["test".into()],
            rows: vec![],
        };
        let bytes = serde_json::to_vec(&report).unwrap();
        db.write(|c| {
            c.execute(
                "INSERT INTO holding_checks VALUES('report','source',?1,?2)",
                params![bytes, bytes_hash(&bytes)],
            )
        })
        .unwrap();
        assert_eq!(
            HoldingReader { db: &db }.holding_reports(20).unwrap().len(),
            1
        );
        for index in 0..21 {
            report.id = format!("page-{index}");
            let bytes = serde_json::to_vec(&report).unwrap();
            db.write(|c| {
                c.execute(
                    "INSERT INTO holding_checks VALUES(?1,'source',?2,?3)",
                    params![report.id, bytes, bytes_hash(&bytes)],
                )
            }).unwrap();
        }
        let reader = HoldingReader { db: &db };
        assert_eq!(reader.holding_reports_page(0).unwrap().len(), 20);
        let older = reader.holding_reports_page(20).unwrap();
        assert_eq!(older.len(), 2);
        assert_eq!(older[1].id, "report");
        report.file.cutoff_ms = 119;
        let bytes = serde_json::to_vec(&report).unwrap();
        db.write(|c| {
            c.execute_batch("DROP TRIGGER holding_checks_update")?;
            c.execute(
                "UPDATE holding_checks SET report=?1,report_sha256=?2",
                params![bytes, bytes_hash(&bytes)],
            )
        })
        .unwrap();
        assert!(HoldingReader { db: &db }.holding_reports(20).is_err());
    }
}
