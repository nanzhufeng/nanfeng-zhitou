//! Question editor recovery is separate from candidate drafts and never executes a command.
use super::*;
pub(super) const SCHEMA:&str="CREATE TABLE private_question_drafts(scope TEXT PRIMARY KEY,revision INTEGER NOT NULL CHECK(revision>0),snapshot TEXT);";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct QuestionScope{pub owner:String,pub catalog:String,pub entity:String,pub thesis_id:String,pub branch:String,pub question_id:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestionSnapshot{pub version:u32,pub input:QuestionInput,pub pending:Option<Value>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestionInput{pub body:String,pub source:String,pub answer:String,pub action:String,pub action_status:String,pub reason:String,pub base_id:String,pub original:Option<Value>}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestionReceipt{pub scope:QuestionScope,pub revision:u64,pub snapshot:Option<QuestionSnapshot>}
fn checked(scope:&QuestionScope,s:&QuestionSnapshot)->Result<String,String>{
 let invalid=||"PRIVATE_QUESTION_DRAFT_INVALID".to_string();let i=&s.input;
 if s.version!=1||[&i.body,&i.answer,&i.action,&i.reason].iter().any(|x|x.len()>16384||x.contains('\0'))||(!i.source.is_empty()&&!valid_id(&i.source))||!["none","planned","completed"].contains(&i.action_status.as_str()){return Err(invalid())}
 let base_scope=serde_json::json!({"owner":scope.owner,"catalog":scope.catalog,"entity":scope.entity});
 if let Some(qid)=&scope.question_id{
  let o=i.original.as_ref().ok_or_else(invalid)?;
  let typed:crate::research::questions::Draft=serde_json::from_value(o.clone()).map_err(|_|invalid())?;
  if serde_json::to_value(typed).map_err(|_|invalid())?!=*o||o["id"]!=*qid||o["scope"]!=base_scope||!valid_id(&i.base_id)||o["source_fact_id"]!=if i.source.is_empty(){Value::Null}else{Value::String(i.source.clone())}{return Err(invalid())}
 }else if i.original.is_some()||!i.base_id.is_empty()||!i.answer.is_empty()||!i.action.is_empty()||!i.reason.is_empty()||i.action_status!="none"{return Err(invalid())}
 if let Some(p)=&s.pending{
  if !p["id"].as_str().is_some_and(valid_id)||p["scope"]!=base_scope||p["body"]!=i.body.trim()||!p["created_ms"].as_i64().is_some_and(|n|(0..=253_402_300_799_999).contains(&n)){return Err(invalid())}
  if let Some(qid)=&scope.question_id{
   let typed:crate::research::questions::Revision=serde_json::from_value(p.clone()).map_err(|_|invalid())?;
   if serde_json::to_value(typed).map_err(|_|invalid())?!=*p||p["question_id"]!=*qid||p["previous_id"]!=i.base_id||p["answer"]!=i.answer.trim()||p["action"]!=i.action.trim()||p["action_status"]!=i.action_status||p["reason"]!=i.reason.trim(){return Err(invalid())}
  }else{
   let typed:crate::research::questions::Draft=serde_json::from_value(p.clone()).map_err(|_|invalid())?;
   if serde_json::to_value(typed).map_err(|_|invalid())?!=*p||p["source_fact_id"]!=if i.source.is_empty(){Value::Null}else{Value::String(i.source.clone())}{return Err(invalid())}
  }
 }
 let raw=serde_json::to_string(s).map_err(|_|invalid())?;if raw.len()>196608{return Err(invalid())}Ok(raw)
}
impl<K:KeyRepository> TaskDrafts<K>{
 pub fn request_question(&mut self,request:Request)->Result<QuestionReceipt,String>{
  let(scope,save)=match request{Request::ReadQuestion{scope}=>(scope,None),Request::SaveQuestion{scope,expected_revision,snapshot}=>(scope,Some((expected_revision,snapshot))),_=>return Err("PRIVATE_DRAFT_PURPOSE_MISMATCH".into())};
  checked_scope(&Scope{owner:scope.owner.clone(),catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:scope.thesis_id.clone(),branch:scope.branch.clone()},&self.owner)?;
  if scope.question_id.as_deref().is_some_and(|x|!valid_id(x)){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
  let key=serde_json::to_string(&scope).map_err(|_|"PRIVATE_DRAFT_INVALID")?;let db=self.vault.database();
  if let Some((expected,snapshot))=save{
   if expected>=9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}
   let raw=snapshot.as_ref().map(|s|checked(&scope,s)).transpose()?;
   let changed=db.write(|tx|{
    if raw.is_some(){let count:i64=tx.query_row("SELECT COUNT(*) FROM private_question_drafts WHERE snapshot IS NOT NULL AND scope<>?1",params![key],|r|r.get(0))?;if count>=64{return Ok(0)}}
    Ok(if expected==0{tx.execute("INSERT INTO private_question_drafts(scope,revision,snapshot) VALUES(?1,1,?2) ON CONFLICT(scope) DO NOTHING",params![key,raw])?}else{tx.execute("UPDATE private_question_drafts SET revision=revision+1,snapshot=?1 WHERE scope=?2 AND revision=?3",params![raw,key,expected as i64])?})
   }).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;if changed!=1{return Err("PRIVATE_DRAFT_CONFLICT_OR_LIMIT".into())}
  }
  let row:Option<(i64,Option<String>)>=db.read(|cn|cn.query_row("SELECT revision,snapshot FROM private_question_drafts WHERE scope=?1",params![key],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  let(revision,snapshot)=match row{None=>(0,None),Some((r,raw))=>{let revision=u64::try_from(r).map_err(|_|"PRIVATE_DRAFT_REVISION_INVALID")?;if revision==0||revision>9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}let snapshot:Option<QuestionSnapshot>=raw.map(|s|serde_json::from_str(&s)).transpose().map_err(|_|"PRIVATE_QUESTION_DRAFT_INVALID")?;if let Some(s)=&snapshot{checked(&scope,s)?;}(revision,snapshot)}};
  Ok(QuestionReceipt{scope,revision,snapshot})
 }
}
