//! Typed UI recovery only; no valuation publication or authorization is restored.
use super::*;
pub(super) const SCHEMA:&str="CREATE TABLE private_valuation_drafts(scope TEXT PRIMARY KEY,revision INTEGER NOT NULL CHECK(revision>0),snapshot TEXT);";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct ValuationScope{pub owner:String,pub catalog:String,pub entity:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ValuationSnapshot{pub input:Value,pub candidate:Value}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValuationReceipt{pub scope:ValuationScope,pub revision:u64,pub snapshot:Option<ValuationSnapshot>}
fn checked(scope:&ValuationScope,s:&ValuationSnapshot)->Result<String,String>{
 let invalid=||"PRIVATE_VALUATION_DRAFT_INVALID".to_string();
 let input=s.input.as_object().ok_or_else(invalid)?;
 let strings=["basePublication","thesisId","model","applicability","applicabilityReason","currency","asOf","validUntil","discountRate","monetaryUnit","shareUnit","cash","debt","shares","dilution","idealMargin","attractiveMargin","assumptions","risks","reason"];
 let arrays=["financialEvidenceIds","values","multiples","annualFcff","terminalGrowth"];
 if input.len()!=strings.len()+arrays.len()||strings.iter().any(|k|!input.get(*k).is_some_and(|v|v.as_str().is_some_and(|s|s.len()<=32768&&!s.contains('\0')))){return Err(invalid())}
 for key in arrays{let values=input.get(key).and_then(Value::as_array).ok_or_else(invalid)?;
  if (if key=="financialEvidenceIds"{values.len()>128}else{values.len()!=3})||values.iter().any(|v|!v.as_str().is_some_and(|s|s.len()<=32768&&!s.contains('\0'))){return Err(invalid())}
 }
 let typed:nanfeng_core::valuation::ValuationCandidate=serde_json::from_value(s.candidate.clone()).map_err(|_|invalid())?;
 if serde_json::to_value(typed).map_err(|_|invalid())?!=s.candidate{return Err(invalid())}
 let c=&s.candidate;
 if c["scope"]!=serde_json::to_value(scope).map_err(|_|invalid())?||c["author"]!=serde_json::json!({"kind":"human","user_id":scope.owner})||!c["id"].as_str().is_some_and(valid_id)||!c["valuation_id"].as_str().is_some_and(valid_id)||c["model"]!=input["model"]||c["thesis"]["id"]!=input["thesisId"]||c["reason"].as_str()!=input["reason"].as_str().map(str::trim){return Err(invalid())}
 let base=input["basePublication"].as_str().ok_or_else(invalid)?;
 if c["base_publication"]!=if base.is_empty(){Value::Null}else{Value::String(base.into())}{return Err(invalid())}
 let raw=serde_json::to_string(s).map_err(|_|invalid())?;
 if raw.len()>196608{return Err("PRIVATE_DRAFT_TOO_LARGE".into())}Ok(raw)
}
impl<K:KeyRepository> TaskDrafts<K>{
 pub fn request_valuation(&mut self,request:Request)->Result<ValuationReceipt,String>{
  let(scope,save)=match request{Request::ReadValuation{scope}=>(scope,None),Request::SaveValuation{scope,expected_revision,snapshot}=>(scope,Some((expected_revision,snapshot))),_=>return Err("PRIVATE_DRAFT_PURPOSE_MISMATCH".into())};
  if scope.owner!=self.owner||![&scope.owner,&scope.catalog,&scope.entity].into_iter().all(|x|valid_id(x)){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
  let key=serde_json::to_string(&scope).map_err(|_|"PRIVATE_DRAFT_INVALID")?;
  let db=self.vault.database();
  if let Some((expected,snapshot))=save{
   if expected>=9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}
   let raw=snapshot.as_ref().map(|s|checked(&scope,s)).transpose()?;
   let changed=db.write(|tx|{
    // Count live records, not cleared tombstones; compare-and-swap remains atomic.
    if raw.is_some(){let live:i64=tx.query_row("SELECT COUNT(*) FROM private_valuation_drafts WHERE snapshot IS NOT NULL AND scope<>?1",params![key],|r|r.get(0))?;if live>=32{return Ok(0)}}
    Ok(if expected==0{tx.execute("INSERT INTO private_valuation_drafts(scope,revision,snapshot) VALUES(?1,1,?2) ON CONFLICT(scope) DO NOTHING",params![key,raw])?}else{tx.execute("UPDATE private_valuation_drafts SET revision=revision+1,snapshot=?1 WHERE scope=?2 AND revision=?3",params![raw,key,expected as i64])?})
   }).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
   if changed!=1{return Err("PRIVATE_DRAFT_CONFLICT_OR_LIMIT".into())}
  }
  let row:Option<(i64,Option<String>)>=db.read(|cn|cn.query_row("SELECT revision,snapshot FROM private_valuation_drafts WHERE scope=?1",params![key],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  let(revision,snapshot)=match row{None=>(0,None),Some((revision,raw))=>{
   let revision=u64::try_from(revision).map_err(|_|"PRIVATE_DRAFT_REVISION_INVALID")?;
   if revision==0||revision>9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}
   let snapshot:Option<ValuationSnapshot>=raw.map(|s|serde_json::from_str(&s)).transpose().map_err(|_|"PRIVATE_VALUATION_DRAFT_INVALID")?;
   if let Some(s)=&snapshot{checked(&scope,s)?;}(revision,snapshot)
  }};
  Ok(ValuationReceipt{scope,revision,snapshot})
 }
}
