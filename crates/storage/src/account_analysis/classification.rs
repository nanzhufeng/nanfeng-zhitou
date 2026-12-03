//! Exact account/asset classification, with immutable source and knowledge time.
use serde::{Serialize,Deserialize};use sha2::{Digest,Sha256};use rusqlite::{params,OptionalExtension};
pub use nanfeng_core::account_analysis::allocation::ClassificationSource as Observation;
pub const SCHEMA:&str="CREATE TABLE asset_classification_evidence(id TEXT PRIMARY KEY,owner TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);CREATE TRIGGER classification_no_update BEFORE UPDATE ON asset_classification_evidence BEGIN SELECT RAISE(ABORT,'immutable classification');END;CREATE TRIGGER classification_no_delete BEFORE DELETE ON asset_classification_evidence BEGIN SELECT RAISE(ABORT,'immutable classification');END;CREATE TRIGGER classification_no_replace BEFORE INSERT ON asset_classification_evidence WHEN EXISTS(SELECT 1 FROM asset_classification_evidence WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable classification');END;";
#[derive(Serialize,Deserialize)]pub struct Receipt{pub id:String,pub account:String,pub target:String,pub kind:String,pub observation:Option<Observation>}
#[derive(Serialize,Deserialize)]struct Record{owner:String,observation:Observation,recorded_ms:i64}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn text(v:&str,max:usize)->bool{!v.trim().is_empty()&&v.len()<=max&&!v.chars().any(char::is_control)}
fn valid(v:&Observation)->bool{nanfeng_core::identity::valid_id(&v.id)&&text(&v.account,128)&&text(&v.target,128)&&matches!(v.kind.as_str(),"fund"|"broker"|"security")&&v.effective_ms>=0&&v.effective_ms%86400000==0&&v.effective_ms<=v.published_ms&&v.published_ms<=v.collected_ms&&v.collected_ms<=253402300799999&&text(&v.market,100)&&text(&v.industry,100)&&text(&v.source,2000)&&v.evidence_fingerprint.len()==64&&v.evidence_fingerprint.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn decode(id:String,owner:String,body:Vec<u8>,digest:String)->Result<Record,rusqlite::Error>{let r:Record=serde_json::from_slice(&body).map_err(|_|rusqlite::Error::InvalidQuery)?;if hash(&body)!=digest||r.owner!=owner||r.observation.id!=id||!valid(&r.observation)||r.recorded_ms<r.observation.collected_ms||serde_json::to_vec(&r).ok().as_ref()!=Some(&body){return Err(rusqlite::Error::InvalidQuery)}Ok(r)}
fn records(cn:&rusqlite::Connection)->Result<Vec<Record>,rusqlite::Error>{records_at(cn,i64::MAX)}
fn records_at(cn:&rusqlite::Connection,prefix:i64)->Result<Vec<Record>,rusqlite::Error>{if prefix<0{return Err(rusqlite::Error::InvalidQuery)}let r=cn.prepare("SELECT id,owner,body,sha256 FROM asset_classification_evidence WHERE rowid<=?1 ORDER BY id LIMIT 10001")?.query_map([prefix],|r|decode(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))?.collect::<Result<Vec<_>,_>>()?;if r.len()>10000{return Err(rusqlite::Error::InvalidQuery)}Ok(r)}
pub(crate) fn audit_facts(cn:&rusqlite::Connection)->Result<(u64,Vec<u8>),rusqlite::Error>{let r=records(cn)?;Ok((r.len() as u64,serde_json::to_vec(&r).map_err(|_|rusqlite::Error::InvalidQuery)?))}
pub(super) fn apply(db:&crate::vault::EncryptedDatabase,owner:&str,entries:&mut [nanfeng_core::account_analysis::allocation::Entry],accounts:&std::collections::BTreeMap<String,String>,kind:&str,at:i64,known:i64)->Result<(Vec<Observation>,Vec<String>),String>{
 apply_at_prefix(db,owner,entries,accounts,kind,at,known,i64::MAX)
}
pub(super) fn apply_at_prefix(db:&crate::vault::EncryptedDatabase,owner:&str,entries:&mut [nanfeng_core::account_analysis::allocation::Entry],accounts:&std::collections::BTreeMap<String,String>,kind:&str,at:i64,known:i64,prefix:i64)->Result<(Vec<Observation>,Vec<String>),String>{
 let rows=db.read(|cn|records_at(cn,prefix)).map_err(|_|"分类来源完整性校验失败")?;let mut sources=vec![];let mut issues=vec![];
 for entry in entries.iter_mut().filter(|e|e.kind!="cash"){let Some(account)=accounts.get(&entry.id)else{continue};let eligible=rows.iter().filter(|r|r.owner==owner&&r.observation.account==*account&&r.observation.target==entry.id&&r.observation.kind==kind&&r.observation.effective_ms<=at&&r.recorded_ms<=known).map(|r|&r.observation).collect::<Vec<_>>();let Some(latest)=eligible.iter().map(|r|r.effective_ms).max()else{continue};let chosen=eligible.into_iter().filter(|r|r.effective_ms==latest).collect::<Vec<_>>();let first=chosen[0];
  sources.extend(chosen.iter().map(|r|(*r).clone()));
  if chosen.iter().any(|r|r.market!=first.market||r.industry!=first.industry){issues.push(format!("{}分类来源冲突，市场及行业暂不合并",entry.name));continue}
  entry.market=Some(first.market.clone());entry.industry=Some(first.industry.clone());
 }Ok((sources,issues))
}
impl<K:crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K>{
 pub fn asset_classification_receipt(&mut self,id:&str,account:&str,target:&str,kind:&str)->Result<Receipt,String>{
  self.broker_month_read_identity()?;
  if !nanfeng_core::identity::valid_id(id)||!text(account,128)||!text(target,128)||!matches!(kind,"fund"|"broker"|"security"){return Err("分类编号或账户资产范围无效".into())}
  if !self.classification_target_bound(account,target,kind)?{return Err("分类来源与账户资产身份不一致".into())}
  let old=self.vault.database().read(|cn|cn.query_row("SELECT id,owner,body,sha256 FROM asset_classification_evidence WHERE id=?1",[id],|r|decode(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)).optional()).map_err(|_|"分类回执损坏")?;
  if old.as_ref().is_some_and(|r|r.owner!=self.owner||r.observation.account!=account||r.observation.target!=target||r.observation.kind!=kind){return Err("分类回执范围不一致".into())}
  Ok(Receipt{id:id.into(),account:account.into(),target:target.into(),kind:kind.into(),observation:old.map(|r|r.observation)})
 }
 fn classification_target_bound(&mut self,account:&str,target:&str,kind:&str)->Result<bool,String>{
  Ok(if kind=="fund"{self.fund_portfolio_inventory()?.groups.iter().any(|g|g.group.id==target&&g.group.account==account)}else if kind=="security"{let _account=self.account(account)?;crate::trade_executions::list(self.vault.database(),&self.owner,account).map_err(|_|"证券分类交易身份读取失败")?.iter().any(|t|format!("{}:{}:{}",t.account,t.catalog,t.instrument)==target)}else if kind=="broker"{self.ibkr_screenshot_read(account)?.is_some_and(|r|r.snapshot.positions.iter().any(|p|p.symbol==target))}else{false})
 }
 pub fn record_asset_classification(&mut self,value:Observation,confirmed:bool,now:i64)->Result<(),String>{
 self.financial_writable()?;self.broker_month_read_identity()?;
 if !confirmed||!valid(&value)||now<value.collected_ms{return Err("请核对资产、分类日期与原始资料后确认".into())}
 if !self.classification_target_bound(&value.account,&value.target,&value.kind)?{return Err("分类来源与账户资产身份不一致".into())}
 let old=self.vault.database().read(|cn|cn.query_row("SELECT id,owner,body,sha256 FROM asset_classification_evidence WHERE id=?1",[&value.id],|r|decode(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)).optional()).map_err(|_|"分类回执损坏")?;
 if let Some(old)=old{return if old.owner==self.owner&&old.observation==value{Ok(())}else{Err("分类确认编号已有不同来源".into())}}
 let r=Record{owner:self.owner.clone(),observation:value,recorded_ms:now};let body=serde_json::to_vec(&r).map_err(|e|e.to_string())?;
 self.vault.database().write_domain(|tx|->Result<(),crate::fund_nav::StoreError>{tx.execute("INSERT INTO asset_classification_evidence VALUES(?1,?2,?3,?4)",params![r.observation.id,r.owner,body,hash(&body)])?;Ok(())}).map_err(|_|"分类来源保存失败，请保留原编号核对".to_string())
 }
}
