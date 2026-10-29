//! Independent settlement provenance and immutable links to the sole cash journal.
use crate::{
    credentials::{KeyId, KeyRepository},
    events, fund_orders,
    ledger_workflow::Ledger,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    events::{AccountContext, Action, CashFact, Command, Evidence, NewEvent, RecordedEvent},
    fund_orders::{FundOrder, FundOrderConfirmation},
    fund_settlements::{Assessment, SettlementAmounts, SettlementWire, assess},
};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = concat!(
    include_str!("cash_source_bindings.sql"),
    "\n",
    include_str!("fund_settlements.sql")
);
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn encode<T: Serialize>(x: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(x).map_err(err)
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|x| x.to_string()).map_err(err)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    pub id: String,
    pub owner: String,
    pub order_id: String,
    pub name: String,
    pub raw: Vec<u8>,
    pub raw_sha256: String,
    pub received_ms: i64,
    pub local_use_declared: bool,
    pub wire: Option<SettlementWire>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum Choice {
    Create {
        business_order: u32,
        order_domain: String,
    },
    Link {
        cash_event_id: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub file_id: String,
    pub cash_account: String,
    pub choice: Choice,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id: String,
    pub owner: String,
    pub file: SourceFile,
    pub order: FundOrder,
    pub confirmation: FundOrderConfirmation,
    pub context: AccountContext,
    pub draft: Draft,
    pub amounts: SettlementAmounts,
    pub cash_basis: String,
    pub prepared_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub preview: Preview,
    pub cash_record: RecordedEvent,
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, Serialize)]
pub struct ReceiptRow {
    pub receipt: Receipt,
    pub cash_status: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub files: Vec<SourceFile>,
    pub receipts: Vec<ReceiptRow>,
}
fn parse(raw: &[u8], o: &FundOrder) -> (Option<SettlementWire>, Vec<String>) {
    let w: SettlementWire = match serde_json::from_slice(raw) {
        Ok(x) => x,
        Err(e) => return (None, vec![format!("结算JSON无效：第{}行，第{}列；请核对字段类型与格式。", e.line(), e.column())]),
    };
    let mut issues = vec![];
    if w.order_id != o.id
        || w.order_source_fingerprint != o.source_fingerprint
        || w.currency != o.currency
    {
        issues.push("订单/币种/原始来源指纹不匹配".into())
    }
    (Some(w), issues)
}
fn public_file(mut f: SourceFile) -> SourceFile {
    if let Some(issues) = crate::parser_feedback::safe::<SettlementWire>(&f.raw,"结算JSON无效") { f.issues = issues; }
    f
}
fn installed(cn: &Connection) -> Result<bool, String> {
    cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_settlement_files')",[],|r|r.get(0)).map_err(err)
}
fn files(cn: &Connection, owner: &str) -> Result<Vec<SourceFile>, String> {
    if !installed(cn)? {
        return Ok(vec![]);
    }
    let rows=cn.prepare("SELECT id,order_id,raw_sha256,body,sha256 FROM fund_settlement_files WHERE owner=?1 ORDER BY rowid").map_err(err)?.query_map([owner],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    rows.into_iter()
        .map(|(id, order, rh, b, h)| {
            let f: SourceFile = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
            let o = fund_orders::load_order_connection(cn, &f.order_id).map_err(err)?;
            let (w, issues) = parse(&f.raw, &o);
            if encode(&f)? != b
                || hash(&b) != h
                || hash(&f.raw) != rh
                || !f.local_use_declared
                || f.raw_sha256 != rh
                || f.id != id
                || f.order_id != order
                || f.owner != owner
                || o.owner != owner
                || f.wire != w
                || !crate::parser_feedback::matches::<SettlementWire>(&f.raw, &f.issues, &issues, "结算JSON无效：")
            {
                return Err("结算原文归档损坏".into());
            }
            Ok(f)
        })
        .collect()
}
fn basis(cn: &Connection, c: &AccountContext) -> Result<String, String> {
    let (a, cc) = crate::accounts::context(cn, c, false).map_err(err)?;
    let j = events::load(cn, c).map_err(err)?;
    Ok(hash(&encode(&(a, cc, j.records()))?))
}
fn pair(
    cn: &Connection,
    owner: &str,
    order: &str,
) -> Result<(FundOrder, Option<FundOrderConfirmation>, bool), String> {
    let (os, cs) = fund_orders::list_connection(cn).map_err(err)?;
    let o = os
        .into_iter()
        .find(|o| o.id == order && o.owner == owner)
        .ok_or("未找到本身份订单")?;
    let c = cs.into_iter().find(|c| c.order_id == o.id);
    let t = fund_orders::terminations_connection(cn, i64::MAX)
        .map_err(err)?
        .iter()
        .any(|t| t.order_id == o.id);
    Ok((o, c, t))
}
fn command(p: &Preview) -> Result<Option<Command>, String> {
    let Choice::Create {
        business_order,
        order_domain,
    } = &p.draft.choice
    else {
        return Ok(None);
    };
    let w = p.file.wire.as_ref().ok_or("缺结算原文")?;
    let c = Command {
        context: p.context.clone(),
        id: p.id.clone(),
        events: vec![NewEvent {
            id: p.id.clone(),
            evidence: Evidence {
                source: w.merge.as_ref().map_or(&w.source, |m| &m.cash_source).clone(),
                natural_key: w.merge.as_ref().map_or(&w.source_ref, |m| &m.cash_source_ref).clone(),
                version: "fund-settlement-v1".into(),
                raw: p.file.raw.clone(),
            },
            action: Action::Record {
                fact: CashFact {
                    amount: p.amounts.cash_amount,
                    currency: p.context.currency.clone(),
                    effective_ms: p.amounts.settlement_ms,
                    order: *business_order,
                    order_domain: order_domain.clone(),
                },
            },
        }],
    };
    c.validate().map_err(err)?;
    Ok(Some(c))
}
fn alias(p: &Preview, event: &str, now: i64) -> events::CashSourceBinding {
    let w = p.file.wire.as_ref().unwrap();
    events::CashSourceBinding {
        context: p.context.clone(),
        source: w.source.clone(),
        natural_key: w.source_ref.clone(),
        event_id: event.into(),
        evidence: Evidence {
            source: "fund-settlement-review".into(),
            natural_key: p.id.clone(),
            version: "1".into(),
            raw: p.file.raw_sha256.as_bytes().to_vec(),
        },
        recorded_ms: now,
    }
}
fn validate_preview(cn: &Connection, p: &Preview) -> Result<(), String> {
    if !nanfeng_core::events::valid_id(&p.id) {
        return Err("结算命令标识无效".into());
    }
    let (o, c, t) = pair(cn, &p.owner, &p.order.id)?;
    let c = c.ok_or("缺独立基金确认")?;
    let w = p.file.wire.as_ref().ok_or("缺结算原文")?;
    if o != p.order
        || c != p.confirmation
        || p.draft.file_id != p.file.id
        || p.draft.cash_account != p.context.account
        || !p.file.issues.is_empty()
        || !files(cn, &p.owner)?.contains(&p.file)
        || p.prepared_ms < p.file.received_ms
        || p.draft.reason.trim().is_empty()
        || p.draft.reason.len() > 512
    {
        return Err("结算预览身份或来源失效".into());
    }
    let opening: i64 = cn
        .query_row(
            "SELECT opening_ms FROM engineering_accounts WHERE id=?1",
            [&p.context.account],
            |r| r.get(0),
        )
        .map_err(err)?;
    if p.amounts.settlement_ms <= opening {
        return Err("结算与期初重叠".into());
    }
    if assess(&p.owner, &o, Some(&c), t, w, &p.context, p.prepared_ms)
        != (Assessment::Ready {
            amounts: p.amounts.clone(),
        })
    {
        return Err("结算证据不足或不一致".into());
    }
    Ok(())
}
fn receipts(cn: &Connection, owner: &str) -> Result<Vec<Receipt>, String> {
    receipts_prefix(cn, owner, i64::MAX)
}
pub(crate) fn split_complete(rows: &[&Receipt]) -> bool {
    let Some(first) = rows.first() else { return false };
    if first.preview.file.wire.as_ref().is_some_and(|w| w.merge.is_some()) { return false }
    let Some(split) = first.preview.file.wire.as_ref().and_then(|w| w.split.as_ref()) else {
        return rows.len() == 1;
    };
    if rows.len() != split.part_count as usize { return false }
    let mut seen = std::collections::BTreeSet::new();
    let mut actual = "0".parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let mut fees = actual;
    for receipt in rows {
        let Some(w) = receipt.preview.file.wire.as_ref() else { return false };
        let Some(part) = w.split.as_ref() else { return false };
        if part.part_count != split.part_count
            || part.total_actual_amount != split.total_actual_amount
            || part.total_fee_amount != split.total_fee_amount
            || receipt.preview.order.id != first.preview.order.id
            || !seen.insert(part.part_index)
        { return false }
        let Ok(next) = actual.checked_add_exact(receipt.preview.amounts.actual_amount) else { return false };
        actual = next;
        match (part.total_fee_amount, w.fee_amount) {
            (Some(_), Some(fee)) => {
                let Ok(next) = fees.checked_add_exact(fee) else { return false };
                fees = next;
            },
            (None, None) => {},
            _ => return false,
        }
    }
    actual == split.total_actual_amount
        && split.total_fee_amount.is_none_or(|total| fees == total)
}
pub(crate) fn merged_complete(all: &[Receipt], receipt: &Receipt) -> bool {
    let Some(merge) = receipt.preview.file.wire.as_ref().and_then(|w| w.merge.as_ref()) else { return false };
    let group = all.iter().filter(|r| {
        r.preview.file.wire.as_ref().and_then(|w| w.merge.as_ref()).is_some_and(|m|
            m.cash_source == merge.cash_source && m.cash_source_ref == merge.cash_source_ref)
    }).collect::<Vec<_>>();
    if group.len() != merge.allocation_count as usize { return false }
    let rows = group.iter().map(|r| nanfeng_core::fund_settlements::CashAllocation {
        wire: r.preview.file.wire.as_ref().unwrap(), order_id: &r.preview.order.id,
        context: &r.preview.context, cash_event_id: &r.cash_record.event.id, amounts: &r.preview.amounts,
    }).collect::<Vec<_>>();
    nanfeng_core::fund_settlements::merged_cash_complete(&rows)
}
fn validate_new_part(old: &[Receipt], p: &Preview) -> Result<(), String> {
    let w = p.file.wire.as_ref().ok_or("缺结算原文")?;
    if old.iter().any(|r| {
        let prior = r.preview.file.wire.as_ref().unwrap();
        prior.source == w.source && prior.source_ref == w.source_ref
    }) { return Err("结算来源已经衔接".into()) }
    let linked_event = match &p.draft.choice { Choice::Link { cash_event_id } => Some(cash_event_id.as_str()), _ => None };
    if let Some(merge) = &w.merge {
        let group = old.iter().filter(|r| r.preview.file.wire.as_ref().and_then(|w| w.merge.as_ref()).is_some_and(|m|
            m.cash_source == merge.cash_source && m.cash_source_ref == merge.cash_source_ref)).collect::<Vec<_>>();
        if old.iter().any(|r| r.preview.order.id == p.order.id)
            || old.iter().any(|r| linked_event == Some(r.cash_record.event.id.as_str()) && !group.iter().any(|g| g.preview.id == r.preview.id))
        { return Err("合并扣款订单或现金根已被其他结算认领".into()) }
        let mut actual = p.amounts.actual_amount;
        let mut fees = w.fee_amount;
        for r in &group {
            let prior = r.preview.file.wire.as_ref().unwrap();
            let m = prior.merge.as_ref().unwrap();
            if m.allocation_count != merge.allocation_count
                || m.total_actual_amount != merge.total_actual_amount
                || m.total_fee_amount != merge.total_fee_amount
                || m.allocation_index == merge.allocation_index
                || r.preview.context != p.context
                || r.preview.amounts.settlement_ms != p.amounts.settlement_ms
                || linked_event != Some(r.cash_record.event.id.as_str())
            { return Err("合并扣款分配来源、账户、时点或现金根不一致".into()) }
            actual = actual.checked_add_exact(r.preview.amounts.actual_amount).map_err(|_| "合并扣款分配超出数值范围")?;
            fees = match (fees, prior.fee_amount) {
                (Some(a), Some(b)) => Some(a.checked_add_exact(b).map_err(|_| "合并扣款费用超出数值范围")?),
                (None, None) => None,
                _ => return Err("合并扣款费用口径不一致".into()),
            };
        }
        if group.len() >= merge.allocation_count as usize
            || actual.checked_sub_exact(merge.total_actual_amount).map_err(|_| "合并扣款金额超出数值范围")?.is_positive()
            || fees.zip(merge.total_fee_amount).is_some_and(|(sum,total)| sum.checked_sub_exact(total).map_or(true, |delta| delta.is_positive()))
            || group.len()+1 == merge.allocation_count as usize
                && (actual != merge.total_actual_amount || fees.zip(merge.total_fee_amount).is_some_and(|(sum,total)| sum != total))
        { return Err("合并扣款分配合计与真实现金不符".into()) }
        return Ok(())
    }
    if old.iter().any(|r| linked_event == Some(r.cash_record.event.id.as_str())) {
        return Err("现金事件已被基金结算认领".into())
    }
    let group = old.iter().filter(|r| r.preview.order.id == p.order.id).collect::<Vec<_>>();
    if group.is_empty() { return Ok(()) }
    let Some(split) = w.split.as_ref() else { return Err("已有结算回执，不能改为单笔".into()) };
    let mut actual = p.amounts.actual_amount;
    let mut fees = w.fee_amount;
    for r in &group {
        let prior = r.preview.file.wire.as_ref().unwrap();
        let Some(part) = prior.split.as_ref() else { return Err("旧单笔结算不可改为分笔".into()) };
        if part.part_count != split.part_count
            || part.total_actual_amount != split.total_actual_amount
            || part.total_fee_amount != split.total_fee_amount
            || part.part_index == split.part_index
            || r.preview.confirmation.id != p.confirmation.id
        { return Err("分笔序号、总额或确认不一致".into()) }
        actual = actual.checked_add_exact(r.preview.amounts.actual_amount).map_err(|_| "分笔累计超出数值范围")?;
        fees = match (fees, prior.fee_amount) {
            (Some(a), Some(b)) => Some(a.checked_add_exact(b).map_err(|_| "分笔费用累计超出数值范围")?),
            (None, None) => None,
            _ => return Err("分笔费用口径不一致".into()),
        };
    }
    if group.len() >= split.part_count as usize
        || actual.checked_sub_exact(split.total_actual_amount).map_err(|_| "分笔金额超出数值范围")?.is_positive()
        || fees.zip(split.total_fee_amount).is_some_and(|(sum,total)| sum.checked_sub_exact(total).map_or(true, |delta| delta.is_positive()))
        || group.len() + 1 == split.part_count as usize
            && (actual != split.total_actual_amount
                || fees.zip(split.total_fee_amount).is_some_and(|(sum,total)| sum != total))
    { return Err("分笔累计与声明总额不符".into()) }
    Ok(())
}
pub(crate) fn receipts_prefix(
    cn: &Connection,
    owner: &str,
    end: i64,
) -> Result<Vec<Receipt>, String> {
    if !installed(cn)? {
        return Ok(vec![]);
    }
    let rows=cn.prepare("SELECT id,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256 FROM fund_settlement_receipts WHERE owner=?1 AND rowid<=?2 ORDER BY rowid").map_err(err)?.query_map(params![owner,end],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,Vec<u8>>(6)?,r.get::<_,String>(7)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    let parsed: Vec<Receipt> = rows.into_iter().map(|(id,order,confirmation,source,reference,event,b,h)|{let r:Receipt=serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;let p=&r.preview;let w=p.file.wire.as_ref().ok_or("缺结算原文")?;
 if encode(&r)?!=b||hash(&b)!=h||p.owner!=owner||(p.id.clone(),p.order.id.clone(),p.confirmation.id.clone(),w.source.clone(),w.source_ref.clone(),r.cash_record.event.id.clone())!=(id,order,confirmation,source,reference,event)||r.recorded_ms<p.prepared_ms||r.recorded_ms-p.prepared_ms>300000{return Err("结算回执损坏".into())}validate_preview(cn,p)?;let j=events::load(cn,&p.context).map_err(err)?;if !j.records().contains(&r.cash_record)||!events::source_bindings(cn).map_err(err)?.contains(&alias(p,&r.cash_record.event.id,r.recorded_ms)){return Err("结算现金关联损坏".into())}
 if let Some(c)=command(p)?{if r.cash_record.event!=c.events[0]||r.cash_record.recorded_ms!=r.recorded_ms{return Err("结算新建现金不一致".into())}}else if !matches!(&p.draft.choice,Choice::Link{cash_event_id}if cash_event_id==&r.cash_record.event.id){return Err("结算关联对象不一致".into())}
 let fact=r.cash_record.event.action.fact().ok_or("关联现金已无金额")?;if fact.amount!=p.amounts.cash_amount||fact.effective_ms!=p.amounts.settlement_ms||fact.currency!=p.context.currency{return Err("结算金额日期不一致".into())}Ok(r)}).collect::<Result<_,String>>()?;
    let mut checked = Vec::with_capacity(parsed.len());
    for receipt in parsed {
        validate_new_part(&checked, &receipt.preview)?;
        checked.push(receipt);
    }
    Ok(checked)
}
pub fn publish(db: &mut EncryptedDatabase, p: &Preview, now: i64) -> Result<Receipt, String> {
    db.write_domain(|tx| publish_tx(tx, p, now).map_err(Error::Invalid))
        .map_err(err)
}
fn publish_tx(tx: &Transaction<'_>, p: &Preview, now: i64) -> Result<Receipt, String> {
    let old = receipts(tx, &p.owner)?;
    if let Some(r) = old.iter().find(|r| r.preview.id == p.id) {
        return if r.preview == *p {
            Ok(r.clone())
        } else {
            Err("结算命令冲突".into())
        };
    }
    if now < p.prepared_ms || now - p.prepared_ms > 300000 {
        return Err("结算预览过期".into());
    }
    validate_preview(tx, p)?;
    if basis(tx, &p.context)? != p.cash_basis {
        return Err("现金账户已变化，请重读预览".into());
    }
    let w = p.file.wire.as_ref().unwrap();
    validate_new_part(&old, p)?;
    let event = if let Some(c) = command(p)? {
        events::append_tx(tx, &c, || Ok(now)).map_err(err)?;
        p.id.clone()
    } else {
        match &p.draft.choice {
            Choice::Link { cash_event_id } => cash_event_id.clone(),
            _ => unreachable!(),
        }
    };
    let j = events::load(tx, &p.context).map_err(err)?;
    let record = j
        .heads_at(i64::MAX)
        .values()
        .find(|r| r.event.id == event && r.event.action.fact().is_some())
        .map(|r| (*r).clone())
        .ok_or("所选现金事件已修订或冲正")?;
    let f = record.event.action.fact().unwrap();
    if f.amount != p.amounts.cash_amount
        || f.currency != p.context.currency
        || f.effective_ms != p.amounts.settlement_ms
    {
        return Err("关联现金金额/币种/结算日期不同".into());
    }
    events::bind_source_tx(tx, &alias(p, &event, now)).map_err(err)?;
    let r = Receipt {
        preview: p.clone(),
        cash_record: record,
        recorded_ms: now,
    };
    let b = encode(&r)?;
    tx.execute(
        "INSERT INTO fund_settlement_receipts VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            p.id,
            p.owner,
            p.order.id,
            p.confirmation.id,
            w.source,
            w.source_ref,
            event,
            b,
            hash(&b)
        ],
    )
    .map_err(err)?;
    Ok(r)
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error("{0}")]
    Invalid(String),
}
impl<K: KeyRepository> Ledger<K> {
    pub fn archive_fund_settlement(
        &mut self,
        order_id: &str,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
        now: i64,
    ) -> Result<SourceFile, String> {
        self.financial_writable()?;
        if !authorized
            || raw.is_empty()
            || raw.len() > 16384
            || name.is_empty()
            || name.len() > 256
            || !(0..=253402300799999).contains(&now)
        {
            return Err("结算文件需明确授权且至多16KiB".into());
        }
        let owner = self.owner.clone();
        let (o, _, _) = self
            .vault
            .database()
            .read(|cn| Ok(pair(cn, &owner, order_id)))
            .map_err(err)??;
        let rh = hash(&raw);
        if let Some(old) = self
            .vault
            .database()
            .read(|cn| Ok(files(cn, &owner)))
            .map_err(err)??
            .into_iter()
            .find(|f| f.order_id == order_id && f.raw_sha256 == rh)
        {
            return Ok(public_file(old));
        }
        let (wire, issues) = parse(&raw, &o);
        let f = SourceFile {
            id: id()?,
            owner,
            order_id: order_id.into(),
            name,
            raw,
            raw_sha256: rh,
            received_ms: now,
            local_use_declared: true,
            wire,
            issues,
        };
        let b = encode(&f)?;
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO fund_settlement_files VALUES(?1,?2,?3,?4,?5,?6)",
                    params![f.id, f.owner, f.order_id, f.raw_sha256, b, hash(&b)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(f)
    }
    pub fn prepare_fund_settlement(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        let account = self.account(&draft.cash_account)?;
        let context = AccountContext {
            owner: self.owner.clone(),
            account: account.id.clone(),
            currency: account.currency.clone(),
        };
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let file = files(cn, &context.owner)?
                        .into_iter()
                        .find(|f| f.id == draft.file_id)
                        .ok_or("结算文件不属于当前身份")?;
                    let (o, c, t) = pair(cn, &context.owner, &file.order_id)?;
                    let w = file.wire.as_ref().ok_or("结算文件无法解析")?;
                    let a = assess(&context.owner, &o, c.as_ref(), t, w, &context, now);
                    let Assessment::Ready { amounts } = a else {
                        return Err(format!(
                            "结算未满足入账证据：{}",
                            String::from_utf8(encode(&a)?).map_err(err)?
                        ));
                    };
                    if amounts.settlement_ms <= account.opening_ms {
                        return Err("结算日期不得落入既有期初，避免重复计入".into());
                    }
                    let p = Preview {
                        id: id()?,
                        owner: context.owner.clone(),
                        file,
                        order: o,
                        confirmation: c.unwrap(),
                        context: context.clone(),
                        draft,
                        amounts,
                        cash_basis: basis(cn, &context)?,
                        prepared_ms: now,
                    };
                    validate_preview(cn, &p)?;
                    validate_new_part(&receipts(cn, &p.owner)?, &p)?;
                    let mut j = events::load(cn, &context).map_err(err)?;
                    if let Some(c) = command(&p)? {
                        let seq = j.records().last().map_or(1, |r| r.seq + 1);
                        j.push(c.events[0].clone(), seq, now).map_err(err)?;
                        if events::source_bindings(cn).map_err(err)?.iter().any(|b| {
                            b.context == context
                                && b.source == c.events[0].evidence.source
                                && b.natural_key == c.events[0].evidence.natural_key
                        }) {
                            return Err("结算来源已被现金认领，请关联原事件".into());
                        }
                    } else {
                        let Choice::Link { cash_event_id } = &p.draft.choice else {
                            unreachable!()
                        };
                        let heads = j.heads_at(i64::MAX);
                        let r = heads
                            .values()
                            .find(|r| r.event.id == *cash_event_id)
                            .ok_or("现金事件已修订/冲正或不属于所选账户")?;
                        let f = r.event.action.fact().ok_or("现金无有效金额")?;
                        if f.amount != p.amounts.cash_amount
                            || f.effective_ms != p.amounts.settlement_ms
                            || f.currency != context.currency
                        {
                            return Err("关联现金日期/金额/币种不匹配".into());
                        }
                    }
                    Ok(p)
                })())
            })
            .map_err(err)?
    }
    pub fn finish_fund_settlement(
        &mut self,
        p: &Preview,
        publish_record: bool,
        now: i64,
    ) -> Result<(), String> {
        self.financial_writable()?;
        if p.owner != self.owner {
            return Err("结算预览身份不匹配".into());
        }
        if !publish_record {
            if now < p.prepared_ms || now - p.prepared_ms > 300000 {
                return Err("结算预览过期".into());
            }
            return Ok(());
        }
        publish(self.vault.database(), p, now).map(|_| ())
    }
    pub fn fund_settlement_view(&mut self) -> Result<View, String> {
        let owner = self.owner.clone();
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let files = files(cn, &owner)?;
                    let receipts = receipts(cn, &owner)?
                        .into_iter()
                        .map(|receipt| {
                            let j = events::load(cn, &receipt.preview.context).map_err(err)?;
                            let current = j.heads_at(i64::MAX).values().any(|r| {
                                r.event.id == receipt.cash_record.event.id
                                    && r.event.action.fact().is_some()
                            });
                            Ok(ReceiptRow {
                                receipt,
                                cash_status: if current {
                                    "linked_current"
                                } else {
                                    "cash_revised_or_reversed_review_required"
                                }
                                .into(),
                            })
                        })
                        .collect::<Result<Vec<_>, String>>()?;
                    Ok(View { files: files.into_iter().map(public_file).collect(), receipts })
                })())
            })
            .map_err(err)?
    }
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<Vec<u8>, String> {
    if !installed(cn)? {
        return Ok(vec![]);
    }
    let owners = cn
        .prepare("SELECT DISTINCT owner FROM fund_settlement_files ORDER BY owner")
        .map_err(err)?
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let all = owners
        .iter()
        .map(|o| Ok((files(cn, o)?, receipts(cn, o)?)))
        .collect::<Result<Vec<_>, String>>()?;
    if all.is_empty() {
        Ok(vec![])
    } else {
        encode(&all)
    }
}
