//! Source comparison receipts, never a financial truth or calibration writer.
use serde::{Serialize,Deserialize};
use rusqlite::{params,OptionalExtension};
use sha2::{Digest,Sha256};
use crate::{credentials::KeyRepository,ledger_workflow::{Ledger,SecurityInfo}};
pub const SCHEMA:&str="CREATE TABLE broker_position_comparison(owner TEXT NOT NULL,id TEXT NOT NULL,raw_id TEXT NOT NULL,input_sha TEXT NOT NULL,receipt TEXT NOT NULL,sha TEXT NOT NULL,PRIMARY KEY(owner,id));";
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mapping{pub account:String,pub conid:String,pub security:SecurityInfo,pub report_clock:String,pub offset_minutes:i32,pub quantity_basis:String,pub coverage:String,pub evidence:String,
 #[serde(default,skip_serializing_if="Option::is_none")] pub cost_policy:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")] pub account_relation:Option<AccountRelation>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AccountRelation{pub broker_account:String,pub ledger_account:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CostProof{pub version:u32,pub quantity_status:String,pub cost_status:String,pub source_cost:Option<nanfeng_core::decimal::DecimalValue>,pub local_cost:Option<nanfeng_core::decimal::DecimalValue>,pub source_policy:String,pub local_policy:Option<String>,pub confirmed_account:Option<String>,pub reason:String,
 #[serde(default,skip_serializing_if="Option::is_none")]pub confirmation_prefix:Option<crate::financial_files::BrokerConfirmationPrefix>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt{pub id:String,pub owner:String,pub raw_id:String,pub raw_sha256:String,pub parser_version:String,pub parsed_sha256:String,pub record:nanfeng_core::broker_flex_positions::Position,pub mapping:Mapping,pub as_of_ms:i64,pub known_ms:i64,pub local:Option<nanfeng_core::position_projection::PositionProjection>,pub local_quantity:Option<nanfeng_core::decimal::DecimalValue>,pub local_basis:String,pub status:String,pub reason:String,
 #[serde(default,skip_serializing_if="Option::is_none")] pub cost_proof:Option<CostProof>}
fn cost_proof(record:&nanfeng_core::broker_flex_positions::Position,mapping:&Mapping,local:Option<&nanfeng_core::position_projection::PositionProjection>,quantity_status:&str,supported:bool,confirmed:Option<&str>)->CostProof{
 let zero:nanfeng_core::decimal::DecimalValue="0".parse().expect("constant zero");
 let policy=local.map(|p|p.cost_basis_version.clone());
 let supported_policy=policy.as_deref().is_some_and(|v|[nanfeng_core::position_projection::COST_BASIS_VERSION,nanfeng_core::position_projection::COST_BASIS_V2,nanfeng_core::position_projection::COST_BASIS_V3].contains(&v));
 let (amount,reason)=if !supported{(None,"资产或方向不适用")}else if confirmed!=Some(mapping.account.as_str()){(None,"原Trade/Cash已确认券商账户关系待补；客户端声明不是原映射证明")}else if mapping.cost_policy.as_deref()!=Some("reported_amount_vs_original_book_cost")||mapping.account_relation.is_none(){(None,"未明确核对原券商账户与本人账本关系及成本金额比较政策")}else if local.is_none(){(None,"本地历史投影不足，不补零")}else if !supported_policy{(None,"本地成本版本不适用")}else if mapping.quantity_basis=="settled"&&local.is_some_and(|p|p.unsettled_quantity!=zero){(None,"存在未交收数量，完整交易日账面成本不是已交收成本")}else{(local.map(|p|p.book_cost),"原券商成本金额与原移动平均账面成本分别保留；仅比较金额，不认证税务或算法一致")};
 let status=match (record.cost_basis_money,amount){(Some(a),Some(b)) if (a.is_positive()||a==zero)&&(b.is_positive()||b==zero)=>if a==b{"matched"}else{"difference"},_=>"unknown"};
 CostProof{version:2,quantity_status:quantity_status.into(),cost_status:status.into(),source_cost:record.cost_basis_money,local_cost:amount,source_policy:"ibkr_reported_cost_basis_money".into(),local_policy:policy,confirmed_account:confirmed.map(str::to_owned),confirmation_prefix:None,reason:if record.cost_basis_money.is_none(){"来源未提供成本，不用市价或手续费推算".into()}else{reason.into()}}
}
fn overall(proof:&CostProof)->&'static str{if proof.quantity_status=="difference"||proof.cost_status=="difference"{"difference"}else if proof.quantity_status=="matched"&&proof.cost_status=="matched"{"matched"}else{"unknown"}}
// Policy is frozen in each receipt, independently of parser and cost algorithm.
// v2 (and historical no-proof receipts) must retain their Stock-only meaning.
pub const COMPARISON_POLICY_VERSION:u32=3;
fn supported(record:&nanfeng_core::broker_flex_positions::Position,kind:nanfeng_core::securities::InstrumentKind,version:u32)->bool{
 use nanfeng_core::securities::InstrumentKind;
 record.asset_category=="STK"&&record.side=="Long"&&record.multiplier.to_string()=="1"&&match version{
  2=>kind==InstrumentKind::Stock,
  3=>matches!(kind,InstrumentKind::Stock|InstrumentKind::Etf),
  _=>false,
 }
}
fn current_cost_proof(record:&nanfeng_core::broker_flex_positions::Position,mapping:&Mapping,local:Option<&nanfeng_core::position_projection::PositionProjection>,quantity_status:&str,is_supported:bool,confirmed:Option<&str>)->CostProof{
 let mut proof=cost_proof(record,mapping,local,quantity_status,is_supported,confirmed);
 proof.version=if mapping.security.kind==nanfeng_core::securities::InstrumentKind::Etf{COMPARISON_POLICY_VERSION}else{2};proof
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct View{pub receipt:Receipt,pub source_current:bool,pub local_basis_current:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct RecoveredPage{pub rows:Vec<View>,pub next:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageMapping{pub conid:String,pub security:SecurityInfo}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageScope{pub account:String,pub currency:String,pub report_clock:String,pub offset_minutes:i32,pub quantity_basis:String,pub mappings:Vec<CoverageMapping>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct CoverageRow{pub status:String,pub quantity_status:String,pub cost_status:String,pub reason:String,pub symbol:String,pub source:Option<nanfeng_core::broker_flex_positions::Position>,pub local:Option<nanfeng_core::position_projection::PositionProjection>,pub local_quantity:Option<nanfeng_core::decimal::DecimalValue>,pub source_cost:Option<nanfeng_core::decimal::DecimalValue>,pub local_cost:Option<nanfeng_core::decimal::DecimalValue>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct CoverageReport{pub owner:String,pub raw_id:String,pub raw_sha256:String,pub parsed_sha256:String,pub parser_version:String,pub comparison_policy_version:u32,pub scope:CoverageScope,pub broker_account:String,pub as_of_ms:i64,pub known_ms:i64,pub status:String,pub source_scope_complete:bool,pub reason:String,pub source_count:usize,pub other_currency_source_count:usize,pub local_count:usize,pub rows:Vec<CoverageRow>}
fn validate_confirmed_account(db:&crate::vault::EncryptedDatabase,owner:&str,r:&Receipt)->Result<(),String>{
 if let Some(proof)=&r.cost_proof{
  // An old v2 Unknown has no sequence witness. Keep it Unknown rather than
  // guessing causal order from equal millisecond timestamps.
  if proof.confirmation_prefix.is_none()&&proof.confirmed_account.is_none(){return Ok(())}
  let original=crate::financial_files::confirmed_broker_account_at(db,owner,&r.record.account,&r.record.currency,r.known_ms,proof.confirmation_prefix.as_ref())?;
  if proof.confirmed_account!=original{return Err("BROKER_POSITION_RECEIPT_ACCOUNT_RELATION_MISMATCH".into())}
 }
 Ok(())
}
/// Audit immutable historical receipts against their original archived parser
/// version, never the latest source or a newly calculated portfolio projection.
pub(crate) fn audit_facts(db:&crate::vault::EncryptedDatabase,owner:&str)->Result<Vec<u8>,String>{
 let installed:bool=db.read(|cn|cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='broker_position_comparison')",[],|r|r.get(0))).map_err(err)?;
 if !installed{return Ok(vec![])}
 let rows:Vec<(String,String,String,String,String,String)>=db.read(|cn|cn.prepare("SELECT owner,id,raw_id,input_sha,receipt,sha FROM broker_position_comparison ORDER BY owner,id")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?.collect()).map_err(err)?;
 for (stored_owner,id,raw,input,json,sha) in &rows{
  if stored_owner!=owner||hash(json.as_bytes())!=*sha{return Err("BROKER_POSITION_RECEIPT_INTEGRITY".into())}
  let r:Receipt=serde_json::from_str(json).map_err(|_|"BROKER_POSITION_RECEIPT_INTEGRITY")?;
  if r.owner!=owner||r.id!=*id||r.raw_id!=*raw||id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit())||hash(&serde_json::to_vec(&(raw,&r.record.stable_id,&r.mapping)).map_err(err)?)!=*input{return Err("BROKER_POSITION_RECEIPT_SCOPE".into())}
  let parsed=crate::broker_months::load_parsed(db,owner,raw,&r.parser_version)?.ok_or("BROKER_POSITION_RECEIPT_SOURCE_MISSING")?;
  if parsed.raw_sha256!=r.raw_sha256||parsed.parsed_sha256!=r.parsed_sha256||!parsed.source.positions.iter().any(|p|p==&r.record)||r.mapping.conid!=r.record.conid||r.mapping.coverage!="single_record"||!matches!(r.mapping.quantity_basis.as_str(),"settled"|"trade_date")||r.mapping.evidence.trim().is_empty()||r.mapping.evidence.len()>2048{return Err("BROKER_POSITION_RECEIPT_SOURCE_MISMATCH".into())}
  let (raw_bytes,raw_hash):(Vec<u8>,String)=db.read(|cn|cn.query_row("SELECT bytes,sha256 FROM broker_month_raw WHERE owner=?1 AND id=?2",params![owner,raw],|row|Ok((row.get(0)?,row.get(1)?)))).map_err(err)?;
  if hash(&raw_bytes)!=raw_hash||raw_hash!=r.raw_sha256{return Err("BROKER_POSITION_RECEIPT_SOURCE_MISMATCH".into())}
  let account=crate::ledger_workflow::read_accounts(db)?.into_iter().find(|a|a.id==r.mapping.account).ok_or("BROKER_POSITION_RECEIPT_ACCOUNT_MISSING")?;
  let date=r.record.report_date.replace('-',"");let as_of=nanfeng_core::broker_cash_time::utc_ms(&format!("{date};{}",r.mapping.report_clock),r.mapping.offset_minutes)?;
  if account.currency!=r.record.currency||r.mapping.security.currency!=r.record.currency||r.record.account!=parsed.source.account||as_of!=r.as_of_ms||r.known_ms<as_of||as_of<=account.opening_ms||r.mapping.security.from_ms>as_of||r.local_basis.is_empty(){return Err("BROKER_POSITION_RECEIPT_SCOPE".into())}
  let version=r.cost_proof.as_ref().map(|p|p.version).unwrap_or(2);
  if !matches!(version,2|3){return Err("BROKER_POSITION_RECEIPT_POLICY_UNSUPPORTED".into())}
  let supported=supported(&r.record,r.mapping.security.kind,version);
  let quantity=r.local.as_ref().map(|p|if r.mapping.quantity_basis=="settled"{Ok(p.settled_quantity)}else{nanfeng_core::decimal::DecimalValue::checked_sum_exact(&[p.settled_quantity,p.unsettled_quantity]).map_err(err)}).transpose()?;
  let expected_status=if !supported||quantity.is_none(){"unknown"}else if quantity==Some(r.record.quantity){"matched"}else{"difference"};
  if r.local.as_ref().is_some_and(|p|p.owner!=r.owner||p.account!=r.mapping.account||p.as_of_ms!=r.as_of_ms||p.catalog!=r.mapping.security.catalog||p.instrument!=r.mapping.security.instrument||p.currency!=r.record.currency)||quantity!=r.local_quantity{return Err("BROKER_POSITION_RECEIPT_PROJECTION_MISMATCH".into())}
  if let Some(proof)=&r.cost_proof{
   validate_confirmed_account(db,owner,&r)?;
   if r.mapping.account_relation.as_ref().is_some_and(|v|v.broker_account!=r.record.account||v.ledger_account!=r.mapping.account){return Err("BROKER_POSITION_RECEIPT_SCOPE".into())}
   if proof.confirmed_account.as_deref().is_some_and(|v|v!=r.mapping.account){return Err("BROKER_POSITION_RECEIPT_SCOPE".into())}
   let mut expected=cost_proof(&r.record,&r.mapping,r.local.as_ref(),expected_status,supported,proof.confirmed_account.as_deref());expected.version=version;expected.confirmation_prefix=proof.confirmation_prefix.clone();
   if *proof!=expected||r.status!=overall(&expected){return Err("BROKER_POSITION_RECEIPT_PROJECTION_MISMATCH".into())}
  }else if r.status!=expected_status||r.record.cost_basis_money.is_none()||r.mapping.cost_policy.is_some()||r.mapping.account_relation.is_some(){return Err("BROKER_POSITION_RECEIPT_PROJECTION_MISMATCH".into())}
 }
 serde_json::to_vec(&rows).map_err(err)
}
impl<K:KeyRepository> Ledger<K>{
 /// Enumerate both sides through the original projection. This is an ephemeral
 /// source review, never a new financial truth, calibration or historical receipt.
 pub fn broker_position_coverage(&mut self,raw_id:&str,scope:CoverageScope,now:i64)->Result<CoverageReport,String>{
  self.broker_month_source_identity()?;self.broker_economic_latest(raw_id)?;let parsed=self.broker_economic_current(raw_id)?;
  if !matches!(scope.quantity_basis.as_str(),"settled"|"trade_date")||scope.mappings.len()>10000{return Err("BROKER_POSITION_SCOPE_REQUIRED".into())}
  let account=self.account(&scope.account)?;
  if account.currency!=scope.currency{return Err("BROKER_POSITION_MAPPING_MISMATCH".into())}
  let confirmed=self.activity_cash_mapping(&parsed.source.account,&scope.currency)?;
  if confirmed.as_deref()!=Some(scope.account.as_str()){return Err("BROKER_POSITION_CONFIRMED_ACCOUNT_MAPPING_MISMATCH".into())}
  let raw:Vec<u8>=self.vault.database().read(|cn|cn.query_row("SELECT bytes FROM broker_month_raw WHERE owner=?1 AND id=?2",params![self.owner,raw_id],|r|r.get(0))).map_err(err)?;
  let envelope=nanfeng_core::broker_flex_month::inspect(&raw,&parsed.source.period,&parsed.source.account).map_err(|e|format!("{e:?}"))?;
  let as_of=nanfeng_core::broker_cash_time::utc_ms(&format!("{};{}",envelope.to_date,scope.report_clock),scope.offset_minutes)?;
  if as_of>now||as_of<=account.opening_ms{return Err("BROKER_POSITION_TIME_MISMATCH".into())}
  let securities=self.securities()?;let mut conids=std::collections::BTreeSet::new();let mut targets=std::collections::BTreeSet::new();
  for m in &scope.mappings{
   if !conids.insert(&m.conid)||!targets.insert((&m.security.catalog,&m.security.instrument))||!securities.contains(&m.security)||m.security.currency!=scope.currency||m.security.from_ms>as_of||!parsed.source.positions.iter().any(|p|p.conid==m.conid&&p.currency==scope.currency){return Err("BROKER_POSITION_MAPPING_MISMATCH".into())}
  }
  let snapshot=self.read_at(&scope.account,as_of,now)?;let zero:nanfeng_core::decimal::DecimalValue="0".parse().expect("zero");
  let locals:Vec<_>=snapshot.view.positions.into_iter().filter(|p|p.settled_quantity!=zero||p.unsettled_quantity!=zero||p.book_cost!=zero).collect();
  let quantity=|p:&nanfeng_core::position_projection::PositionProjection|if scope.quantity_basis=="settled"{Ok(p.settled_quantity)}else{nanfeng_core::decimal::DecimalValue::checked_sum_exact(&[p.settled_quantity,p.unsettled_quantity]).map_err(err)};
  let all_sources:Vec<_>=parsed.source.positions.iter().chain(parsed.source.unsupported_positions.iter()).collect();
  let sources:Vec<_>=all_sources.iter().copied().filter(|p|p.currency==scope.currency).collect();let mut covered=std::collections::BTreeSet::new();let mut rows=vec![];
  for record in &sources{
   let mapping=scope.mappings.iter().find(|m|m.conid==record.conid);let supported=supported(record,mapping.map(|m|m.security.kind).unwrap_or(nanfeng_core::securities::InstrumentKind::Stock),COMPARISON_POLICY_VERSION);
   let local=mapping.and_then(|m|locals.iter().find(|p|p.catalog==m.security.catalog&&p.instrument==m.security.instrument)).cloned();
   if let Some(m)=mapping{covered.insert((m.security.catalog.clone(),m.security.instrument.clone()));}
   let local_quantity=local.as_ref().map(&quantity).transpose()?;
   let qs=if !supported||mapping.is_none()||local.is_none(){"unknown"}else if local_quantity==Some(record.quantity){"matched"}else{"difference"};
   let proof=mapping.map(|m|cost_proof(record,&Mapping{account:scope.account.clone(),conid:m.conid.clone(),security:m.security.clone(),report_clock:scope.report_clock.clone(),offset_minutes:scope.offset_minutes,quantity_basis:scope.quantity_basis.clone(),coverage:"single_record".into(),evidence:"Original confirmed account scope, readonly enumeration".into(),cost_policy:Some("reported_amount_vs_original_book_cost".into()),account_relation:Some(AccountRelation{broker_account:parsed.source.account.clone(),ledger_account:scope.account.clone()})},local.as_ref(),qs,supported,confirmed.as_deref()));
   let (status,reason)=if !supported{("unsupported","此来源资产、方向或乘数超出原股票投影比较边界")}else if mapping.is_none(){("unmapped","未提供本人Conid到稳定证券映射，不按symbol猜测")}else if local.is_none(){("missing_local","已解析来源有此持仓，本地非零历史投影缺失；不补零")}else{(proof.as_ref().map(overall).unwrap_or("unknown"),proof.as_ref().map(|p|p.reason.as_str()).unwrap_or("数量或成本条件待补"))};
   rows.push(CoverageRow{status:status.into(),quantity_status:qs.into(),cost_status:proof.as_ref().map(|p|p.cost_status.clone()).unwrap_or("unknown".into()),reason:reason.into(),symbol:record.symbol.clone(),source:Some((**record).clone()),local,local_quantity,source_cost:record.cost_basis_money,local_cost:proof.and_then(|p|p.local_cost)});
  }
  for p in &locals{if !covered.contains(&(p.catalog.clone(),p.instrument.clone())){rows.push(CoverageRow{status:"missing_source".into(),quantity_status:"unknown".into(),cost_status:"unknown".into(),reason:"本地非零持仓未被这份已解析来源映射覆盖；Query完整性未认证，不能认定真实零持仓或漏报".into(),symbol:securities.iter().find(|s|s.catalog==p.catalog&&s.instrument==p.instrument).map(|s|s.symbol.clone()).unwrap_or(p.instrument.clone()),source:None,local:Some(p.clone()),local_quantity:Some(quantity(p)?),source_cost:None,local_cost:Some(p.book_cost)});}}
  Ok(CoverageReport{owner:self.owner.clone(),raw_id:raw_id.into(),raw_sha256:parsed.raw_sha256,parsed_sha256:parsed.parsed_sha256,parser_version:parsed.parser_version,comparison_policy_version:COMPARISON_POLICY_VERSION,scope,broker_account:parsed.source.account,as_of_ms:as_of,known_ms:now,status:"partial".into(),source_scope_complete:false,reason:format!("暂不支持交易来源 {} 行，交易金融语义未核；仅已解析原币来源与原本地投影覆盖审阅；完整Query字段/过滤及全账户范围未认证。空段、逐项一致、未映射或不支持均不能宣称账户对账完成",parsed.source.unsupported_trades.len()),source_count:sources.len(),other_currency_source_count:all_sources.len()-sources.len(),local_count:locals.len(),rows})
 }
 pub fn recovered_position_receipts(&mut self,after:Option<&str>)->Result<RecoveredPage,String>{
  self.broker_month_read_identity()?;if !self.recovery_readonly{return Err("BROKER_POSITION_RECOVERED_READ_REQUIRED".into())}
  if after.is_some_and(|v|v.len()!=32||!v.bytes().all(|b|b.is_ascii_hexdigit())){return Err("BROKER_POSITION_RECEIPT_SCOPE".into())}
  audit_facts(self.vault.database(),&self.owner)?;
  let ids:Vec<(String,String)>=self.vault.database().read(|cn|cn.prepare("SELECT id,raw_id FROM broker_position_comparison WHERE owner=?1 AND id>?2 ORDER BY id LIMIT 101")?.query_map(params![self.owner,after.unwrap_or("")],|r|Ok((r.get(0)?,r.get(1)?)))?.collect()).map_err(err)?;
  let more=ids.len()>100;let mut rows=vec![];
  for (id,raw) in ids.iter().take(100){let receipt=self.position_comparison_load(Some(id),raw)?.ok_or("BROKER_POSITION_RECEIPT_MISSING")?;rows.push(self.position_comparison_view(receipt)?);}
  let next=if more{rows.last().map(|v|v.receipt.id.clone())}else{None};Ok(RecoveredPage{rows,next})
 }
 fn position_comparison_load(&mut self,id:Option<&str>,raw:&str)->Result<Option<Receipt>,String>{
  let stored:Option<(String,String)>=self.vault.database().read(|cn|{
   if let Some(id)=id{cn.query_row("SELECT receipt,sha FROM broker_position_comparison WHERE owner=?1 AND id=?2 AND raw_id=?3",params![self.owner,id,raw],|r|Ok((r.get(0)?,r.get(1)?))).optional()}
   else{cn.query_row("SELECT receipt,sha FROM broker_position_comparison WHERE owner=?1 AND raw_id=?2 ORDER BY rowid DESC LIMIT 1",params![self.owner,raw],|r|Ok((r.get(0)?,r.get(1)?))).optional()}
  }).map_err(err)?;
  stored.map(|(json,sha)|{if hash(json.as_bytes())!=sha{return Err("BROKER_POSITION_RECEIPT_INTEGRITY".into())}let r:Receipt=serde_json::from_str(&json).map_err(err)?;if r.owner!=self.owner||r.raw_id!=raw{return Err("BROKER_POSITION_RECEIPT_SCOPE".into())}validate_confirmed_account(self.vault.database(),&self.owner,&r)?;Ok(r)}).transpose()
 }
 fn position_comparison_view(&mut self,r:Receipt)->Result<View,String>{
  let source_current=self.broker_economic_latest(&r.raw_id).is_ok()&&self.broker_economic_current(&r.raw_id).is_ok_and(|p|p.raw_sha256==r.raw_sha256&&p.parsed_sha256==r.parsed_sha256&&p.parser_version==r.parser_version);
  let local_basis_current=self.basis(&r.mapping.account).is_ok_and(|b|b==r.local_basis);
  Ok(View{receipt:r,source_current,local_basis_current})
 }
 pub fn broker_position_receipt(&mut self,raw_id:&str,id:Option<&str>)->Result<Option<View>,String>{
  self.broker_month_read_identity()?;self.position_comparison_load(id,raw_id)?.map(|r|self.position_comparison_view(r)).transpose()
 }
 pub fn broker_position_compare(&mut self,id:&str,raw_id:&str,stable_id:&str,mapping:Mapping,now:i64)->Result<View,String>{
  self.broker_month_source_identity()?;
  if id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit())||mapping.evidence.trim().is_empty()||mapping.evidence.len()>2048||mapping.coverage!="single_record"||!matches!(mapping.quantity_basis.as_str(),"settled"|"trade_date"){return Err("BROKER_POSITION_SCOPE_REQUIRED".into())}
  let input=hash(&serde_json::to_vec(&(raw_id,stable_id,&mapping)).map_err(err)?);
  let existing:Option<(String,String)>=self.vault.database().read(|cn|cn.query_row("SELECT raw_id,input_sha FROM broker_position_comparison WHERE owner=?1 AND id=?2",params![self.owner,id],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(err)?;
  if let Some((raw,prior))=existing{if raw!=raw_id||prior!=input{return Err("BROKER_POSITION_COMMAND_CONFLICT".into())}let r=self.position_comparison_load(Some(id),raw_id)?.ok_or("BROKER_POSITION_RECEIPT_MISSING")?;return self.position_comparison_view(r)}
  self.broker_economic_latest(raw_id)?;let parsed=self.broker_economic_current(raw_id)?;
  let record=parsed.source.positions.iter().find(|p|p.stable_id==stable_id).ok_or("BROKER_POSITION_SOURCE_MISSING")?.clone();
  let account=self.account(&mapping.account)?;
  if record.account!=parsed.source.account||mapping.conid!=record.conid||record.currency!=account.currency||record.currency!=mapping.security.currency||!self.securities()?.iter().any(|s|s==&mapping.security)||mapping.account_relation.as_ref().is_some_and(|v|v.broker_account!=record.account||v.ledger_account!=mapping.account){return Err("BROKER_POSITION_MAPPING_MISMATCH".into())}
  if mapping.cost_policy.as_deref().is_some_and(|v|v!="reported_amount_vs_original_book_cost")||mapping.cost_policy.is_some()!=mapping.account_relation.is_some(){return Err("BROKER_POSITION_SCOPE_REQUIRED".into())}
  let confirmed=self.activity_cash_mapping(&record.account,&record.currency)?;
  if confirmed.as_deref().is_some_and(|v|v!=mapping.account){return Err("BROKER_POSITION_CONFIRMED_ACCOUNT_MAPPING_MISMATCH".into())}
  let date=record.report_date.replace('-',"");let as_of=nanfeng_core::broker_cash_time::utc_ms(&format!("{date};{}",mapping.report_clock),mapping.offset_minutes)?;
  if as_of>now||as_of<=account.opening_ms||mapping.security.from_ms>as_of{return Err("BROKER_POSITION_TIME_MISMATCH".into())}
  let basis=self.basis(&mapping.account)?;
  let snapshot=self.read_at(&mapping.account,as_of,now)?;
  let local=snapshot.view.positions.into_iter().find(|p|p.catalog==mapping.security.catalog&&p.instrument==mapping.security.instrument&&p.currency==record.currency);
  let supported=supported(&record,mapping.security.kind,COMPARISON_POLICY_VERSION);
  let quantity=local.as_ref().map(|p|if mapping.quantity_basis=="settled"{Ok(p.settled_quantity)}else{nanfeng_core::decimal::DecimalValue::checked_sum_exact(&[p.settled_quantity,p.unsettled_quantity]).map_err(err)}).transpose()?;
  let (status,reason)=if !supported{("unknown","原资产、方向或乘数未由此单条股票对账合同覆盖")}else if quantity.is_none(){("unknown","本地持仓投影缺失，不当作零仓位")}else if quantity==Some(record.quantity){("matched","仅本人选定的一条来源数量与原本地投影一致，非完整账户覆盖")}else{("difference","原来源数量与本地投影不同；未校准任何仓位")};
  let mut proof=current_cost_proof(&record,&mapping,local.as_ref(),status,supported,confirmed.as_deref());
  proof.confirmation_prefix=Some(crate::financial_files::broker_confirmation_prefix(self.vault.database(),&self.owner)?);
  let general=overall(&proof);
  let receipt=Receipt{id:id.into(),owner:self.owner.clone(),raw_id:raw_id.into(),raw_sha256:parsed.raw_sha256,parser_version:parsed.parser_version,parsed_sha256:parsed.parsed_sha256,record,mapping,as_of_ms:as_of,known_ms:now,local,local_quantity:quantity,local_basis:basis,status:general.into(),reason:format!("{reason}；数量与成本分别核对，仅单条已确认范围"),cost_proof:Some(proof)};
  let json=serde_json::to_string(&receipt).map_err(err)?;let sha=hash(json.as_bytes());
  self.vault.database().write(|tx|{tx.execute("INSERT INTO broker_position_comparison VALUES(?1,?2,?3,?4,?5,?6)",params![self.owner,id,raw_id,input,json,sha])?;Ok(())}).map_err(err)?;
  self.position_comparison_view(receipt)
 }
}
