//! Immutable source NAV comparison using the original complete asset/net-worth readers.
use serde::{Deserialize,Serialize};
use rusqlite::{params,OptionalExtension};
use sha2::{Digest,Sha256};
use crate::{credentials::KeyRepository,ledger_workflow::Ledger,financial_summary::{Query,Report,FrozenNetWorth,FundScopeQuery,ValuationPolicy},vault::EncryptedDatabase};
fn hash(v:&[u8])->String{format!("{:x}",Sha256::digest(v))}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
pub const SCHEMA:&str="CREATE TABLE broker_nav_comparison(owner TEXT NOT NULL,id TEXT NOT NULL,raw_id TEXT NOT NULL,input_sha TEXT NOT NULL,receipt TEXT NOT NULL,sha TEXT NOT NULL,PRIMARY KEY(owner,id));";
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
pub struct PositionLink{pub stable_id:String,pub listing:String,#[serde(default,skip_serializing_if="Option::is_none")]pub conid:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
pub struct AccountLink{pub account:String,pub source_account:String,pub evidence:String}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
pub struct Mapping{pub source_account:String,pub scope_id:String,pub account_links:Vec<AccountLink>,pub starting_boundary:String,pub start_local:String,pub end_local:String,pub start_offset:i32,pub end_offset:i32,pub market_offset:i16,pub valuation_policy:ValuationPolicy,pub market_max_age_ms:i64,pub fx_max_age_ms:i64,pub fund_nav_max_age_ms:i64,pub position_links:Vec<PositionLink>,pub full_scope_confirmed:bool,pub evidence:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Endpoint{pub assets:Report,pub net:FrozenNetWorth}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]#[serde(deny_unknown_fields)]
pub struct AccountCorrespondence{pub account:String,pub currency:String,pub source_account:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]#[serde(deny_unknown_fields)]
pub struct NumericCoverage{pub mode:Option<String>,pub additive_fields:Vec<String>,pub included_detail_fields:Vec<String>,pub gaps:Vec<String>,pub consistent:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]#[serde(deny_unknown_fields)]
pub struct CoverageEvidence{pub protocol:String,pub nav_components_complete:bool,pub nav_arithmetic_consistent:bool,pub confirmed_account_correspondences:Vec<AccountCorrespondence>,#[serde(default,skip_serializing_if="Option::is_none")]pub numeric:Option<NumericCoverage>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(deny_unknown_fields)]
pub struct Receipt{pub id:String,pub owner:String,pub raw_id:String,pub raw_sha256:String,pub parser_version:String,pub parsed_sha256:String,pub record:nanfeng_core::broker_flex_statement::NAVSnapshot,pub mapping:Mapping,pub known_ms:i64,pub start:Endpoint,pub end:Endpoint,pub local_basis:String,pub start_delta:Option<nanfeng_core::decimal::DecimalValue>,pub end_delta:Option<nanfeng_core::decimal::DecimalValue>,pub gaps:Vec<String>,pub status:String,#[serde(default,skip_serializing_if="Option::is_none")]pub coverage:Option<CoverageEvidence>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct View{pub receipt:Receipt,pub source_current:bool,pub local_basis_current:bool,pub coverage_current:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct RecoveredPage{pub rows:Vec<View>,pub next:Option<String>}
fn basis(a:&Endpoint,b:&Endpoint)->Result<String,String>{Ok(hash(&serde_json::to_vec(&(&a.assets.cursor,&a.net.prefix,&a.assets.fingerprint,&a.net.fingerprint,&b.assets.cursor,&b.net.prefix,&b.assets.fingerprint,&b.net.fingerprint)).map_err(err)?))}
fn queries(r:&nanfeng_core::broker_flex_statement::NAVSnapshot,m:&Mapping,known:i64)->Result<(Query,Query),String>{
 if m.source_account!=r.account||m.scope_id.is_empty()||!m.full_scope_confirmed||m.evidence.trim().is_empty()||m.evidence.len()>2048||!matches!(m.valuation_policy,ValuationPolicy::FundAssetsV3|ValuationPolicy::FundEntitlementsV4)||m.market_max_age_ms<=0||m.fx_max_age_ms<=0||m.fund_nav_max_age_ms<=0||!(-840..=840).contains(&m.market_offset){return Err("BROKER_NAV_SCOPE_REQUIRED".into())}
 let from=r.from_date.replace('-',"");let to=r.to_date.replace('-',"");let start=nanfeng_core::broker_cash_time::utc_ms(&m.start_local,m.start_offset)?;let end=nanfeng_core::broker_cash_time::utc_ms(&m.end_local,m.end_offset)?;
 let opening=nanfeng_core::broker_cash_time::utc_ms(&format!("{from};000000"),m.start_offset)?;
 let period_ok=match m.starting_boundary.as_str(){"period_open"=>m.start_local.split(';').next()==Some(from.as_str()),"prior_close"=>start>=opening-86400000&&start<opening,_=>false};
 if !period_ok||m.end_local.split(';').next()!=Some(to.as_str())||start>=end||end>known{return Err("BROKER_NAV_TIME_MISMATCH".into())}
 let make=|at_ms|Query{currency:r.base_currency.clone(),at_ms,known_ms:known,market_offset:m.market_offset,market_max_age:m.market_max_age_ms,fx_max_age:m.fx_max_age_ms,valuation_policy:m.valuation_policy,fund_scope:Some(FundScopeQuery{id:m.scope_id.clone(),nav_max_age_ms:m.fund_nav_max_age_ms})};Ok((make(start),make(end)))
}
fn endpoint_gaps(label:&str,e:&Endpoint,out:&mut Vec<String>){
 if e.assets.rows.iter().any(|r|r.term_deposit_principal.is_some_and(|d|d.to_string()!="0")){out.push(format!("{label}: source_term_deposit_correspondence_missing"))}
 if e.assets.total.is_none(){out.push(format!("{label}: asset_quote_fx_or_coverage_missing"))}
 for r in &e.assets.rows{for issue in &r.issues{out.push(format!("{label}: {issue}"))}}
 if let Some(p)=&e.assets.fund_portfolio{for row in &p.rows{if !row.issues.is_empty()||row.converted.as_ref().and_then(|c|c.amount).is_none(){out.push(format!("{label}: fund_nav_fx_or_coverage_missing"))}}}
 if e.net.report.net_assets.is_none(){out.push(format!("{label}: net_asset_debt_or_fx_missing"))}
 for r in &e.net.report.rows{if let Some(issue)=&r.issue{out.push(format!("{label}: {issue}"))}}
}
pub fn source_numeric_coverage(r:&nanfeng_core::broker_flex_statement::NAVSnapshot)->NumericCoverage{
 // Official IBKR Change in NAV: exclusive modes and parent/detail fields.
 // https://www.ibkrguides.com/reportingreference/reportguide/changeinnav_fq.htm
 let has=|k:&str|r.components.contains_key(k);let mtm=has("markToMarket");let ru=has("realized")||has("changeInUnrealized")||has("forexCommissions");
 let mode=if mtm&&!ru{Some("mark_to_market".to_string())}else if !mtm&&has("realized")&&has("changeInUnrealized")&&has("forexCommissions"){Some("realized_unrealized".to_string())}else{None};
 let mut gaps=vec![];if mode.is_none(){gaps.push("source_numeric_nav_mode_missing_or_conflicting".into())}
 // Extended provider amounts remain visible source evidence. A nonzero field
 // outside the existing calculation contract cannot silently certify a match.
 let zero:nanfeng_core::decimal::DecimalValue="0".parse().expect("decimal zero literal");
 for (key,value) in &r.components{if !nanfeng_core::broker_flex_statement::NAV_COMPONENT_FIELDS.contains(&key.as_str())&&*value!=zero{gaps.push(format!("source_numeric_nav_treatment_unverified:{key}"))}}
 let mut additive_fields=["depositsWithdrawals","assetTransfers","dividends","interest","advisorFees","clientFees","otherFees","commissions","transactionTax","salesTax","forexTranslation","linkingAdjustments","other"].map(String::from).to_vec();
 match mode.as_deref(){Some("mark_to_market")=>additive_fields.push("markToMarket".into()),Some("realized_unrealized")=>additive_fields.extend(["realized","changeInUnrealized","forexCommissions"].map(String::from)),_=>()}
 for k in &additive_fields{if !has(k){gaps.push(format!("source_numeric_nav_required:{k}"))}}
 // These items have conditional or balance semantics. Until the original
 // source supplies an unambiguous supported treatment, only explicit zero is
 // accepted; neither absence nor a nonzero value is silently folded into NAV.
 for k in ["feesReceivable","commissionsReceivable","taxReceivables","softDollars","netForexTrading"]{match r.components.get(k){Some(v) if v.to_string()=="0"=>(),_=>gaps.push(format!("source_numeric_nav_treatment_unverified:{k}"))}}
 // The official parent values already include these breakdowns. Never add
 // them again, and do not require the breakdown to prove its parent's value.
 let included_detail_fields=["internalCashTransfers","withholdingTax","withholding871m","changeInDividendAccruals","changeInInterestAccruals"].into_iter().filter(|k|has(k)).map(String::from).collect();
 let values=additive_fields.iter().filter_map(|k|r.components.get(k).copied()).collect::<Vec<_>>();
 let consistent=gaps.is_empty()&&nanfeng_core::decimal::DecimalValue::checked_sum_exact(&values).ok().and_then(|v|r.starting.amount.checked_add_exact(v).ok())==Some(r.ending.amount);
 if gaps.is_empty()&&!consistent{gaps.push("source_numeric_nav_arithmetic_inconsistent".into())}
 NumericCoverage{mode,additive_fields,included_detail_fields,gaps,consistent}
}
#[cfg(test)]mod native_component_coverage_tests{
 use super::source_numeric_coverage;
 #[test]fn additional_nonzero_provider_components_cannot_be_silently_certified(){
  let mut source:nanfeng_core::broker_flex_statement::NAVSnapshot=serde_json::from_value(serde_json::json!({"stable_id":"f".repeat(64),"account":"U_SYN","base_currency":"USD","from_date":"20260901","to_date":"20260930","starting":{"currency":"USD","amount":"100"},"ending":{"currency":"USD","amount":"110"},"components":{"markToMarket":"10","depositsWithdrawals":"0","assetTransfers":"0","dividends":"0","interest":"0","advisorFees":"0","clientFees":"0","otherFees":"0","commissions":"0","transactionTax":"0","salesTax":"0","forexTranslation":"0","linkingAdjustments":"0","other":"0","feesReceivable":"0","commissionsReceivable":"0","taxReceivables":"0","softDollars":"0","netForexTrading":"0"}})).unwrap();
  assert!(source_numeric_coverage(&source).consistent);
  source.components.insert("otherIncome".into(),"2".parse().unwrap());let coverage=source_numeric_coverage(&source);assert!(!coverage.consistent);assert!(coverage.gaps.iter().any(|s|s=="source_numeric_nav_treatment_unverified:otherIncome"));
  source.components.insert("otherIncome".into(),"0.00".parse().unwrap());assert!(source_numeric_coverage(&source).consistent);
 }
}
impl<K:KeyRepository> Ledger<K>{
 pub fn recovered_nav_receipts(&mut self,after:Option<&str>)->Result<RecoveredPage,String>{
  self.broker_month_read_identity()?;
  if !self.recovery_readonly{return Err("BROKER_NAV_RECOVERED_READ_REQUIRED".into())}
  if after.is_some_and(|v|v.len()!=32||!v.bytes().all(|b|b.is_ascii_hexdigit())){return Err("BROKER_NAV_RECEIPT_SCOPE".into())}
  let archived:Vec<ArchivedRow>=self.vault.database().read(|cn|cn.prepare("SELECT owner,id,raw_id,input_sha,receipt,sha FROM broker_nav_comparison WHERE owner=?1 AND id>?2 ORDER BY owner,id LIMIT 101")?.query_map(params![self.owner,after.unwrap_or("")],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?.collect()).map_err(err)?;
  let more=archived.len()>100;
  audit_rows(self.vault.database(),&self.owner,archived.iter().take(100).cloned().collect())?;
  let mut rows=Vec::new();
  for (_,id,raw,_,_,_) in archived.iter().take(100){let receipt=self.nav_load(raw,Some(id))?.ok_or("BROKER_NAV_RECEIPT_MISSING")?;rows.push(self.nav_view(receipt)?);}
  let next=if more{rows.last().map(|view|view.receipt.id.clone())}else{None};
  Ok(RecoveredPage{rows,next})
 }
 fn nav_endpoint(&mut self,q:&Query)->Result<Endpoint,String>{let (assets,net)=self.net_worth_preview(q)?;Ok(Endpoint{assets,net})}
 fn nav_load(&mut self,raw:&str,id:Option<&str>)->Result<Option<Receipt>,String>{
  let row:Option<(String,String)>=self.vault.database().read(|cn|if let Some(id)=id{cn.query_row("SELECT receipt,sha FROM broker_nav_comparison WHERE owner=?1 AND raw_id=?2 AND id=?3",params![self.owner,raw,id],|r|Ok((r.get(0)?,r.get(1)?))).optional()}else{cn.query_row("SELECT receipt,sha FROM broker_nav_comparison WHERE owner=?1 AND raw_id=?2 ORDER BY rowid DESC LIMIT 1",params![self.owner,raw],|r|Ok((r.get(0)?,r.get(1)?))).optional()}).map_err(err)?;
  row.map(|(json,sha)|{if hash(json.as_bytes())!=sha{return Err("BROKER_NAV_RECEIPT_INTEGRITY".into())}let r:Receipt=serde_json::from_str(&json).map_err(err)?;if r.owner!=self.owner||r.raw_id!=raw{return Err("BROKER_NAV_RECEIPT_SCOPE".into())}Ok(r)}).transpose()
 }
 fn nav_view(&mut self,r:Receipt)->Result<View,String>{
  if r.coverage.as_ref().is_some_and(|c|!matches!(c.protocol.as_str(),"original-confirmed-broker-account-nav-v1"|"original-confirmed-broker-account-nav-mode-v2"|"original-confirmed-broker-account-nav-etf-v3")){return Err("BROKER_NAV_PROTOCOL_UNSUPPORTED".into())}
  let source_current=self.broker_economic_latest(&r.raw_id).is_ok()&&self.broker_economic_current(&r.raw_id).is_ok_and(|p|p.raw_sha256==r.raw_sha256&&p.parsed_sha256==r.parsed_sha256&&p.parser_version==r.parser_version);
  let local_basis_current=(||{let a=self.nav_endpoint(&r.start.assets.query)?;let b=self.nav_endpoint(&r.end.assets.query)?;Ok::<_,String>(basis(&a,&b)?==r.local_basis)})().unwrap_or(false);let coverage_current=r.coverage.as_ref().is_some_and(|c|matches!(c.protocol.as_str(),"original-confirmed-broker-account-nav-mode-v2"|"original-confirmed-broker-account-nav-etf-v3"));Ok(View{receipt:r,source_current,local_basis_current,coverage_current})
 }
 pub fn broker_nav_receipt(&mut self,raw:&str,id:Option<&str>)->Result<Option<View>,String>{if self.recovery_readonly{self.broker_month_read_identity()?}else{self.broker_month_source_identity()?;}self.nav_load(raw,id)?.map(|r|self.nav_view(r)).transpose()}
 pub fn broker_nav_compare(&mut self,id:&str,raw:&str,stable:&str,mapping:Mapping,known:i64)->Result<View,String>{
  self.financial_writable()?;self.broker_month_source_identity()?;if id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit()){return Err("BROKER_NAV_COMMAND_INVALID".into())}
  let input=hash(&serde_json::to_vec(&(raw,stable,&mapping)).map_err(err)?);let prior:Option<(String,String)>=self.vault.database().read(|cn|cn.query_row("SELECT raw_id,input_sha FROM broker_nav_comparison WHERE owner=?1 AND id=?2",params![self.owner,id],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(err)?;
  if let Some((prior_raw,h))=prior{if prior_raw!=raw||h!=input{return Err("BROKER_NAV_COMMAND_CONFLICT".into())}let r=self.nav_load(raw,Some(id))?.ok_or("BROKER_NAV_RECEIPT_MISSING")?;return self.nav_view(r)}
  self.broker_economic_latest(raw)?;let p=self.broker_economic_current(raw)?;let record=p.source.nav_snapshots.iter().find(|r|r.stable_id==stable).ok_or("BROKER_NAV_SOURCE_MISSING")?.clone();let (q0,q1)=queries(&record,&mapping,known)?;
  let start=self.nav_endpoint(&q0)?;let end=self.nav_endpoint(&q1)?;let mut gaps=vec![];
  let numeric=source_numeric_coverage(&record);let nav_components_complete=numeric.gaps.is_empty();let nav_arithmetic_consistent=numeric.consistent;gaps.extend(numeric.gaps.clone());
  let scope=end.assets.fund_portfolio.as_ref().ok_or("BROKER_NAV_SCOPE_MISSING")?;
  if scope.scope.owner!=self.owner||scope.scope.id!=mapping.scope_id{return Err("BROKER_NAV_SCOPE_MISMATCH".into())}
  let start_scope=&start.assets.fund_portfolio.as_ref().ok_or("BROKER_NAV_SCOPE_MISSING")?.scope;
  if serde_json::to_value(start_scope).map_err(err)?!=serde_json::to_value(&scope.scope).map_err(err)?{gaps.push("endpoint_scope_membership_changed".into())}
  // Use the original confirmed trade/cash mapping owner. A new NAV checkbox
  // never installs or substitutes for this stable source/currency relation.
  let mut confirmed_account_correspondences=vec![];
  if mapping.account_links.len()!=scope.scope.cash_accounts.len(){gaps.push("source_account_scope_mapping_incomplete".into())}
  for account in &scope.scope.cash_accounts{let links:Vec<_>=mapping.account_links.iter().filter(|l|l.account==*account).collect();if links.len()!=1||links[0].source_account!=record.account||links[0].evidence.trim().is_empty(){gaps.push("selected_account_not_mapped_to_source_nav".into());continue}
   let local=self.account(account)?;
   if self.activity_cash_mapping(&record.account,&local.currency)?.as_deref()!=Some(account.as_str()){gaps.push("source_account_to_local_scope_confirmed_correspondence_missing".into());continue}
   confirmed_account_correspondences.push(AccountCorrespondence{account:account.clone(),currency:local.currency,source_account:record.account.clone()});
  }
  if !p.source.unsupported_positions.is_empty(){gaps.push("unsupported_source_positions".into())}
  if !p.source.unsupported_trades.is_empty(){gaps.push("unsupported_source_trades".into())}
  if !scope.scope.groups.is_empty(){gaps.push("source_fund_group_mapping_unverified".into())}
  let securities=self.securities()?;let mut mapped=std::collections::BTreeSet::new();
  for pos in &p.source.positions{
   let links:Vec<_>=mapping.position_links.iter().filter(|l|l.stable_id==pos.stable_id).collect();
   let local=links.first().and_then(|l|securities.iter().find(|s|s.listing==l.listing));
   if links.len()!=1||pos.asset_category!="STK"||pos.side!="Long"||pos.multiplier.to_string()!="1"||local.is_none_or(|s|!matches!(s.kind,nanfeng_core::securities::InstrumentKind::Stock|nanfeng_core::securities::InstrumentKind::Etf)||s.currency!=pos.currency)||local.is_some_and(|s|s.kind==nanfeng_core::securities::InstrumentKind::Etf&&(links[0].conid.as_deref()!=Some(pos.conid.as_str())||s.from_ms>q1.at_ms)){gaps.push("source_position_mapping_or_asset_semantics_missing".into());continue}
   let s=local.unwrap();mapped.insert((s.catalog.clone(),s.instrument.clone()));
   if !end.assets.rows.iter().filter_map(|r|r.security_positions.as_ref()).flatten().any(|v|v.request.scope.catalog==s.catalog&&v.request.scope.instrument==s.instrument){gaps.push("mapped_source_position_not_in_selected_scope".into())}
  }
  if mapping.position_links.len()!=p.source.positions.len(){gaps.push("position_scope_mapping_incomplete".into())}
  for pos in end.assets.rows.iter().filter_map(|r|r.security_positions.as_ref()).flatten(){if !mapped.contains(&(pos.request.scope.catalog.clone(),pos.request.scope.instrument.clone())){gaps.push("selected_local_position_not_in_source_scope".into())}}
  endpoint_gaps("start",&start,&mut gaps);endpoint_gaps("end",&end,&mut gaps);gaps.sort();gaps.dedup();
  let start_delta=start.net.report.net_assets.map(|n|n.checked_sub_exact(record.starting.amount).map_err(err)).transpose()?;let end_delta=end.net.report.net_assets.map(|n|n.checked_sub_exact(record.ending.amount).map_err(err)).transpose()?;
  let zero="0".parse::<nanfeng_core::decimal::DecimalValue>().map_err(err)?;let status=if !gaps.is_empty()||start_delta.is_none()||end_delta.is_none(){"unknown"}else if start_delta==Some(zero)&&end_delta==Some(zero){"matched"}else{"difference"};
  let etf=mapping.position_links.iter().any(|l|securities.iter().any(|s|s.listing==l.listing&&s.kind==nanfeng_core::securities::InstrumentKind::Etf));
  let coverage=Some(CoverageEvidence{protocol:if etf{"original-confirmed-broker-account-nav-etf-v3"}else{"original-confirmed-broker-account-nav-mode-v2"}.into(),nav_components_complete,nav_arithmetic_consistent,confirmed_account_correspondences,numeric:Some(numeric)});
  let local_basis=basis(&start,&end)?;let r=Receipt{id:id.into(),owner:self.owner.clone(),raw_id:raw.into(),raw_sha256:p.raw_sha256,parser_version:p.parser_version,parsed_sha256:p.parsed_sha256,record,mapping,known_ms:known,start,end,local_basis,start_delta,end_delta,gaps,status:status.into(),coverage};let json=serde_json::to_string(&r).map_err(err)?;
  self.vault.database().write(|tx|{tx.execute("INSERT INTO broker_nav_comparison VALUES(?1,?2,?3,?4,?5,?6)",params![self.owner,id,raw,input,json,hash(json.as_bytes())])?;Ok(())}).map_err(err)?;self.nav_view(r)
 }
}
pub(crate) fn audit_facts(db:&EncryptedDatabase,owner:&str)->Result<(),String>{
 let exists:bool=db.read(|cn|cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='broker_nav_comparison' AND type='table')",[],|r|r.get(0))).map_err(err)?;if !exists{return Ok(())}
 let rows:Vec<(String,String,String,String,String,String)>=db.read(|cn|cn.prepare("SELECT owner,id,raw_id,input_sha,receipt,sha FROM broker_nav_comparison ORDER BY owner,id")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?.collect()).map_err(err)?;
 audit_rows(db,owner,rows)
}
type ArchivedRow=(String,String,String,String,String,String);
fn audit_rows(db:&EncryptedDatabase,owner:&str,rows:Vec<ArchivedRow>)->Result<(),String>{
 for (o,id,raw,input,json,sha) in rows{if o!=owner||hash(json.as_bytes())!=sha{return Err("BROKER_NAV_RECEIPT_INTEGRITY".into())}let r:Receipt=serde_json::from_str(&json).map_err(err)?;let p=crate::broker_months::load_parsed(db,owner,&raw,&r.parser_version)?.ok_or("BROKER_NAV_RECEIPT_SOURCE_MISSING")?;
  if r.owner!=owner||r.id!=id||r.raw_id!=raw||hash(&serde_json::to_vec(&(&raw,&r.record.stable_id,&r.mapping)).map_err(err)?)!=input||r.raw_sha256!=p.raw_sha256||r.parsed_sha256!=p.parsed_sha256||!p.source.nav_snapshots.contains(&r.record)||basis(&r.start,&r.end)?!=r.local_basis{return Err("BROKER_NAV_RECEIPT_SCOPE".into())}
  if !p.source.unsupported_positions.is_empty()&&(r.status!="unknown"||!r.gaps.iter().any(|g|g=="unsupported_source_positions")){return Err("BROKER_NAV_COVERAGE_INTEGRITY".into())}
  if !p.source.unsupported_trades.is_empty()&&(r.status!="unknown"||!r.gaps.iter().any(|g|g=="unsupported_source_trades")){return Err("BROKER_NAV_COVERAGE_INTEGRITY".into())}
  if let Some(c)=&r.coverage{let numeric=source_numeric_coverage(&r.record);let legacy=c.protocol=="original-confirmed-broker-account-nav-v1";
   let (complete,consistent,numeric_matches)=if legacy{let complete=nanfeng_core::broker_flex_statement::NAV_COMPONENT_FIELDS.iter().all(|k|r.record.components.contains_key(*k));let sum=nanfeng_core::decimal::DecimalValue::checked_sum_exact(&r.record.components.values().copied().collect::<Vec<_>>()).ok().and_then(|v|r.record.starting.amount.checked_add_exact(v).ok());(complete,complete&&sum==Some(r.record.ending.amount),c.numeric.is_none())}else{(numeric.gaps.is_empty(),numeric.consistent,c.numeric.as_ref()==Some(&numeric))};
   if !legacy&&!matches!(c.protocol.as_str(),"original-confirmed-broker-account-nav-mode-v2"|"original-confirmed-broker-account-nav-etf-v3")||!numeric_matches||c.nav_components_complete!=complete||c.nav_arithmetic_consistent!=consistent||c.confirmed_account_correspondences.iter().any(|a|a.source_account!=r.record.account||!r.mapping.account_links.iter().any(|l|l.account==a.account&&l.source_account==a.source_account)||!r.end.assets.rows.iter().any(|v|v.account==a.account&&v.currency==a.currency)){return Err("BROKER_NAV_COVERAGE_INTEGRITY".into())}
   if c.protocol=="original-confirmed-broker-account-nav-etf-v3"&&r.status!="unknown"&&r.mapping.position_links.iter().any(|l|l.conid.as_ref().is_some_and(|conid|!p.source.positions.iter().any(|s|s.stable_id==l.stable_id&&s.conid==*conid))){return Err("BROKER_NAV_COVERAGE_INTEGRITY".into())}
   let sd=r.start.net.report.net_assets.map(|n|n.checked_sub_exact(r.record.starting.amount).map_err(err)).transpose()?;let ed=r.end.net.report.net_assets.map(|n|n.checked_sub_exact(r.record.ending.amount).map_err(err)).transpose()?;
   let zero="0".parse::<nanfeng_core::decimal::DecimalValue>().map_err(err)?;let expected=if !r.gaps.is_empty()||sd.is_none()||ed.is_none(){"unknown"}else if sd==Some(zero)&&ed==Some(zero){"matched"}else{"difference"};
   if r.start_delta!=sd||r.end_delta!=ed||r.status!=expected||r.status!="unknown"&&(!complete||!consistent||c.confirmed_account_correspondences.len()!=r.mapping.account_links.len()){return Err("BROKER_NAV_COVERAGE_INTEGRITY".into())}
  }
  let (a,b)=queries(&r.record,&r.mapping,r.known_ms)?;if serde_json::to_value(a).map_err(err)?!=serde_json::to_value(&r.start.assets.query).map_err(err)?||serde_json::to_value(b).map_err(err)?!=serde_json::to_value(&r.end.assets.query).map_err(err)?||r.start.net.report.asset_fingerprint!=r.start.assets.fingerprint||r.end.net.report.asset_fingerprint!=r.end.assets.fingerprint{return Err("BROKER_NAV_RECEIPT_SCOPE".into())}
 }Ok(())
}
