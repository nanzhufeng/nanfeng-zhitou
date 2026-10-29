//! Public adapter of the canonical review owner. No financial database or identity grant.
use crate::{ordinary_research::Store, research::decisions::Frozen as Decision};
use nanfeng_core::research::{meeting_calendar as calendar, reviews::Body, ResearchScope};
use serde::{Deserialize, Serialize};
use rusqlite::{params, TransactionBehavior};
use nanfeng_core::research::{bytes_hash, reviews::validate};
const MAX_TIME: i64 = nanfeng_core::trade_executions::MAX_TIME_MS;
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, String> { serde_json::to_vec(v).map_err(|_|"公共复盘回执无法编码".into()) }
fn id() -> Result<String,String> { crate::credentials::KeyId::generate().map(|v|v.to_string()).map_err(|_|"公共复盘标识无法生成".into()) }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meeting { pub calendar: calendar::Spec, pub index: u32 }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub parent: Option<String>, pub instrument: String, pub decision_ids: Vec<String>,
    pub body: Body, pub meeting: Option<Meeting>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sources {
    pub scope: ResearchScope, pub security: crate::ordinary_research::Security,
    pub known_ms: i64, pub decisions: Vec<Decision>, pub period: Option<calendar::Period>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview { pub token: String, pub owner: String, pub prepared_ms: i64, pub draft: Draft, pub sources: Sources }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frozen {
    pub id: String, pub owner: String, pub author: String, pub created_ms: i64,
    pub root: String, pub version: u32, pub preview_token: String, pub draft: Draft, pub sources: Sources,
}
impl Store {
    pub(crate) fn ordinary_review_schema(&mut self)->Result<(),String>{
        if self.readonly{return Err("只读普通资料不能初始化复盘结构".into());}
        let exists:bool=self.cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='investment_reviews')",[],|r|r.get(0)).map_err(|_|"公共复盘结构无法核对")?;
        if !exists{self.cn.execute_batch(super::SCHEMA).map_err(|_|"公共复盘结构无法创建")?;}
        Ok(())
    }
    fn review_sources(&mut self, d: &Draft, known: i64) -> Result<Sources,String> {
        if d.instrument!=self.scope.entity || !(1..=MAX_TIME).contains(&known) || d.decision_ids.is_empty() || d.decision_ids.len()>100 {
            return Err("公共复盘须引用当前证券的1至100个精确决定版本".into());
        }
        let history=self.ordinary_decision_history()?;let mut used=std::collections::BTreeSet::new();let mut decisions=vec![];
        for key in &d.decision_ids {
            if !used.insert(key) {return Err("公共复盘决定引用重复".into());}
            let f=history.iter().find(|f|&f.id==key&&f.created_ms<=known).ok_or("公共复盘原决定版本不可读，未读取私人资料")?;
            decisions.push(f.clone());
        }
        let period=match &d.meeting {Some(m)=>{let p=calendar::period(&m.calendar,m.index)?;if p.due_ms>known{return Err("会议期间尚未结束；不能提前归档为完整会议".into())}Some(p)},None=>None};
        Ok(Sources{scope:self.scope.clone(),security:self.security.clone(),known_ms:known,decisions,period})
    }
    pub fn ordinary_review_history(&mut self) -> Result<Vec<Frozen>, String> {
        let exists:bool=self.cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='investment_reviews')",[],|r|r.get(0)).map_err(|_|"公共复盘结构无法读取")?;
        if !exists{return Ok(vec![]);}
        let rows:Vec<(String,String,String,u32,Option<String>,Vec<u8>,String)>=self.cn.prepare("SELECT id,owner,root,version,parent,body,sha256 FROM investment_reviews ORDER BY rowid").map_err(|_|"公共复盘无法读取")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).map_err(|_|"公共复盘无法读取")?.collect::<Result<_,_>>().map_err(|_|"公共复盘无法读取")?;
        let mut history:Vec<Frozen>=vec![];let mut tokens=std::collections::BTreeSet::new();
        for (id,owner,root,version,parent,raw,hash) in rows {
            let f:Frozen=serde_json::from_slice(&raw).map_err(|_|"公共复盘原记录无法读取，原资料保留")?;
            let prior=review_parent(&f.draft,&history)?;
            validate(&f.draft.body,prior.map(|p|&p.draft.body))?;
            if f.id!=id||f.owner!=owner||owner!=self.scope.owner||f.root!=root||f.version!=version||f.draft.parent!=parent||f.author!="human"
                || !nanfeng_core::identity::valid_id(&f.id)||!nanfeng_core::identity::valid_id(&f.preview_token)||!tokens.insert(f.preview_token.clone())
                || f.created_ms<f.sources.known_ms||f.created_ms>MAX_TIME||bytes(&f)?!=raw||bytes_hash(&raw)!=hash
                || bytes(&self.review_sources(&f.draft,f.sources.known_ms)?)?!=bytes(&f.sources)?
                || prior.map_or(f.root!=f.id||f.version!=1,|p|f.root!=p.root||f.version!=p.version+1||f.created_ms<p.created_ms) {
                return Err("公共复盘版本、范围或冻结来源损坏，原资料保留".into());
            }
            history.push(f);
        }
        Ok(history)
    }
    pub fn ordinary_review_prepare(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        if self.readonly{return Err("只读普通资料不能创建复盘".into());}
        let history=self.ordinary_review_history()?;let prior=review_parent(&draft,&history)?;
        validate(&draft.body,prior.map(|p|&p.draft.body))?;
        if draft.body.actions.iter().any(|a|a.due_ms<=0){return Err("公共复盘行动须明确填写目标时点".into());}
        if prior.is_some_and(|p|p.created_ms>now){return Err("复盘修订时点早于原版".into());}
        let sources=self.review_sources(&draft,now)?;
        Ok(Preview{token:id()?,owner:self.scope.owner.clone(),prepared_ms:now,draft,sources})
    }
    pub fn ordinary_review_confirm(&mut self, p: &Preview, confirmed: bool, now: i64) -> Result<Frozen, String> {
        if self.readonly||!confirmed||p.owner!=self.scope.owner||now<p.prepared_ms||now>MAX_TIME||now-p.prepared_ms>300000||!nanfeng_core::identity::valid_id(&p.token) {
            return Err("公共复盘未确认、预览过期或范围变化".into());
        }
        let verified=self.ordinary_review_prepare(p.draft.clone(),p.prepared_ms)?;
        if bytes(&verified.sources)?!=bytes(&p.sources)?{return Err("公共复盘原来源已变化，请重新预览".into());}
        let history=self.ordinary_review_history()?;let prior=review_parent(&p.draft,&history)?;
        if history.iter().any(|f|f.preview_token==p.token){return Err("公共复盘已保存，请读取原回执而非再次提交".into());}
        let uid=id()?;let frozen=Frozen{id:uid.clone(),owner:self.scope.owner.clone(),author:"human".into(),created_ms:now,root:prior.map_or(uid,|p|p.root.clone()),version:prior.map_or(1,|p|p.version+1),preview_token:p.token.clone(),draft:p.draft.clone(),sources:p.sources.clone()};
        let raw=bytes(&frozen)?;let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_|"公共复盘无法开始保存")?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='investment_reviews')",[],|r|r.get(0)).map_err(|_|"公共复盘结构无法核对")?;
        if !exists{tx.execute_batch(super::SCHEMA).map_err(|_|"公共复盘结构无法创建")?;}
        if let Some(parent)=&frozen.draft.parent {
            let latest:String=tx.query_row("SELECT id FROM investment_reviews WHERE root=?1 ORDER BY version DESC LIMIT 1",[&frozen.root],|r|r.get(0)).map_err(|_|"公共复盘上版无法核对")?;
            if &latest!=parent{return Err("公共复盘已有新版本，请重新预览".into());}
        }
        let duplicate:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM investment_reviews WHERE json_extract(CAST(body AS TEXT),'$.preview_token')=?1)",[&p.token],|r|r.get(0)).map_err(|_|"公共复盘回执无法核对")?;
        if duplicate{return Err("公共复盘已保存，请读取原回执".into());}
        tx.execute("INSERT INTO investment_reviews VALUES(?1,?2,?3,?4,?5,?6,?7)",params![frozen.id,frozen.owner,frozen.root,frozen.version,frozen.draft.parent,raw,bytes_hash(&raw)]).map_err(|_|"公共复盘保存失败，须读取核对原回执")?;
        tx.commit().map_err(|_|"公共复盘保存状态未知，请读取核对")?;Ok(frozen)
    }
}
fn review_parent<'a>(d:&Draft,history:&'a [Frozen])->Result<Option<&'a Frozen>,String>{
    let Some(parent)=&d.parent else{return Ok(None)};
    let p=history.iter().find(|f|&f.id==parent).ok_or("公共复盘上版不存在")?;
    if history.iter().any(|f|f.root==p.root&&f.version>p.version)||p.draft.decision_ids.iter().any(|id|!d.decision_ids.contains(id))||bytes(&p.draft.meeting)?!=bytes(&d.meeting)? {
        return Err("仅可追加最新复盘版本，原决定引用与会议期间不得删除或替换".into());
    }
    Ok(Some(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn store(root: &std::path::Path, namespace: &str) -> Store {
        Store::open(root,namespace,&crate::ordinary_research::Security { id:"US:PUBLIC:USD:stock".into(),symbol:"PUBLIC".into(),name:"隔离公共研究".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into() }).unwrap()
    }
    fn decision(s: &mut Store) -> Decision {
        let draft=serde_json::from_value(json!({"snapshot_policy":{"market_offset":0,"market_max_age":86400000,"fx_max_age":86400000},"parent":null,"account":"","catalog":s.scope.catalog,"instrument":s.scope.entity,"decision_ms":null,"research_ids":[],"valuation_ids":[],"body":{"currency":"USD","listing":"","listing_revision":0,"title":"原观察判断","stage":"decision","action":"watch","planned_price":null,"planned_quantity":null,"planned_amount":null,"target_weight":null,"missing_values":"公共研究无私人量值","reason":"原判断","assumptions":"假设","risks":"反证","invalidation":"失效条件","alternatives":"继续观察","opportunity_cost":"等待资料","validation_ms":1900000000000i64,"validation_metric":"新资料","confidence":50,"revision_reason":"首次记录"}})).unwrap();
        let p=s.ordinary_decision_prepare(draft,1800000000000).unwrap();
        s.ordinary_decision_confirm(&p,true,1800000000001).unwrap()
    }
    fn draft(s: &Store, d: &Decision) -> Draft {
        Draft { parent:None,instrument:s.scope.entity.clone(),decision_ids:vec![d.id.clone()],meeting:Some(Meeting{calendar:calendar::Spec{frequency:calendar::Frequency::Monthly,start_month:"2027-01".into(),offset_minutes:480},index:0}),body:Body{title:"月度复盘".into(),original_judgment:"核对原观察判断".into(),observed_result:"暂无新证据，不看涨跌倒推".into(),discipline_and_risks:"保持观察".into(),alternative_explanation:"资料不足".into(),data_gaps:"无收益和私人仓位数据".into(),revision_reason:"首次会议记录".into(),actions:vec![nanfeng_core::research::reviews::Action{id:"1".repeat(32),text:"补充原文证据".into(),due_ms:1900000000000,state:nanfeng_core::research::reviews::State::Planned,outcome:String::new()}]} }
    }
    #[test]
    fn public_review_meeting_freezes_original_and_reopens_without_identity() {
        let dir=tempfile::tempdir().unwrap();let mut s=store(dir.path(),"guest");let d=decision(&mut s);
        let p=s.ordinary_review_prepare(draft(&s,&d),1810000000100).unwrap();
        assert_eq!(p.sources.period.as_ref().unwrap().label,"2027-01");
        assert_eq!(p.sources.decisions[0].id,d.id);
        assert!(s.ordinary_review_confirm(&p,false,1810000000101).is_err());
        let saved=s.ordinary_review_confirm(&p,true,1810000000101).unwrap();drop(s);
        let mut reopened=store(dir.path(),"guest");let history=reopened.ordinary_review_history().unwrap();
        assert_eq!(serde_json::to_value(&history[0]).unwrap(),serde_json::to_value(&saved).unwrap());
        assert_eq!(history[0].sources.decisions[0].draft.body.reason,"原判断");
        assert!(history[0].sources.decisions[0].sources.financial.is_none());
        assert!(s_foreign(dir.path(),&p).is_err());
        let mut next=saved.draft.clone();next.parent=Some(saved.id.clone());next.body.revision_reason="补充证据，不改原判断".into();
        let revision=reopened.ordinary_review_prepare(next,1810000000200).unwrap();
        assert!(reopened.ordinary_review_confirm(&p,true,1810000000201).is_err());
        let revised=reopened.ordinary_review_confirm(&revision,true,1810000000201).unwrap();assert_eq!(revised.version,2);
        assert_eq!(reopened.ordinary_review_history().unwrap().len(),2);
        let security=reopened.security.clone();drop(reopened);
        let path=dir.path().join(Store::file_name("guest",&security).unwrap());let before=std::fs::read(&path).unwrap();
        let packages=tempfile::tempdir().unwrap();
        let exported=crate::ordinary_backup::export(dir.path(),"guest",&crate::ordinary_backup::Watchlist{version:1,revision:0,entries:vec![]},packages.path(),&"7".repeat(32),1810000000300).unwrap();
        assert_eq!(exported.summary.table_rows.get("investment_reviews"),Some(&2));
        let raw=std::fs::read(&exported.package_path).unwrap();let restores=tempfile::tempdir().unwrap();
        let(pending,preview)=crate::ordinary_backup::prepare(restores.path(),"guest",&raw,1810000000301).unwrap();
        let workspace=pending.confirm(&preview.token,"guest").unwrap();
        let restored_root=restores.path().join(Store::owner_key("guest").unwrap()).join(workspace.id);
        let mut restored=Store::open_readonly(&restored_root,"guest",&security).unwrap();
        assert_eq!(restored.ordinary_review_history().unwrap().len(),2);
        assert_eq!(std::fs::read(path).unwrap(),before,"snapshot/restore does not mutate original records");
    }
    fn s_foreign(root: &std::path::Path, p: &Preview)->Result<Frozen,String>{store(root,"other-namespace").ordinary_review_confirm(p,true,1810000000101)}
    #[test]
    fn public_review_rejects_future_meetings_wrong_sources_and_preserves_readonly_archives(){
        let dir=tempfile::tempdir().unwrap();let mut s=store(dir.path(),"guest");let original=decision(&mut s);
        let mut d=draft(&s,&original);
        assert!(s.ordinary_review_prepare(d.clone(),1800000000100).is_err(),"open month cannot be archived as complete");
        d.meeting.as_mut().unwrap().calendar.frequency=calendar::Frequency::Quarterly;
        let p=s.ordinary_review_prepare(d.clone(),1810000000100).unwrap();
        assert_eq!(p.sources.period.as_ref().unwrap().label,"2027-Q1");
        let period=p.sources.period.as_ref().unwrap();assert_eq!(period.to_ms-period.from_ms,90*86400000);
        let mut wrong=d.clone();wrong.decision_ids=vec!["9".repeat(32)];assert!(s.ordinary_review_prepare(wrong,1810000000100).is_err());
        let mut wrong=d.clone();wrong.decision_ids.push(original.id.clone());assert!(s.ordinary_review_prepare(wrong,1810000000100).is_err());
        let mut wrong=d.clone();wrong.body.actions[0].due_ms=0;assert!(s.ordinary_review_prepare(wrong,1810000000100).is_err(),"missing date is not a 1970 target");
        let mut changed=p.clone();changed.sources.decisions[0].draft.body.reason="伪造原理由".into();assert!(s.ordinary_review_confirm(&changed,true,1810000000101).is_err());
        assert!(s.ordinary_review_confirm(&p,true,1810000300101).is_err(),"expired preview is not authorization");
        let saved=s.ordinary_review_confirm(&p,true,1810000000101).unwrap();
        assert!(s.cn.execute("UPDATE investment_reviews SET sha256='tampered'",[]).is_err(),"canonical archive stays immutable");
        assert_eq!(s.ordinary_decision_history().unwrap()[0].id,original.id);
        let security=s.security.clone();drop(s);
        let path=dir.path().join(Store::file_name("guest",&security).unwrap());let before=std::fs::read(&path).unwrap();
        let mut reader=Store::open_readonly(dir.path(),"guest",&security).unwrap();
        assert_eq!(reader.ordinary_review_history().unwrap()[0].id,saved.id);
        assert!(reader.ordinary_review_prepare(d,1810000000200).is_err());drop(reader);
        assert_eq!(std::fs::read(path).unwrap(),before);
    }
}
