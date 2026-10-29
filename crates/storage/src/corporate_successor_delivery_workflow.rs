//! Human-confirmed observed delivery, delegated to the original domain record.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger,action_application::{self,FinancialPrefix}};
use nanfeng_core::{action_application::{DeliverSuccessorPosition,ActionRecord,ActionRecordBody},decimal::DecimalValue,research::fingerprint,portfolio_projection::ProjectionActor};
use serde::{Deserialize,Serialize};
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Draft{pub application_token:String,pub source_id:String,pub observed_quantity:DecimalValue,pub observed_ms:i64,pub evidence:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Preview{pub token:String,pub draft:Draft,pub command:DeliverSuccessorPosition,pub prefix:FinancialPrefix}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Saved{pub token:String,pub record:ActionRecord}
impl<K:KeyRepository> Ledger<K>{
 fn successor_source(&mut self,draft:&Draft,now:i64)->Result<(),String>{
  let saved=self.read_corporate_application(&draft.application_token)?.ok_or("原公司行为应用不存在")?;
  let ActionRecordBody::Apply{candidate,..}=&saved.record.body else{return Err("原应用类型无效".into())};
  let archive=self.corporate_source_read(&draft.source_id)?;self.broker_corporate_validate(&archive.body,None,now)?;
  if archive.body.context.owner!=self.owner||!archive.body.events.iter().any(|e|e.observation.as_ref().is_some_and(|o|candidate.observations.iter().any(|c|c==o))){return Err("后继交付来源不属于原应用".into())}Ok(())
 }
 pub fn prepare_corporate_successor(&mut self,draft:Draft,now:i64)->Result<Preview,String>{
  self.financial_writable()?;self.pending_corporate_successor=None;
  if draft.evidence.trim().is_empty()||draft.evidence.len()>2048||draft.observed_ms<0||draft.observed_ms>now||!draft.observed_quantity.is_positive(){return Err("本人实际交付数量、日期与独立证据无效".into())}
  self.successor_source(&draft,now)?;
  let saved=self.read_corporate_application(&draft.application_token)?.ok_or("原应用不存在")?;
  let ActionRecordBody::Apply{candidate,..}=&saved.record.body else{return Err("原应用类型无效".into())};
  let mut request=candidate.request.clone();request.business_ms=draft.observed_ms;request.known_ms=now;
  let report=action_application::inspect(self.vault.database(),&request).map_err(|e|e.to_string())?;
  if report.successor_positions.len()!=1{return Err("当前交付入口要求明确唯一后继权益".into())}
  let entitlement=&report.successor_positions[0];
  if entitlement.application_id!=saved.record.id||entitlement.position_booked||entitlement.quantity!=draft.observed_quantity{return Err("实际数量与原未交付权益不一致，或已经交付".into())}
  let token=fingerprint(&("human-so-delivery-v1",&draft,&request,entitlement));
  let command=DeliverSuccessorPosition{id:token[..32].into(),request,application_id:saved.record.id,expected_entitlement_fingerprint:fingerprint(entitlement),recorded_ms:now,evidence:draft.evidence.clone()};
  let prefix=self.vault.database().read(FinancialPrefix::capture).map_err(|e|e.to_string())?;
  let preview=Preview{token,draft,command,prefix};self.pending_corporate_successor=Some(Box::new(preview.clone()));Ok(preview)
 }
 pub fn read_corporate_successor(&mut self,token:&str)->Result<Option<Saved>,String>{
  if token.len()!=64||!token.bytes().all(|b|b.is_ascii_hexdigit()){return Err("后继交付标识无效".into())}
  let Some(record)=action_application::read_applied_record(self.vault.database(),&self.owner,&token[..32]).map_err(|e|e.to_string())? else{return Ok(None)};
  if !matches!(record.body,ActionRecordBody::DeliverSuccessorPosition{..}){return Err("回执不是后继交付记录".into())}Ok(Some(Saved{token:token.into(),record}))
 }
 pub fn finish_corporate_successor(&mut self,token:&str,confirmed:bool,now:i64)->Result<Option<Saved>,String>{
  self.financial_writable()?;if !confirmed{return Ok(None)}
  if let Some(saved)=self.read_corporate_successor(token)?{return Ok(Some(saved))}
  let preview=self.pending_corporate_successor.as_ref().ok_or("后继交付预览已失效")?.as_ref().clone();
  if preview.token!=token||now<preview.command.recorded_ms{return Err("后继交付预览标识不一致".into())}
  self.successor_source(&preview.draft,now)?;
  if self.vault.database().read(FinancialPrefix::capture).map_err(|e|e.to_string())?!=preview.prefix{return Err("后继交付依据已变化，请重新审阅".into())}
  let record=action_application::deliver_successor_position(self.vault.database(),&preview.command,&ProjectionActor::Human{user_id:self.owner.clone()}).map_err(|e|e.to_string())?;
  self.pending_corporate_successor=None;Ok(Some(Saved{token:token.into(),record}))
 }
}
