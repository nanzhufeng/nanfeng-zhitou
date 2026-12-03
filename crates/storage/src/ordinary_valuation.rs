//! Ordinary research valuation adapter. It owns no financial sources or valuation algorithm.
use crate::{ordinary_research::Store,identity_valuation::{Selection,View,Preview},valuation as facts};
use nanfeng_core::{research::{ResearchActor,ResearchFact,fingerprint,require_human},valuation::*};
use rusqlite::{TransactionBehavior,OptionalExtension};
fn err(e:impl std::fmt::Display)->String {e.to_string()}
fn id()->Result<String,String>{crate::credentials::KeyId::generate().map(|x|x.to_string()).map_err(err)}
// An untouched ordinary workspace has no valuation table yet. Reads and decision
// previews share this check without creating schema or treating corruption as empty.
pub(crate) fn read_validated_facts(cn:&rusqlite::Connection,scope:&nanfeng_core::research::ResearchScope,book:&nanfeng_core::securities::IdentitySnapshot)->Result<Vec<ValuationFact>,String>{
    let kind:Option<String>=cn.query_row("SELECT type FROM sqlite_schema WHERE name='valuation_facts'",[],|r|r.get(0)).optional().map_err(err)?;
    match kind.as_deref(){
        None=>Ok(Vec::new()),
        Some("table")=>{
            let foreign:i64=cn.query_row("SELECT count(*) FROM valuation_facts WHERE owner!=?1 OR catalog!=?2 OR entity!=?3",rusqlite::params![scope.owner,scope.catalog,scope.entity],|r|r.get(0)).map_err(err)?;
            if foreign!=0{return Err("普通估值包含异范围事实，原资料保留".into())}
            facts::validated_facts_with_book(cn,scope,book).map_err(err)
        },
        _=>Err("普通估值资料结构不匹配，原文件保留".into()),
    }
}
impl Store {
    pub(crate) fn ordinary_observation_scope(&self,o:&OpportunityObservation,now:i64)->Result<(),String>{
        if o.scope!=self.scope||o.recorded_by!=self.scope.owner||o.recorded_ms>now {
            return Err("普通观察范围或时间变化".into())
        }
        if o.portfolio_source.is_some()||o.investable_cash.is_some()||o.portfolio_value.is_some()||o.position_value.is_some()||o.concentration_value.is_some()||o.order_budget.is_some()||o.minimum_cash_reserve.is_some()||o.liquidity_capacity.is_some()||o.position_limit.is_some()||o.concentration_limit.is_some(){
            return Err("普通观察没有已授权私人组合来源；资金、流动性和仓位条件须保持未知".into())
        }
        Ok(())
    }
    pub fn valuation_observation_prepare(&mut self,o:&OpportunityObservation,now:i64)->Result<crate::identity_valuation::ObservationPreview,String>{
        self.ordinary_observation_scope(o,now)?;
        self.valuation_schema()?;
        let tx=self.cn.unchecked_transaction().map_err(err)?;
        let mut values=facts::validated_facts_with_book(&tx,&self.scope,&self.book).map_err(err)?;
        let research:Vec<ResearchFact>=crate::research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect();
        let expected=review_fingerprint(&values,&research,&o.id);
        let fact=ValuationFact::Observation(o.clone());
        validate_append(&values,&fact,&research,&self.book).map_err(err)?;
        values.push(fact);
        let report=report(&values,&research,&self.book,&OpportunityRequest{scope:self.scope.clone(),observation_id:o.id.clone(),as_of_ms:now}).map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(crate::identity_valuation::ObservationPreview{token:id()?,owner:self.scope.owner.clone(),prepared_ms:now,observation:o.clone(),review_fingerprint:expected,report})
    }
    pub fn valuation_observation_confirm(&mut self,p:&crate::identity_valuation::ObservationPreview,confirmed:bool,now:i64)->Result<(),String>{
        self.ordinary_observation_scope(&p.observation,now)?;
        if !confirmed||p.owner!=self.scope.owner||now<p.prepared_ms||now-p.prepared_ms>300000||now>p.observation.valid_until_ms||p.observation!=p.report.observation||p.report.request.scope!=self.scope||p.report.request.observation_id!=p.observation.id||p.report.request.as_of_ms!=p.prepared_ms {
            return Err("普通观察预览未确认、过期或范围变化".into())
        }
        self.valuation_schema()?;
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let values=facts::validated_facts_with_book(&tx,&self.scope,&self.book).map_err(err)?;
        let research:Vec<ResearchFact>=crate::research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect();
        let fact=ValuationFact::Observation(p.observation.clone());
        if let Some(old)=values.iter().find(|f|f.id()==p.observation.id){if old!=&fact{return Err("普通观察标识冲突，原资料保留".into())}}
        else {
            if review_fingerprint(&values,&research,&p.observation.id)!=p.review_fingerprint{return Err("普通观察来源已变化，请重新预览".into())}
            validate_append(&values,&fact,&research,&self.book).map_err(err)?;
            facts::insert(&tx,&fact).map_err(err)?;
        }
        tx.commit().map_err(err)
    }
    pub(crate) fn valuation_schema(&mut self)->Result<(),String>{
        if self.readonly{
            let foreign:i64=self.cn.query_row("SELECT count(*) FROM valuation_facts WHERE owner!=?1 OR catalog!=?2 OR entity!=?3",rusqlite::params![self.scope.owner,self.scope.catalog,self.scope.entity],|r|r.get(0)).map_err(err)?;
            return if foreign==0{Ok(())}else{Err("普通估值包含异范围事实，原资料保留".into())};
        }
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='valuation_facts' AND type='table')",[],|r|r.get(0)).map_err(err)?;
        if !exists {tx.execute_batch(facts::FACT_SCHEMA).map_err(err)?;}
        let foreign:i64=tx.query_row("SELECT count(*) FROM valuation_facts WHERE owner!=?1 OR catalog!=?2 OR entity!=?3",rusqlite::params![self.scope.owner,self.scope.catalog,self.scope.entity],|r|r.get(0)).map_err(err)?;
        if foreign!=0{return Err("普通估值包含异范围事实，原资料保留".into())}
        let version:i64=tx.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
        if version<2{tx.pragma_update(None,"user_version",2).map_err(err)?;}
        tx.commit().map_err(err)
    }
    pub fn valuation_view(&mut self,selection:&Selection,now:i64)->Result<View,String>{
        if selection.catalog!=self.scope.catalog||selection.entity!=self.scope.entity{return Err("普通估值读取范围变化".into())}
        let tx=self.cn.unchecked_transaction().map_err(err)?;
        let view=self.valuation_view_with_facts(selection,now,None)?;
        tx.commit().map_err(err)?;Ok(view)
    }
    pub(crate) fn valuation_view_with_facts(&self,selection:&Selection,now:i64,snapshot:Option<&Result<Vec<ResearchFact>,String>>)->Result<View,String>{
        if selection.catalog!=self.scope.catalog||selection.entity!=self.scope.entity{return Err("普通估值读取范围变化".into())}
        let values=read_validated_facts(&self.cn,&self.scope,&self.book)?;
        let research=self.read_facts(snapshot)?.into_owned();
        let view=crate::identity_valuation::build_view(&self.scope,values,research,&self.book,now)?;
        Ok(view)
    }
    pub fn valuation_candidate(&mut self,c:&ValuationCandidate,confirmed:bool,now:i64)->Result<ValuationCalculation,String>{
        if !confirmed||c.scope!=self.scope||c.created_ms>now{return Err("需要明确确认普通估值输入与范围".into())}
        require_human(&c.author,&self.scope).map_err(err)?;
        self.valuation_schema()?;
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let prior=facts::validated_facts_with_book(&tx,&self.scope,&self.book).map_err(err)?;
        let research:Vec<_>=crate::research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect();
        let fact=ValuationFact::Candidate(c.clone());
        if let Some(old)=prior.iter().find(|f|f.id()==c.id){if old!=&fact{return Err("估值候选标识冲突，原内容保留".into())}}
        else {validate_append(&prior,&fact,&research,&self.book).map_err(err)?;facts::insert(&tx,&fact).map_err(err)?;}
        let calculation=calculate(c,&research,&self.book).map_err(err)?;
        tx.commit().map_err(err)?;Ok(calculation)
    }
    pub fn valuation_prepare(&mut self,candidate_id:&str,reason:&str,now:i64)->Result<Preview,String>{
        let view=self.valuation_view(&Selection{catalog:self.scope.catalog.clone(),entity:self.scope.entity.clone()},now)?;
        let candidate=view.facts.iter().find_map(|f|match f{ValuationFact::Candidate(c) if c.id==candidate_id=>Some(c),_=>None}).ok_or("普通估值候选不存在")?;
        let calculation=calculate(candidate,&view.research,&self.book).map_err(err)?;
        let command=PublishValuation{id:id()?,candidate_id:candidate.id.clone(),expected_calculation_fingerprint:fingerprint(&calculation),expected_review_fingerprint:review_fingerprint(&view.facts,&view.research,candidate_id),confirmed_ms:now,reason:reason.into()};
        let publication=prepare_publication(&view.facts,&view.research,&self.book,&command,&ResearchActor::Human{user_id:self.scope.owner.clone()}).map_err(err)?;
        Ok(Preview{token:id()?,owner:self.scope.owner.clone(),prepared_ms:now,command,publication})
    }
    pub fn valuation_publish(&mut self,preview:&Preview,confirmed:bool,now:i64)->Result<ValuationPublication,String>{
        if !confirmed||preview.owner!=self.scope.owner||preview.publication.frozen_candidate.scope!=self.scope||now<preview.prepared_ms||now-preview.prepared_ms>300000||now>preview.publication.frozen_candidate.valid_until_ms{return Err("普通估值预览未确认、过期或范围变化".into())}
        self.valuation_schema()?;
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let prior=facts::validated_facts_with_book(&tx,&self.scope,&self.book).map_err(err)?;
        let research:Vec<_>=crate::research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect();
        let publication=prepare_publication(&prior,&research,&self.book,&preview.command,&ResearchActor::Human{user_id:self.scope.owner.clone()}).map_err(err)?;
        if publication!=preview.publication{return Err("普通估值预览已变化，请重新核对".into())}
        facts::insert(&tx,&ValuationFact::Publication(publication.clone())).map_err(err)?;
        tx.commit().map_err(err)?;Ok(publication)
    }
}
