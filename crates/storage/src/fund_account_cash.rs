//! Account statement cash is evidence; ledger_workflow owns every cash event.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, declared_cash_balances as balances};
use nanfeng_core::{decimal::DecimalValue, cash_reconciliation::{Reconciliation,compare_derived,DeclaredCashBalance,BalanceConfidence},events::{AccountContext,Evidence},research::bytes_hash};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub profile_id: String,
    pub original_id: String,
    pub original_sha256: String,
    pub account_reference: String,
    pub cash_account: String,
    pub currency: String,
    pub amount: DecimalValue,
    #[serde(with="nanfeng_core::integer_text")]
    pub cutoff_ms: i64,
    pub basis: String,
    pub locator: String,
    pub mapping_reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id: String,
    pub draft: Draft,
    pub owner: String,
    #[serde(with="nanfeng_core::integer_text")]
    pub reviewed_ms: i64,
    #[serde(with="nanfeng_core::integer_text")]
    pub cash_known_seq: i64,
    #[serde(with="nanfeng_core::integer_text")]
    pub trade_known_rowid: i64,
    pub ledger_fingerprint: String,
    pub algorithm: String,
    pub comparison: Reconciliation,
}
pub const SOURCE: &str = "fund-account-settled-cash-v1";
pub const ALGORITHM: &str = "cash-balance-v1+local-ledger-view-v1";
#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub receipt: DeclaredCashBalance,
    pub frozen: Preview,
    pub current: Reconciliation,
    pub current_ledger_fingerprint: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Page { pub rows:Vec<Item>, pub next_before:Option<String> }
#[derive(Clone, Debug, Serialize)]
pub struct Lookup { pub complete:bool, pub item:Option<Item> }
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn text(s:&str)->bool { !s.trim().is_empty() && s.trim()==s && s.len()<=2048 && !s.chars().any(char::is_control) }
fn installed(cn:&rusqlite::Connection)->Result<bool,String>{cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='declared_cash_balances')",[],|r|r.get(0)).map_err(err)}
pub(crate) fn audit_connection(cn:&rusqlite::Connection,owner:&str)->Result<Vec<u8>,String>{
    if !installed(cn)?{return Ok(vec![])}
    let payloads:Vec<Vec<u8>>=cn.prepare("SELECT payload FROM declared_cash_balances ORDER BY id").map_err(err)?.query_map([],|r|r.get(0)).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    let mut records=vec![];
    for b in payloads {
        let v:DeclaredCashBalance=serde_json::from_slice(&b).map_err(err)?;
        if v.evidence.source==SOURCE {
            if v.context.owner!=owner{return Err("账户现金来源不属于当前身份".into())}
            audit_record(cn,&v)?;records.push(v)
        }
    }
    if records.is_empty(){return Ok(vec![])}
    balances::audit_facts(cn).map_err(err)?;
    serde_json::to_vec(&(SOURCE,records)).map_err(err)
}
fn preview_id(p:&Preview)->Result<String,String>{ Ok(bytes_hash(&serde_json::to_vec(&(&p.draft,&p.owner,p.reviewed_ms,p.cash_known_seq,p.trade_known_rowid,&p.ledger_fingerprint,&p.algorithm,&p.comparison)).map_err(err)?)[..32].into()) }
fn historical(cn:&rusqlite::Connection,c:&AccountContext,cutoff:i64,known:i64,cash_seq:i64,trade_rowid:i64)->Result<crate::ledger_workflow::Snapshot,String>{
    let a=cn.query_row("SELECT label,opening,opening_ms,evidence FROM engineering_accounts WHERE id=?1",[&c.account],|r|{
        let amount:String=r.get(1)?;
        Ok(crate::ledger_workflow::AccountInfo{id:c.account.clone(),label:r.get(0)?,currency:c.currency.clone(),opening:amount.parse().map_err(|_|rusqlite::Error::InvalidQuery)?,opening_ms:r.get(2)?,evidence:r.get(3)?})
    }).map_err(err)?;
    if cutoff<=a.opening_ms{return Err("来源截止早于明确期初".into())}
    let all=crate::events::load(cn,c).map_err(err)?;
    if cash_seq<0 || cash_seq>all.records().last().map_or(0,|r|r.seq) || trade_rowid<0{return Err("冻结知识边界无效".into())}
    let prefix:Vec<_>=all.records().iter().take_while(|r|r.seq<=cash_seq).cloned().collect();
    if prefix.last().map_or(0,|r|r.seq)!=cash_seq || prefix.iter().any(|r|r.recorded_ms>known){return Err("冻结现金序列不是当时知识前缀".into())}
    let j=nanfeng_core::events::Journal::from_records(c.clone(),prefix).map_err(err)?;
    if trade_rowid!=0 && !cn.query_row("SELECT EXISTS(SELECT 1 FROM trade_executions WHERE owner=?1 AND account=?2 AND rowid=?3)",rusqlite::params![c.owner,c.account,trade_rowid],|r|r.get::<_,bool>(0)).map_err(err)?{return Err("冻结成交边界不属于账户".into())}
    let ids:std::collections::BTreeSet<String>=cn.prepare("SELECT id FROM trade_executions WHERE owner=?1 AND account=?2 AND rowid<=?3").map_err(err)?.query_map(rusqlite::params![c.owner,c.account,trade_rowid],|r|r.get(0)).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    let t:Vec<_>=crate::trade_executions::validated_list(cn,&c.owner,&c.account).map_err(err)?.into_iter().filter(|t|ids.contains(&t.id)).collect();
    if t.iter().any(|t|t.recorded_ms>known){return Err("冻结成交超出当时知识".into())}
    crate::ledger_workflow::project_snapshot(&c.owner,"human-identity-finance-v1",a,j,t,cutoff,known)
}
fn fingerprint(s:&crate::ledger_workflow::Snapshot)->Result<String,String>{Ok(bytes_hash(&serde_json::to_vec(&(&s.cash_events,&s.trades)).map_err(err)?))}
// Called by the existing declared-balance audit, including backup/restore.
pub(crate) fn audit_record(cn:&rusqlite::Connection,v:&DeclaredCashBalance)->Result<(),String>{
    if v.evidence.source!=SOURCE{return Ok(())}
    let p:Preview=serde_json::from_slice(&v.evidence.raw).map_err(err)?;
    let o=crate::fund_account_originals::load(cn,&v.context.owner,&p.draft.original_id)?;
    let a: (String,String)=cn.query_row("SELECT owner,currency FROM cash_accounts WHERE account=?1",[&p.draft.cash_account],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
    if preview_id(&p)?!=p.id || p.id!=v.id || v.evidence.version!=SOURCE || v.evidence.natural_key!=p.id
        || v.confidence!=BalanceConfidence::Confirmed || p.owner!=v.context.owner || p.draft.cash_account!=v.context.account
        || p.draft.currency!=v.context.currency || p.draft.amount!=v.amount || p.draft.cutoff_ms!=v.effective_ms
        || p.reviewed_ms>v.recorded_ms || p.draft.cutoff_ms>p.reviewed_ms || p.algorithm!=ALGORITHM
        || p.draft.basis!="settled_cash" || !text(&p.draft.locator) || !text(&p.draft.mapping_reason)
        || a!=(p.owner.clone(),p.draft.currency.clone()) || o.scope.profile_id!=p.draft.profile_id
        || o.scope.account_reference!=p.draft.account_reference || o.document_sha256!=p.draft.original_sha256
        || o.collected_ms>p.reviewed_ms {
        return Err("账户现金来源快照身份、口径或原件审计失败".into())
    }
    let s=historical(cn,&v.context,p.draft.cutoff_ms,p.reviewed_ms,p.cash_known_seq,p.trade_known_rowid)?;
    if compare_derived(s.view.cash,p.draft.amount).map_err(err)?!=p.comparison || fingerprint(&s)?!=p.ledger_fingerprint {
        return Err("账户现金当时核对与不可变历史前缀不符".into())
    }
    Ok(())
}
impl<K: KeyRepository> Ledger<K> {
    pub fn prepare_fund_account_cash(&mut self, draft: Draft, now: i64) -> Result<Preview,String> {
        self.financial_writable()?;
        if !(0..=253_402_300_799_999).contains(&now) || draft.cutoff_ms>now || draft.basis!="settled_cash"
            || !text(&draft.locator) || !text(&draft.mapping_reason) {return Err("须明确已结算现金口径、业务截止、原文定位和账户对应理由".into())}
        let scope=self.fund_account_original_scope(&draft.profile_id)?;
        let original=self.vault.database().read(|cn|Ok(crate::fund_account_originals::load(cn,&self.owner,&draft.original_id))).map_err(err)??;
        if scope.account_reference!=draft.account_reference || original.scope!=scope
            || original.document_sha256!=draft.original_sha256 || original.collected_ms>now {return Err("原件不属于当前精确来源账户或内容已变".into())}
        let a=self.account(&draft.cash_account)?;
        if a.currency!=draft.currency || draft.cutoff_ms<=a.opening_ms {return Err("现金账户币种或截止与明确期初不符".into())}
        let snapshot=self.read_at(&draft.cash_account,draft.cutoff_ms,now)?;
        let comparison=compare_derived(snapshot.view.cash,draft.amount).map_err(err)?;
        let ledger_fingerprint=fingerprint(&snapshot)?;
        let cash_known_seq=snapshot.cash_events.last().map_or(0,|r|r.seq);
        let trade_known_rowid=self.vault.database().read(|cn|cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM trade_executions WHERE owner=?1 AND account=?2",rusqlite::params![self.owner,draft.cash_account],|r|r.get(0))).map_err(err)?;
        let mut p=Preview{id:String::new(),draft,owner:self.owner.clone(),reviewed_ms:now,cash_known_seq,trade_known_rowid,ledger_fingerprint,algorithm:ALGORITHM.into(),comparison};
        p.id=preview_id(&p)?;
        Ok(p)
    }
    pub fn confirm_fund_account_cash(&mut self,p:&Preview,confirmed:bool,now:i64)->Result<DeclaredCashBalance,String>{
        self.financial_writable()?;
        if !confirmed || now<p.reviewed_ms || now-p.reviewed_ms>300_000 || p.owner!=self.owner {return Err("请重新预览并明确确认账户现金来源".into())}
        let scope=self.fund_account_original_scope(&p.draft.profile_id)?;
        if scope.account_reference!=p.draft.account_reference{return Err("账户授权已变".into())}
        let context=AccountContext{owner:self.owner.clone(),account:p.draft.cash_account.clone(),currency:p.draft.currency.clone()};
        let present=self.vault.database().read(|cn|Ok(installed(cn))).map_err(err)??;
        if present {
            for v in balances::list(self.vault.database(),&context).map_err(err)? {
                if v.id==p.id {
                    if v.evidence.source==SOURCE && v.evidence.raw==serde_json::to_vec(p).map_err(err)? {return Ok(v)}
                    return Err("同ID来源审阅内容冲突".into())
                }
            }
        }
        if self.basis(&p.draft.cash_account)?!=p.ledger_fingerprint || self.prepare_fund_account_cash(p.draft.clone(),p.reviewed_ms)?!=*p {return Err("原件、账户授权或账本已变，请重新预览".into())}
        let v=DeclaredCashBalance{id:p.id.clone(),context,amount:p.draft.amount,effective_ms:p.draft.cutoff_ms,recorded_ms:now,
            evidence:Evidence{source:SOURCE.into(),natural_key:p.id.clone(),version:SOURCE.into(),raw:serde_json::to_vec(p).map_err(err)?},confidence:BalanceConfidence::Confirmed};
        self.vault.database().write(|tx|{
            if !present {tx.execute_batch(balances::SCHEMA)?}
            audit_record(tx,&v).map_err(|_|rusqlite::Error::InvalidQuery)?;
            balances::save_tx(tx,&v)
        }).map_err(err)?;
        Ok(v)
    }
    pub fn fund_account_cash_by_id(&mut self,account:&str,id:&str,now:i64)->Result<Lookup,String>{
        if !(0..=253_402_300_799_999).contains(&now) || !text(id){return Err("精确来源ID或知识截止无效".into())}
        let a=self.account(account)?;
        let payload=self.vault.database().read(|cn|{
            if !installed(cn).map_err(|_|rusqlite::Error::InvalidQuery)?{return Ok(None)}
            use rusqlite::OptionalExtension;
            cn.query_row("SELECT payload FROM declared_cash_balances WHERE id=?1",[id],|r|r.get::<_,Vec<u8>>(0)).optional()
        }).map_err(err)?;
        let Some(payload)=payload else{return Ok(Lookup{complete:true,item:None})};
        let v:DeclaredCashBalance=serde_json::from_slice(&payload).map_err(crate::parser_feedback::readback)?;
        if v.context.owner!=self.owner || v.context.account!=account || v.context.currency!=a.currency || v.evidence.source!=SOURCE || v.recorded_ms>now{return Err("精确现金来源不属于当前账户或知识截止".into())}
        let records=balances::list(self.vault.database(),&v.context).map_err(err)?;
        Ok(Lookup{complete:true,item:Some(self.fund_account_cash_item(&v,&records,now)?)})
    }
    fn fund_account_cash_item(&mut self,v:&DeclaredCashBalance,records:&[DeclaredCashBalance],now:i64)->Result<Item,String>{
        let frozen:Preview=serde_json::from_slice(&v.evidence.raw).map_err(err)?;
        self.vault.database().read(|cn|Ok(audit_record(cn,v))).map_err(err)??;
        let conflict=records.iter().any(|other|other.recorded_ms<=now && other.effective_ms==v.effective_ms && other.confidence==BalanceConfidence::Confirmed && other.amount!=v.amount);
        let current=if conflict {Reconciliation::Unknown{reason:"source_cash_conflict".into()}}else{
            match self.read_at(&v.context.account,v.effective_ms,now).and_then(|s|compare_derived(s.view.cash,v.amount).map_err(err)) {
                Ok(r)=>r,Err(e)=>Reconciliation::Unknown{reason:format!("cash_projection_unavailable: {e}")}
            }
        };
        Ok(Item{receipt:v.clone(),frozen,current,current_ledger_fingerprint:self.basis(&v.context.account)?})
    }
    pub fn fund_account_cash_page(&mut self,account:&str,before:Option<&str>,now:i64)->Result<Page,String>{
        if !(0..=253_402_300_799_999).contains(&now){return Err("知识时点无效".into())}
        let a=self.account(account)?;
        let present=self.vault.database().read(|cn|Ok(installed(cn))).map_err(err)??;
        if !present{if before.is_some(){return Err("历史游标不存在".into())}return Ok(Page{rows:vec![],next_before:None})}
        let context=AccountContext{owner:self.owner.clone(),account:account.into(),currency:a.currency};
        let records=balances::list(self.vault.database(),&context).map_err(err)?;
        let eligible:Vec<_>=records.iter().rev().filter(|v|v.evidence.source==SOURCE && v.recorded_ms<=now).collect();
        let start=match before {None=>0,Some(id)=>eligible.iter().position(|v|v.id==id).ok_or("历史游标不属于当前账户或知识截止")?+1};
        let selected:Vec<_>=eligible.into_iter().skip(start).take(31).collect();
        let more=selected.len()>30;
        let mut result=vec![];
        for v in selected.into_iter().take(30){
            result.push(self.fund_account_cash_item(v,&records,now)?);
        }
        let next_before=if more{result.last().map(|v|v.receipt.id.clone())}else{None};
        Ok(Page{rows:result,next_before})
    }
}
