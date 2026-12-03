//! Public local research command. It cannot open an identity ledger or financial database.
use nanfeng_storage::{ordinary_research::{Store,Security},identity_research::Preview};
use serde::Deserialize;
use serde_json::{Value,json};
use std::{path::Path,sync::Mutex};
use tauri::Manager;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request { namespace:String, security:Option<Security>, operation:crate::ledger::Request }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EstimateCaptureRequest {namespace:String,security:Security,draft:nanfeng_storage::ordinary_estimates::CaptureDraft,confirmed:bool}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CashCaptureRequest {namespace:String,security:Security,draft:nanfeng_storage::ordinary_cash_quality::CaptureDraft,confirmed:bool}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FinancialCaptureRequest {namespace:String,security:Security,draft:nanfeng_core::company_financials::FinancialSupplementDraft,confirmed:bool}
fn same_security(a:&Security,b:&Security)->bool {a.id==b.id&&a.symbol==b.symbol&&a.name==b.name&&a.venue==b.venue&&a.currency==b.currency&&a.kind==b.kind}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OverviewRequest {
    namespace:String,
    security:Security,
    #[serde(default)]
    estimate_query:Option<nanfeng_core::earnings_revisions::RevisionQuery>,
    #[serde(default)]
    cash_query:Option<nanfeng_core::cash_quality::CashQuery>,
    #[serde(default)]
    financial_query:Option<nanfeng_core::company_financials::FinancialQuery>,
}
#[derive(Default)]
pub(crate) struct Runtime { backup:crate::ordinary_backup::Controller, review_pending:Option<Box<nanfeng_storage::research::reviews::ordinary::Preview>>, watch_pending:Option<Box<nanfeng_storage::identity_watch::Preview>>, decision_pending:Option<Box<nanfeng_storage::research::decisions::Preview>>, pending:Option<(nanfeng_core::research::ResearchScope,Preview)>, valuation_pending:Option<Box<nanfeng_storage::identity_valuation::Preview>>, valuation_cancelled:Option<(std::path::PathBuf,String,nanfeng_core::research::ResearchScope,String)>, observation_pending:Option<Box<nanfeng_storage::identity_valuation::ObservationPreview>> }
#[derive(Default)]
pub(crate) struct State(pub(crate) Mutex<Runtime>);
impl Runtime {
    pub(crate) fn capture_financial(&self,root:&Path,request:FinancialCaptureRequest,now:i64)->Result<Value,String>{
        if !request.confirmed{return Err("请先明确确认同原件补充财报".into())}
        let(root,readonly)=self.backup.source(root,&request.namespace,false)?;
        if readonly{return Err("恢复资料只读，不能保存补充财报".into())}
        let check=Store::open_readonly(&root,&request.namespace,&request.security)?;
        if !same_security(&request.security,&check.security){return Err("补充财报证券完整声明不一致".into())}
        check.check_financial_supplement(&request.draft,now)?;drop(check);
        let mut store=Store::open(&root,&request.namespace,&request.security)?;
        if !same_security(&request.security,&store.security){return Err("补充财报证券完整声明不一致".into())}
        Ok(json!({"financial_capture":store.capture_financial_supplement(&request.draft,true,now)?}))
    }
    pub(crate) fn capture_cash(&self,root:&Path,request:CashCaptureRequest,now:i64)->Result<Value,String>{
        if !request.confirmed{return Err("请先明确确认财报快照".into())}
        let (root,readonly)=self.backup.source(root,&request.namespace,false)?;
        if readonly{return Err("恢复资料只读，不能保存财报快照".into())}
        let check=Store::open_readonly(&root,&request.namespace,&request.security)?;
        if !same_security(&request.security,&check.security){return Err("财报快照证券完整声明不一致".into())}
        check.check_cash_capture(&request.draft,now)?;drop(check);
        let mut store=Store::open(&root,&request.namespace,&request.security)?;
        if !same_security(&request.security,&store.security){return Err("财报快照证券完整声明不一致".into())}
        Ok(json!({"cash_capture":store.capture_cash(&request.draft,true,now)?}))
    }
    pub(crate) fn capture_estimate(&self,root:&Path,request:EstimateCaptureRequest,now:i64)->Result<Value,String>{
        if !request.confirmed{return Err("请先明确确认预期快照".into())}
        if request.draft.id!=nanfeng_storage::ordinary_estimates::capture_draft_id(&request.draft)?{return Err("预期快照标识与已确认内容不一致".into())}
        let (root,readonly)=self.backup.source(root,&request.namespace,false)?;
        if readonly{return Err("恢复资料只读，不能保存预期快照".into())}
        let check=Store::open_readonly(&root,&request.namespace,&request.security)?;
        if !same_security(&request.security,&check.security){return Err("预期快照证券完整声明不一致".into())}
        check.check_estimate_capture(&request.draft,now)?;
        drop(check);
        let mut store=Store::open(&root,&request.namespace,&request.security)?;
        if !same_security(&request.security,&store.security){return Err("预期快照证券完整声明不一致".into())}
        let receipt=store.capture_estimate(&request.draft,true,now)?;
        Ok(json!({"estimate_capture":receipt}))
    }
    pub(crate) fn monitoring(&self,parent:&Path,request:crate::monitoring_rules::Request,now:i64)->Result<Value,String>{
        let (root,readonly,included)=self.backup.monitoring_source(parent,&request.namespace)?;
        crate::monitoring_rules::dispatch(&root,request,readonly,included,now)
    }

    pub(crate) fn market(&self,parent:&Path,request:crate::ordinary_market::Request,now:i64)->Result<Value,String>{
        let(market,research)=self.backup.market_source(parent,request.namespace(),request.is_read())?;
        crate::ordinary_market::dispatch(&market,&research,request,now)
    }
    // This path cannot replace the active backup or any pending publication slot.
    fn overview_with_initialization(&self,root:&Path,request:OverviewRequest,now:i64,initialize_missing:bool)->Result<Value,String>{
        if initialize_missing{
            let (source,readonly)=self.backup.source(root,&request.namespace,true)?;
            if !readonly{Store::initialize_missing(&source,&request.namespace,&request.security)?;}
        }
        self.overview(root,request,now)
    }
    pub(crate) fn overview(&self,root:&Path,request:OverviewRequest,now:i64)->Result<Value,String>{
        let (root,readonly)=self.backup.source(root,&request.namespace,true)?;
        let store=Store::open_readonly(&root,&request.namespace,&request.security)?;
        let given=&request.security;let stored=&store.security;
        if !same_security(given,stored) {
            return Err("普通概览证券完整声明不一致，原资料保留".into());
        }
        if let Some(query)=&request.estimate_query {
            if query.series.scope!=store.scope || query.known_ms>now || query.as_of_ms>now {
                return Err("预期查询范围或知识时点无法核实".into());
            }
        }
        if let Some(query)=&request.cash_query {
            if query.series.scope!=store.scope||query.known_ms>now||query.as_of_ms>now{return Err("现金质量查询范围或知识时点无法核实".into())}
        }
        if let Some(query)=&request.financial_query {
            if query.series.scope!=store.scope||query.as_of_ms>now||query.known_ms>now{return Err("财报查询范围或知识时点无法核实".into())}
        }
        let mut response=json!({"cash_capture_allowed":!readonly&&stored.kind=="stock","estimate_capture_allowed":!readonly&&stored.kind=="stock","securities":[{"editable":false,"kind":stored.kind,
            "catalog":store.scope.catalog,"instrument":store.scope.entity,"listing":"",
            "symbol":stored.symbol,"name":stored.name,"venue":stored.venue,"currency":stored.currency,
            "timezone":"","from_ms":0,"revision":1}]});
        let views=store.read_overview(now)?;
        match views.research {
            Ok(view)=>response["research_view"]=serde_json::to_value(view).map_err(|_|"普通概览研究回执无法生成")?,
            Err(_)=>response["research_error"]=json!("研究档案读取失败，不能据此判断没有研究。"),
        }
        match views.valuation {
            Ok(view)=>response["valuation_view"]=serde_json::to_value(view).map_err(|_|"普通概览估值回执无法生成")?,
            Err(_)=>response["valuation_error"]=json!("估值与机会档案尚不可读取，结果保持未知。"),
        }
        let estimates=views.estimates;
        match &estimates {
            Ok(snapshots)=>response["estimate_view"]=json!({"scope":store.scope,"checked_ms":now,"snapshots":snapshots}),
            Err(_)=>response["estimate_error"]=json!("盈利预期来源读取失败，不能据此判断没有历史。"),
        }
        let cash=views.cash;
        match &cash{
            Ok(snapshots)=>response["cash_view"]=json!({"scope":store.scope,"checked_ms":now,"snapshots":snapshots}),
            Err(_)=>response["cash_error"]=json!("现金财报来源读取失败，不能据此判断没有资料。"),
        }
        let financial=views.financial;
        match &financial{
            Ok(supplements)=>{response["financial_view"]=json!({"version":1,"scope":store.scope,"checked_ms":now,"supplements":supplements});response["financial_capture_allowed"]=json!(!readonly&&store.security.kind=="stock");},
            Err(_)=>response["financial_error"]=json!("补充财报读取失败，不能据此判断没有记录。"),
        }
        if let Some(query)=request.cash_query {
            if store.security.kind!="stock"{return Err("基金不适用公司现金质量".into())}
            let snapshots=cash.as_ref().map_err(|_|"现金财报来源无法核实，未计算现金质量")?;
            let outcome=nanfeng_core::cash_quality::calculate_cash_quality(snapshots,&query).map_err(|e|e.to_string())?;
            match nanfeng_core::cash_quality::read_cash_history(snapshots,&query){
                Ok(history)=>{
                    match financial.as_ref().map_err(Clone::clone).and_then(|points|nanfeng_core::company_financials::history::read_eps_history(snapshots,points,&query,&history)){
                        Ok(eps)=>response["eps_history"]=json!({"query":query,"history":eps}),
                        Err(_)=>response["eps_history_error"]=json!("披露每股盈利历史未能核对，现金历史保留。"),
                    }
                    response["cash_history"]=json!({"query":query,"history":history});
                },
                Err(_)=>response["cash_history_error"]=json!("历史财报口径无法核实，当前期间结果保留。"),
            }
            match nanfeng_core::cash_quality::growth::read_cash_growth(snapshots,&query){
                Ok(growth)=>response["cash_growth"]=json!({"query":query,"growth":growth}),
                Err(_)=>response["cash_growth_error"]=json!("增长口径无法核实，当前期间及历史结果保留。"),
            }
            response["cash_quality"]=json!({"query":query,"outcome":outcome});
        }
        if let Some(query)=request.financial_query {
            if store.security.kind!="stock"{return Err("基金不适用公司财报指标".into())}
            let parents=cash.as_ref().map_err(|_|"财报原始来源无法核对")?;
            match financial.as_ref().map_err(|_|"财报补充来源无法核对".to_string()).and_then(|points|nanfeng_core::company_financials::read_disclosed_financials(parents,points,&query)){
                Ok(value)=>{
                    response["reported_financials"]=json!({"query":query,"result":value});
                    if let Ok(points)=financial.as_ref(){
                        match nanfeng_core::company_financials::history::read_financial_history(parents,points,&query){
                            Ok(history)=>response["reported_financials"]["history"]=json!(history),
                            Err(_)=>response["reported_financials"]["history_error"]=json!("财报历史未能核对"),
                        }
                    }
                },
                Err(_)=>response["reported_financials_error"]=json!("本次财报读取未能核对，原有同口径结果保留。"),
            }
        }
        if let Some(query)=request.estimate_query {
            use nanfeng_core::earnings_revisions::{read_revision,read_current,Metric};
            if store.security.kind!="stock"{return Err("基金不适用公司预期修正".into())}
            let snapshots=estimates.map_err(|_|"盈利预期来源无法核实，未计算修正")?;
            let outcome=read_revision(&query,&snapshots).map_err(|e|e.to_string())?;
            let current=read_current(&query,&snapshots).map_err(|e|e.to_string())?;
            let mut revisions=Vec::new();
            for window in if query.series.metric==Metric::Fcf{vec![30,90]}else{vec![7,30,90]} {
                let mut requested=query.clone();requested.window_days=window;
                let value=read_revision(&requested,&snapshots).map_err(|e|e.to_string())?;
                revisions.push(json!({"query":requested,"outcome":value}));
            }
            response["estimate_revision"]=json!({"query":query,"outcome":outcome});
            response["estimate_current"]=json!({"query":query,"outcome":current});
            response["estimate_revisions"]=json!(revisions);
        }
        Ok(response)
    }
    pub(crate) fn backup(&mut self,parent:&Path,request:crate::ordinary_backup::Request,now:i64)->Result<Value,String>{
        let changes=matches!(&request,crate::ordinary_backup::Request::Confirm{..}|crate::ordinary_backup::Request::Open{..});
        if changes{self.valuation_cancelled=None;self.review_pending=None;self.watch_pending=None;self.decision_pending=None;self.pending=None;self.valuation_pending=None;self.observation_pending=None;}
        self.backup.dispatch(parent,request,now)
    }
    pub(crate) fn dispatch(&mut self,root:&Path,request:Request,now:i64)->Result<Value,String> {
        if matches!(&request.operation,crate::ledger::Request::OrdinaryReviewView|crate::ledger::Request::OrdinaryReviewPrepare{..}|crate::ledger::Request::OrdinaryReviewFinish{..}) {
            return self.review_dispatch(root,request,now);
        }
        let read=matches!(&request.operation,crate::ledger::Request::AiView|crate::ledger::Request::Accounts|crate::ledger::Request::ResearchView{..}|crate::ledger::Request::ResearchCompare{..}|crate::ledger::Request::ValuationView{..}|crate::ledger::Request::TypedDecisionView|crate::ledger::Request::WatchView);
        let(root,readonly)=self.backup.source(root,&request.namespace,read)?;let root=root.as_path();
        if !matches!(&request.operation,crate::ledger::Request::AiView|crate::ledger::Request::WatchView|crate::ledger::Request::WatchPrepare{..}|crate::ledger::Request::WatchConfirm{..}|crate::ledger::Request::TypedDecisionView|crate::ledger::Request::TypedDecisionPrepare{..}|crate::ledger::Request::TypedDecisionFinish{..}|crate::ledger::Request::Accounts|crate::ledger::Request::ResearchView{..}|crate::ledger::Request::ResearchCompare{..}|crate::ledger::Request::ResearchSave{..}|crate::ledger::Request::ResearchQuestionSave{..}|crate::ledger::Request::ResearchQuestionRevisionSave{..}|crate::ledger::Request::ResearchPrepare{..}|crate::ledger::Request::ResearchFinish{..}|crate::ledger::Request::ValuationView{..}|crate::ledger::Request::ValuationCandidate{..}|crate::ledger::Request::ValuationPrepare{..}|crate::ledger::Request::ValuationFinish{..}|crate::ledger::Request::ValuationObservationPrepare{..}|crate::ledger::Request::ValuationObservationFinish{..}) {return Err("此动作尚未接通普通研究；金融数据须走独立原生入口".into())}
        if matches!(&request.operation,crate::ledger::Request::AiView) {
            let securities=if let Some(security)=request.security { vec![security] } else { Store::securities_readonly(root,&request.namespace)? };
            let mut tasks=vec![];let mut facts=vec![];let mut scopes=vec![];
            for security in securities {
                let store=Store::open_readonly(root,&request.namespace,&security)?;
                let view=store.ordinary_ai_view()?;scopes.push(store.scope.clone());tasks.extend(view.tasks);facts.extend(view.facts);
            }
            tasks.sort_by(|a,b|b.task.created_ms.cmp(&a.task.created_ms).then(a.task.id.cmp(&b.task.id)));
            return Ok(json!({"ai_view":{"tasks":tasks,"facts":facts},"ordinary_ai_namespace":request.namespace,"ordinary_ai_scopes":scopes}));
        }
        if request.security.is_none() && matches!(&request.operation,crate::ledger::Request::WatchView) {
            let mut reports=vec![];let mut facts=vec![];let mut handling=vec![];
            let securities=Store::securities_readonly(root,&request.namespace)?;
            for security in securities{let mut store=Store::open_readonly(root,&request.namespace,&security)?;let v=store.ordinary_watch_view()?;reports.extend(v.reports);facts.extend(v.facts);handling.extend(v.handling);}
            return Ok(json!({"watch_view":{"reports":reports,"facts":facts,"handling":handling}}));
        }
        if request.security.is_none() && matches!(&request.operation,crate::ledger::Request::TypedDecisionView) {
            let mut decisions=Vec::new();
            let securities=if readonly{Store::securities_readonly(root,&request.namespace)}else{Store::securities(root,&request.namespace)}?;
            for security in securities {let mut store=if readonly{Store::open_readonly(root,&request.namespace,&security)}else{Store::open(root,&request.namespace,&security)}?;decisions.extend(store.ordinary_decision_history()?);}
            return Ok(json!({"typed_decision_view":{"decisions":decisions,"links":[],"summaries":[],"coverage":[]}}));
        }
        if request.security.is_none() {
            if !matches!(&request.operation,crate::ledger::Request::Accounts){return Err("普通研究缺少证券范围".into())}
            return Ok(json!({"ordinary_securities":if readonly{Store::securities_readonly(root,&request.namespace)?}else{Store::securities(root,&request.namespace)?}}));
        }
        let mut store=if readonly||matches!(&request.operation,crate::ledger::Request::WatchView){Store::open_readonly(root,&request.namespace,request.security.as_ref().unwrap())}else{Store::open(root,&request.namespace,request.security.as_ref().unwrap())}?;
        // Catalog and other-company reads cannot consume an explicit pending preview.
        // Mutations still invalidate foreign scopes, and finish rechecks the exact scope/token.
        if !read {
        if self.pending.as_ref().is_some_and(|(scope,_)|scope!=&store.scope){self.pending=None}
        if self.valuation_pending.as_ref().is_some_and(|p|p.publication.frozen_candidate.scope!=store.scope){self.valuation_pending=None}
        if self.observation_pending.as_ref().is_some_and(|p|p.observation.scope!=store.scope){self.observation_pending=None}
        if self.decision_pending.as_ref().is_some_and(|p|p.owner!=store.scope.owner||p.draft.catalog!=store.scope.catalog||p.draft.instrument!=store.scope.entity){self.decision_pending=None}
        if self.watch_pending.as_ref().is_some_and(|p|p.scope!=store.scope){self.watch_pending=None}
        }
        let mut response=json!({"securities":[{"editable":false,"kind":store.security.kind,"catalog":store.scope.catalog,"instrument":store.scope.entity,"listing":"","symbol":store.security.symbol,"name":store.security.name,"venue":store.security.venue,"currency":store.security.currency,"timezone":"","from_ms":0,"revision":1}]});
        match request.operation {
            crate::ledger::Request::WatchView=>response["watch_view"]=serde_json::to_value(store.ordinary_watch_view()?).map_err(|_|"普通跟踪读取无法生成")?,
            crate::ledger::Request::WatchPrepare{command}=>{self.watch_pending=None;let p=store.ordinary_watch_prepare(*command,now)?;response["watch_preview"]=serde_json::to_value(&p).map_err(|_|"普通跟踪预览无法生成")?;self.watch_pending=Some(p);},
            crate::ledger::Request::WatchConfirm{token,publish,confirmed}=>{let p=self.watch_pending.as_ref().ok_or("请重新预览普通跟踪")?;if p.token!=token{return Err("普通跟踪预览标识变化".into())}if publish{store.ordinary_watch_confirm(p,confirmed,now)?;response["watch_saved_job_id"]=json!(p.job_id);response["watch_saved_review_fingerprint"]=json!(p.review_fingerprint);}else{response["watch_cancelled_token"]=json!(token);}self.watch_pending=None;},
            crate::ledger::Request::TypedDecisionView=>response["typed_decision_view"]=json!({"decisions":store.ordinary_decision_history()?,"links":[],"summaries":[],"coverage":[]}),
            crate::ledger::Request::TypedDecisionPrepare{draft}=>{
                self.decision_pending=None;self.pending=None;self.valuation_pending=None;self.observation_pending=None;self.decision_pending=None;
                let preview=Box::new(store.ordinary_decision_prepare(*draft,now)?);
                response["typed_decision_preview"]=serde_json::to_value(&preview).map_err(|_|"普通决定预览无法生成")?;
                self.decision_pending=Some(preview);
            },
            crate::ledger::Request::TypedDecisionFinish{token,publish,confirmed}=>{
                let preview=self.decision_pending.as_ref().ok_or("请重新预览普通决定")?;
                if preview.token!=token{return Err("普通决定预览标识变化".into())}
                if publish{response["typed_decision_frozen"]=serde_json::to_value(store.ordinary_decision_confirm(preview,confirmed,now)?).map_err(|_|"普通决定保存回执无法生成")?;}
                else{response["typed_decision_cancelled_token"]=json!(token);}
                self.decision_pending=None;
            },
            crate::ledger::Request::Accounts=>{},
            crate::ledger::Request::ResearchView{selection}=>response["research_view"]=serde_json::to_value(store.view(&selection,now)?).map_err(|_|"普通研究回执无法生成")?,
            crate::ledger::Request::ResearchCompare{selection}=>{
                let left=store.view(&selection.left,now)?;let right=store.view(&selection.right,now)?;
                response["research_comparison"]=serde_json::to_value(nanfeng_core::research::compare_branches(&left.report,&right.report).map_err(|e|e.to_string())?).map_err(|_|"普通研究比较回执无法生成")?;
            },
            crate::ledger::Request::ResearchSave{fact,authorized}=>store.save(&fact,authorized,now)?,
            crate::ledger::Request::ResearchQuestionRevisionSave{draft,authorized}=>response["research_question_revision"]=serde_json::to_value(store.research_question_revision_save(&draft,authorized,now)?).map_err(|_|"普通研究问题修订回执无法生成")?,
            crate::ledger::Request::ResearchQuestionSave{draft,authorized}=>response["research_question"]=serde_json::to_value(store.research_question_save(&draft,authorized,now)?).map_err(|_|"普通研究问题回执无法生成")?,
            crate::ledger::Request::ResearchPrepare{candidate_id,reason}=>{
                self.valuation_pending=None;self.observation_pending=None;self.decision_pending=None;
                self.pending=None;
                let preview=store.prepare(&candidate_id,&reason,now)?;
                response["research_preview"]=serde_json::to_value(&preview).map_err(|_|"普通研究预览无法生成")?;
                self.pending=Some((store.scope.clone(),preview));
            },
            crate::ledger::Request::ResearchFinish{token,publish,confirmed}=>{
                let(scope,preview)=self.pending.take().ok_or("请重新预览普通研究发布")?;
                if scope!=store.scope||token!=preview.token{return Err("普通研究预览范围或标识已变化".into())}
                if publish{response["research_publication"]=serde_json::to_value(store.publish(&preview,confirmed,now)?).map_err(|_|"普通研究发布回执无法生成")?;}
            },
            crate::ledger::Request::ValuationView{selection}=>response["valuation_view"]=serde_json::to_value(store.valuation_view(&selection,now)?).map_err(|_|"普通估值读取回执无法生成")?,
            crate::ledger::Request::ValuationCandidate{candidate,confirmed}=>response["valuation_calculation"]=serde_json::to_value(store.valuation_candidate(&candidate,confirmed,now)?).map_err(|_|"普通估值计算回执无法生成")?,
            crate::ledger::Request::ValuationPrepare{candidate_id,reason}=>{
                self.pending=None;self.valuation_pending=None;self.observation_pending=None;self.decision_pending=None;
                let preview=Box::new(store.valuation_prepare(&candidate_id,&reason,now)?);
                response["valuation_preview"]=serde_json::to_value(&preview).map_err(|_|"普通估值预览回执无法生成")?;
                self.valuation_pending=Some(preview);
            },
            crate::ledger::Request::ValuationFinish{token,publish,confirmed}=>{
                let replay=!publish&&self.valuation_cancelled.as_ref().is_some_and(|(saved_root,namespace,scope,cancelled)|saved_root==root&&namespace==&request.namespace&&scope==&store.scope&&cancelled==&token);
                if !replay {
                    let current=self.valuation_pending.as_ref().ok_or("请重新预览普通估值发布")?;
                    if current.publication.frozen_candidate.scope!=store.scope{return Err("普通估值预览公司或来源范围不一致".into())}
                    let preview=self.valuation_pending.take().unwrap();
                    if token!=preview.token{return Err("普通估值预览标识不一致".into())}
                    if publish{response["valuation_publication"]=serde_json::to_value(store.valuation_publish(&preview,confirmed,now)?).map_err(|_|"普通估值发布回执无法生成")?;}
                    else{self.valuation_cancelled=Some((root.to_path_buf(),request.namespace.clone(),store.scope.clone(),token.clone()));}
                }
                if !publish{response["valuation_cancelled_token"]=json!(token);}
            },
            crate::ledger::Request::ValuationObservationPrepare{observation}=>{
                self.pending=None;self.valuation_pending=None;self.observation_pending=None;self.decision_pending=None;
                let preview=Box::new(store.valuation_observation_prepare(&observation,now)?);
                response["valuation_observation_preview"]=serde_json::to_value(&preview).map_err(|_|"普通观察预览无法生成")?;
                self.observation_pending=Some(preview);
            },
            crate::ledger::Request::ValuationObservationFinish{token,publish,confirmed}=>{
                let preview=self.observation_pending.as_ref().ok_or("请重新预览普通机会观察")?;
                if preview.token!=token||preview.observation.scope!=store.scope{return Err("普通观察预览标识或范围变化".into())}
                if publish{store.valuation_observation_confirm(preview,confirmed,now)?;response["valuation_observation_saved_id"]=json!(preview.observation.id);}
                else{response["valuation_observation_cancelled_token"]=json!(token);}
                self.observation_pending=None;
            },
            _=>unreachable!(),
        }
        Ok(response)
    }
    fn review_dispatch(&mut self,parent:&Path,request:Request,now:i64)->Result<Value,String>{
        use crate::ledger::Request as Op;
        let read=matches!(&request.operation,Op::OrdinaryReviewView);
        let(root,readonly)=self.backup.source(parent,&request.namespace,read)?;
        if read {
            let securities=match request.security {Some(s)=>vec![s],None=>Store::securities_readonly(&root,&request.namespace)?};
            let mut history=vec![];
            for security in securities {let mut store=Store::open_readonly(&root,&request.namespace,&security)?;history.extend(store.ordinary_review_history()?);}
            return Ok(json!({"ordinary_review_view":{"history":history}}));
        }
        if readonly{return Err("只读普通资料不能保存复盘或会议".into());}
        let security=request.security.ok_or("公共复盘证券范围未声明")?;
        let mut store=Store::open(&root,&request.namespace,&security)?;
        if self.review_pending.as_ref().is_some_and(|p|p.sources.scope!=store.scope){self.review_pending=None;}
        match request.operation {
            Op::OrdinaryReviewPrepare{draft}=>{
                self.review_pending=None;
                let preview=Box::new(store.ordinary_review_prepare(*draft,now)?);
                let response=json!({"ordinary_review_preview":preview});self.review_pending=Some(preview);Ok(response)
            },
            Op::OrdinaryReviewFinish{token,publish,confirmed}=>{
                let preview=self.review_pending.as_ref().ok_or("请重新预览公共复盘")?;
                if preview.token!=token{return Err("公共复盘预览标识不一致，原预览保留".into());}
                let response=if publish {json!({"ordinary_review_frozen":store.ordinary_review_confirm(preview,confirmed,now)?})}else{json!({"ordinary_review_cancelled_token":token})};
                self.review_pending=None;Ok(response)
            },_=>unreachable!(),
        }
    }
}
#[tauri::command]
pub(crate) async fn ordinary_estimate_capture(app:tauri::AppHandle,request:EstimateCaptureRequest)->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(move || {
    let state=app.state::<State>();
    let root=app.path().app_data_dir().map_err(|_|"普通研究目录不可用")?.join("ordinary-research");
    let runtime=state.0.lock().map_err(|_|"普通研究会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
    let result=runtime.capture_estimate(&root,request,now);
    result
    }).await.map_err(|_|"普通研究任务中断，请重新读取状态")?
}
#[tauri::command]
pub(crate) async fn ordinary_research_action(app:tauri::AppHandle,request:Request)->Result<Value,String> {
    tauri::async_runtime::spawn_blocking(move || {
    let state=app.state::<State>();
    let root=app.path().app_data_dir().map_err(|_|"普通研究目录不可用")?.join("ordinary-research");
    let mut runtime=state.0.lock().map_err(|_|"普通研究会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
    let result=runtime.dispatch(&root,request,now);
    result
    }).await.map_err(|_|"普通研究任务中断，请重新读取状态")?
}

#[tauri::command]
pub(crate) async fn ordinary_security_overview(app:tauri::AppHandle,request:OverviewRequest,initialize_missing:Option<bool>,compact_documents:Option<bool>)->Result<Value,String> {
    // Disk reads and the shared ordinary-data lock must never occupy Android's
    // synchronous JavaScript bridge. Keep the original owner and validation.
    tauri::async_runtime::spawn_blocking(move || {
    let state=app.state::<State>();
    let root=app.path().app_data_dir().map_err(|_|"普通研究目录不可用")?.join("ordinary-research");
    let runtime=state.0.lock().map_err(|_|"普通研究会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
    let result=runtime.overview_with_initialization(&root,request,now,initialize_missing.unwrap_or(false))?;
    drop(runtime);
    if compact_documents.unwrap_or(false) { crate::ordinary_overview_transport::encode(result) } else { Ok(result) }
    }).await.map_err(|_|"普通研究任务中断，请重新读取状态")?
}
#[tauri::command]
pub(crate) async fn ordinary_cash_capture(app:tauri::AppHandle,request:CashCaptureRequest)->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(move || {
    let state=app.state::<State>();
    let root=app.path().app_data_dir().map_err(|_|"普通研究目录不可用")?.join("ordinary-research");
    let runtime=state.0.lock().map_err(|_|"普通研究会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
    let result=runtime.capture_cash(&root,request,now);
    result
    }).await.map_err(|_|"普通研究任务中断，请重新读取状态")?
}

#[tauri::command]
pub(crate) async fn ordinary_financial_capture(app:tauri::AppHandle,request:FinancialCaptureRequest)->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(move || {
    let state=app.state::<State>();
    let root=app.path().app_data_dir().map_err(|_|"普通研究目录不可用")?.join("ordinary-research");
    let runtime=state.0.lock().map_err(|_|"普通研究会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
    let result=runtime.capture_financial(&root,request,now);
    result
    }).await.map_err(|_|"普通研究任务中断，请重新读取状态")?
}

#[cfg(test)]
#[path = "ordinary_estimate_capture_contract.rs"]
mod estimate_capture_contract;
#[cfg(test)]
#[path = "ordinary_cash_quality_contract.rs"]
mod cash_quality_contract;
#[cfg(test)]
#[path = "ordinary_cash_growth_contract.rs"]
mod cash_growth_contract;
#[cfg(test)]
#[path = "ordinary_nonempty_recovery_contract.rs"]
mod nonempty_recovery_contract;

#[cfg(test)]
#[path = "ordinary_eps_history_contract.rs"]
mod eps_history_contract;

#[cfg(test)]
#[path = "ordinary_overview_contract.rs"]
mod overview_contract;

#[cfg(test)]
#[path = "ordinary_research_workspace_contract.rs"]
mod workspace_contract;

#[cfg(test)]
mod contract {
 use super::*;
 use nanfeng_core::research::*;
 use crate::ledger::Request as F;
 #[test]
 fn ordinary_ai_history_reads_without_identity_or_creating_sources() {
  let parent=tempfile::tempdir().unwrap();let root=parent.path().join("absent-public-source");
  let response=Runtime::default().dispatch(&root,Request{namespace:"guest".into(),security:None,operation:F::AiView},1000).unwrap();
  assert_eq!(response["ai_view"]["tasks"],json!([]));
  assert_eq!(response["ordinary_ai_namespace"],"guest");
  assert!(!root.exists(),"AI history reading must not create or migrate a source");
 }
 #[test]
 fn ordinary_estimate_overview_keeps_pit_scope_and_database_bytes() {
  use nanfeng_core::{decimal::DecimalValue as D,earnings_revisions::*};
  use nanfeng_storage::ordinary_estimates::CaptureDraft;
  let root=tempfile::tempdir().unwrap();let security=security();
  let mut store=Store::open(root.path(),"guest",&security).unwrap();let scope=store.scope.clone();
  let asof=1_743_451_200_000i64;let baseline=1_740_862_800_000i64;
  let document=b"isolated-source\n2025-03-01,8.20\n2025-03-31,8.61".to_vec();let sha=bytes_hash(&document);
  store.save(&ResearchFact::Original(OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("isolated-estimates.csv".into()),published_ms:asof,collected_ms:asof+1000,document,document_sha256:sha.clone(),archive_extraction:None}),true,asof+1000).unwrap();
  let series=SeriesKey{scope:scope.clone(),metric:Metric::Eps,fiscal_year:"FY2025".into(),fiscal_end:"2025-12-31".into(),fiscal_definition:"calendar fiscal year".into(),currency:"USD".into(),unit:"USD/share".into(),accounting_basis:"GAAP diluted".into(),share_basis:"unadjusted-v1".into(),provider:"isolated-source".into(),timezone:"America/New_York".into()};
  for (id,observed,value,recorded) in [(1,baseline,"8.20",asof+10000),(2,asof,"8.61",asof+20000)] {
   store.capture_estimate(&CaptureDraft{id:format!("{id:032x}"),series:series.clone(),observed_ms:observed,published_ms:Some(observed),source_record:"7".repeat(32),document_sha256:sha.clone(),value:Some(value.parse().unwrap()),analyst_count:Some(20),quality:Quality::Available},true,recorded).unwrap();
  }
  drop(store);
  let file=std::fs::read_dir(root.path()).unwrap().map(|e|e.unwrap().path()).find(|p|p.extension().is_some_and(|e|e=="sqlite3")).unwrap();let before=std::fs::read(&file).unwrap();
  let query=RevisionQuery{series,as_of_ms:asof,known_ms:asof+30000,window_days:30,maximum_gap_days:7,near_zero:"0.01".parse::<D>().unwrap(),thresholds:Thresholds{version:"erm-initial-thresholds-v1".into(),mild_percent:"0.5".parse().unwrap(),significant_percent:"2".parse().unwrap()}};
  let runtime=Runtime::default();
  let response=runtime.overview(root.path(),OverviewRequest{financial_query:None,cash_query:None,namespace:"guest".into(),security:security.clone(),estimate_query:Some(query.clone())},asof+40000).unwrap();
  assert_eq!(response["estimate_view"]["scope"],serde_json::to_value(&scope).unwrap());assert_eq!(response["estimate_view"]["snapshots"].as_array().unwrap().len(),2);
  assert_eq!(response["estimate_revision"]["query"],serde_json::to_value(&query).unwrap());assert_eq!(response["estimate_revision"]["outcome"]["status"],"comparable");assert_eq!(response["estimate_revision"]["outcome"]["detail"]["percent_change"],"5");
  assert_eq!(response["estimate_current"]["outcome"]["status"],"available");assert_eq!(response["estimate_current"]["outcome"]["detail"]["snapshot"]["id"],format!("{:032x}",2));
  assert_eq!(response["estimate_revisions"].as_array().unwrap().iter().map(|v|v["query"]["window_days"].as_u64().unwrap()).collect::<Vec<_>>(),vec![7,30,90]);
  let mut early=query.clone();early.known_ms=asof+15000;let early_read=runtime.overview(root.path(),OverviewRequest{financial_query:None,cash_query:None,namespace:"guest".into(),security:security.clone(),estimate_query:Some(early)},asof+40000).unwrap();assert_eq!(early_read["estimate_revision"]["outcome"]["detail"],"current_missing");
  let mut future=query.clone();future.known_ms=asof+40001;assert!(runtime.overview(root.path(),OverviewRequest{financial_query:None,cash_query:None,namespace:"guest".into(),security:security.clone(),estimate_query:Some(future)},asof+40000).is_err());
  let mut foreign=query.clone();foreign.series.scope.owner="8".repeat(32);assert!(runtime.overview(root.path(),OverviewRequest{financial_query:None,cash_query:None,namespace:"guest".into(),security,estimate_query:Some(foreign)},asof+40000).is_err());
  assert_eq!(std::fs::read(&file).unwrap(),before);
  if let Some(output)=std::env::var_os("NANFENG_EARNINGS_OVERVIEW_OUTPUT"){std::fs::write(output,serde_json::to_vec(&response).unwrap()).unwrap();}
 }
 fn security()->Security {Security{id:"US:SYNRESEARCH:USD:stock".into(),symbol:"SYNRESEARCH".into(),name:"Isolated ordinary research".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
 #[test]
 fn ordinary_question_shared_source_consent_idempotency_scope_and_reopen() {
  let temp=tempfile::tempdir().unwrap();let root=temp.path();let mut runtime=Runtime::default();
  let store=Store::open(root,"guest",&security()).unwrap();let scope=store.scope.clone();drop(store);
  let selection=nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"6".repeat(32),branch:"main".into()};
  let original=ResearchFact::Original(OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic-question-source.txt".into()),published_ms:1,collected_ms:2,document:b"Revenue10 Costs15".to_vec(),document_sha256:bytes_hash(b"Revenue10 Costs15"),archive_extraction:None});
  send(&mut runtime,root,F::ResearchSave{fact:Box::new(original),authorized:true},10).unwrap();
  let before=send(&mut runtime,root,F::ResearchView{selection:selection.clone()},15).unwrap();
  let draft=nanfeng_storage::research::questions::Draft{id:"a".repeat(32),scope:scope.clone(),body:"Does cost growth exceed revenue growth?".into(),source_fact_id:Some("7".repeat(32)),created_ms:11};
  let save=|d,authorized|F::ResearchQuestionSave{draft:d,authorized};
  assert!(send(&mut runtime,root,save(draft.clone(),false),12).is_err());
  assert_eq!(send(&mut runtime,root,F::ResearchView{selection:selection.clone()},12).unwrap()["research_view"]["questions"],json!([]));
  let saved=send(&mut runtime,root,save(draft.clone(),true),12).expect("ordinary question public save entry must be connected");
  assert_eq!(saved["research_question"],serde_json::to_value(&draft).unwrap());
  assert_eq!(send(&mut runtime,root,save(draft.clone(),true),13).unwrap(),saved);
  let mut conflict=draft.clone();conflict.body="Changed same-ID question".into();assert!(send(&mut runtime,root,save(conflict,true),14).is_err());
  let mut bad_source=draft.clone();bad_source.id="b".repeat(32);bad_source.source_fact_id=Some("c".repeat(32));assert!(send(&mut runtime,root,save(bad_source,true),14).is_err());
  let mut bad_scope=draft.clone();bad_scope.id="b".repeat(32);bad_scope.scope.owner="d".repeat(32);assert!(send(&mut runtime,root,save(bad_scope,true),14).is_err());
  assert!(runtime.dispatch(root,Request{namespace:"another-user".into(),security:Some(security()),operation:save(draft.clone(),true)},14).is_err());
  drop(runtime);let mut reopened=Runtime::default();let read=send(&mut reopened,root,F::ResearchView{selection:selection.clone()},15).unwrap();
  assert_eq!(read["research_view"]["questions"],json!([draft]));
  assert_eq!(read["research_view"]["facts"],before["research_view"]["facts"]);
  assert_eq!(read["research_view"]["report"]["input_fingerprint"],before["research_view"]["report"]["input_fingerprint"]);
  let other=Store::open(root,"another-user",&security()).unwrap();let other_selection=nanfeng_storage::identity_research::Selection{catalog:other.scope.catalog.clone(),entity:other.scope.entity.clone(),..selection};drop(other);
  assert_eq!(reopened.dispatch(root,Request{namespace:"another-user".into(),security:Some(security()),operation:F::ResearchView{selection:other_selection}},15).unwrap()["research_view"]["questions"],json!([]));
  if let Some(path)=std::env::var_os("NANFENG_ORDINARY_QUESTIONS_TEST_OUTPUT"){std::fs::write(path,serde_json::to_vec(&json!({"before":before,"saved":saved,"reopened":read})).unwrap()).unwrap();}
 }
 fn send(r:&mut Runtime,root:&Path,operation:F,now:i64)->Result<Value,String>{r.dispatch(root,Request{namespace:"guest".into(),security:Some(security()),operation},now)}
 #[test]
 fn legacy_identity_decision_sources_keep_original_json_bytes() {
  let raw=include_bytes!("../../../../crates/storage/tests/fixtures/legacy-decision-sources.json");
  let expected:Value=serde_json::from_slice(raw).unwrap();
  let sources:nanfeng_storage::research::decisions::Sources=serde_json::from_value(expected.clone()).unwrap();
  assert!(sources.financial.is_some()&&sources.listing.is_some()&&sources.ordinary.is_none());
  assert_eq!(serde_json::to_value(sources).unwrap(),expected);
 }
 #[test]
 fn ordinary_watch_public_entry_without_identity() {
  let temp=tempfile::tempdir().unwrap();
   assert!(send(&mut Runtime::default(),temp.path(),F::WatchView,10).is_err());
   assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(),0,"reading an unarchived declaration must not initialize a database");
   drop(Store::open(temp.path(),"guest",&security()).unwrap());
   let path=std::fs::read_dir(temp.path()).unwrap().next().unwrap().unwrap().path();
   let before=std::fs::read(&path).unwrap();
  let actual=send(&mut Runtime::default(),temp.path(),F::WatchView,10).unwrap();
  assert_eq!(actual["watch_view"]["reports"],json!([]));
   assert_eq!(std::fs::read(path).unwrap(),before,"public watch reads preserve the existing ordinary owner without an identity account");
 }
 #[test]
 fn ordinary_decision_public_entry_without_identity() {
  let temp=tempfile::tempdir().unwrap();
  let actual=send(&mut Runtime::default(),temp.path(),F::TypedDecisionView,10).unwrap();
  assert_eq!(actual["typed_decision_view"]["decisions"],json!([]));
 }
 #[test]
 fn ordinary_source_candidate_explicit_publication_cancel_and_process_reopen() {
  std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
   let temp=tempfile::tempdir().unwrap();let root=temp.path();let mut runtime=Runtime::default();
   let boot=send(&mut runtime,root,F::Accounts,10).unwrap();
   let store=Store::open(root,"guest",&security()).unwrap();let scope=store.scope.clone();drop(store);
   let selection=nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"6".repeat(32),branch:"main".into()};
   assert_eq!(boot["securities"][0]["instrument"],scope.entity);
   let original=OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("isolated synthetic ordinary source".into()),published_ms:1,collected_ms:2,document:b"Revenue10 Costs15".to_vec(),document_sha256:bytes_hash(b"Revenue10 Costs15"),archive_extraction:None};
   let evidence=ResearchEvidence{id:"8".repeat(32),scope:scope.clone(),original_report_id:original.id.clone(),source:original.canonical_source.clone(),title:"Synthetic source".into(),author:"Contract".into(),published_ms:1,collected_ms:3,applicable_from_ms:1,applicable_to_ms:None,locator:EvidenceLocator{label:"whole".into(),byte_start:0,byte_end:9},archive_text_reference:None,document:original.document.clone(),document_sha256:original.document_sha256.clone(),kind:EvidenceKind::PublicFact,extraction:ExtractionMethod::Manual,model:None,supersedes:None};
   let mut counter=evidence.clone();counter.id="a".repeat(32);counter.title="Synthetic cost counterevidence".into();counter.collected_ms=4;counter.locator=EvidenceLocator{label:"cost statement".into(),byte_start:10,byte_end:17};
   let candidate:ThesisCandidate=serde_json::from_value(json!({"id":"9".repeat(32),"scope":scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"Ordinary human synthetic research","body":"A synthetic contract, never personal financial data.","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"},{"anchor":{"evidence_id":counter.id,"fingerprint":fingerprint(&counter)},"stance":"counter"}],"author":{"kind":"human","user_id":scope.owner},"created_ms":5})).unwrap();
   for fact in [ResearchFact::Original(original),ResearchFact::Evidence(evidence),ResearchFact::Evidence(counter),ResearchFact::Candidate(candidate.clone())] {
    send(&mut runtime,root,F::ResearchSave{fact:Box::new(fact),authorized:true},10).unwrap();
   }
   // Identical fact retry is safe; missing consent and changed same-ID bodies cannot overwrite.
   send(&mut runtime,root,F::ResearchSave{fact:Box::new(ResearchFact::Candidate(candidate.clone())),authorized:true},11).unwrap();
   assert!(send(&mut runtime,root,F::ResearchSave{fact:Box::new(ResearchFact::Candidate(candidate.clone())),authorized:false},11).is_err());
   let mut conflicting=candidate.clone();conflicting.body="Changed same-ID body".into();
   assert!(send(&mut runtime,root,F::ResearchSave{fact:Box::new(ResearchFact::Candidate(conflicting)),authorized:true},11).is_err());
   let prepare=||F::ResearchPrepare{candidate_id:candidate.id.clone(),reason:"Human reviewed the synthetic source".into()};
   let token=send(&mut runtime,root,prepare(),20).unwrap()["research_preview"]["token"].as_str().unwrap().to_string();
   super::overview_contract::assert_preview_slots_survive_cross_security_read(&runtime,root,20);
   send(&mut runtime,root,F::ResearchFinish{token,publish:false,confirmed:false},21).unwrap();
   let ready=send(&mut runtime,root,F::ResearchView{selection:selection.clone()},22).unwrap();assert_eq!(ready["research_view"]["report"]["publications"],json!([]));
   let token=send(&mut runtime,root,prepare(),30).unwrap()["research_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut runtime,root,F::ResearchFinish{token,publish:true,confirmed:false},31).is_err());
   let token=send(&mut runtime,root,prepare(),40).unwrap()["research_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut runtime,root,F::ResearchFinish{token,publish:true,confirmed:true},300041).is_err());
   let preview=send(&mut runtime,root,prepare(),300050).unwrap();let token=preview["research_preview"]["token"].as_str().unwrap().to_string();
   let published=send(&mut runtime,root,F::ResearchFinish{token:token.clone(),publish:true,confirmed:true},300051).unwrap();
   assert_eq!(published["research_publication"],preview["research_preview"]["publication"]);
   assert!(send(&mut runtime,root,F::ResearchFinish{token,publish:true,confirmed:true},300052).is_err());
   drop(runtime);let mut reopened=Runtime::default();let actual=send(&mut reopened,root,F::ResearchView{selection:selection.clone()},300060).unwrap();
   assert_eq!(actual["research_view"]["report"]["publications"],json!([published["research_publication"]]));
   assert_eq!(actual["research_view"]["facts"].as_array().unwrap().len(),5);
   let research_preview=preview.clone();
   // Ordinary valuation must consume these exact public research versions without an identity grant.
   let thesis:ThesisPublication=serde_json::from_value(published["research_publication"].clone()).unwrap();
   let evidence=actual["research_view"]["facts"].as_array().unwrap().iter().find(|f|f["kind"]=="evidence").unwrap()["fact"].clone();
   let evidence:ResearchEvidence=serde_json::from_value(evidence).unwrap();
   let valuation:nanfeng_core::valuation::ValuationCandidate=serde_json::from_value(json!({
    "id":"b".repeat(32),"valuation_id":"c".repeat(32),"scope":scope,"base_publication":null,
    "thesis":{"id":thesis.id,"fingerprint":fingerprint(&thesis)},"financial_evidence":[{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)}],
    "applicability":"normalized_positive_non_financial","applicability_reason":"Isolated synthetic normalized EPS; not a real company",
    "model":"price_earnings","currency":"USD","monetary_unit":null,"share_unit":null,
    "as_of_ms":300061,"forecast_start_ms":300061,"forecast_end_ms":31536300061_i64,"created_ms":300061,"valid_until_ms":900000,
    "scenarios":[{"fcff":null,"multiple":null},{"fcff":null,"multiple":null},{"fcff":null,"multiple":null}],
    "per_share_scenarios":[{"value":"1","multiple":"10"},{"value":"2","multiple":"15"},{"value":"3","multiple":"20"}],
    "dcf":null,"excess_cash":null,"interest_bearing_debt":null,"basic_shares":null,"incremental_dilution":null,
    "ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["Synthetic EPS assumption"],"risks":["EPS may fail"],
    "author":{"kind":"human","user_id":scope.owner},"reason":"Explicit synthetic input review"
   })).unwrap();
   let calculated=send(&mut reopened,root,F::ValuationCandidate{candidate:Box::new(valuation.clone()),confirmed:true},300062).unwrap();
   assert_eq!(calculated["valuation_calculation"]["status"]["details"]["scenarios"],json!(["10","30","60"]),"synthetic calculation: {calculated}");
   let valuation_selection=nanfeng_storage::identity_valuation::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone()};
   assert!(send(&mut reopened,root,F::ValuationCandidate{candidate:Box::new(valuation.clone()),confirmed:false},300062).is_err());
   let mut changed=valuation.clone();changed.reason="Same ID changed assumptions".into();
   assert!(send(&mut reopened,root,F::ValuationCandidate{candidate:Box::new(changed),confirmed:true},300062).is_err());
   send(&mut reopened,root,F::ValuationCandidate{candidate:Box::new(valuation.clone()),confirmed:true},300062).unwrap();
   let prepare=||F::ValuationPrepare{candidate_id:valuation.id.clone(),reason:"Human froze synthetic assumptions".into()};
   let preview=send(&mut reopened,root,prepare(),300063).unwrap();let token=preview["valuation_preview"]["token"].as_str().unwrap().to_string();
   super::overview_contract::assert_preview_slots_survive_cross_security_read(&reopened,root,300063);
   send(&mut reopened,root,F::ValuationFinish{token:token.clone(),publish:false,confirmed:false},300064).unwrap();
   let retry=send(&mut reopened,root,F::ValuationFinish{token:token.clone(),publish:false,confirmed:false},300064).unwrap();
   assert_eq!(retry["valuation_cancelled_token"],token);
   let other=tempfile::tempdir().unwrap();
   assert!(send(&mut reopened,other.path(),F::ValuationFinish{token:token.clone(),publish:false,confirmed:false},300064).is_err());
   assert!(send(&mut Runtime::default(),root,F::ValuationFinish{token:token.clone(),publish:false,confirmed:false},300064).is_err());
   let newer=send(&mut reopened,root,prepare(),300064).unwrap()["valuation_preview"]["token"].as_str().unwrap().to_string();
   send(&mut reopened,root,F::ValuationFinish{token:token.clone(),publish:false,confirmed:false},300064).unwrap();
   assert_eq!(send(&mut reopened,root,F::ValuationFinish{token:newer.clone(),publish:false,confirmed:false},300064).unwrap()["valuation_cancelled_token"],newer);
   assert!(send(&mut reopened,root,F::ValuationFinish{token:newer,publish:true,confirmed:true},300064).is_err());
   let canceled=send(&mut reopened,root,F::ValuationView{selection:valuation_selection.clone()},300065).unwrap();
   assert_eq!(canceled["valuation_view"]["facts"].as_array().unwrap().len(),1);
   let preview=send(&mut reopened,root,prepare(),300066).unwrap();let token=preview["valuation_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut reopened,root,F::ValuationFinish{token,publish:true,confirmed:false},300067).is_err());
   let expired=send(&mut reopened,root,prepare(),300068).unwrap();
   assert!(send(&mut reopened,root,F::ValuationFinish{token:expired["valuation_preview"]["token"].as_str().unwrap().into(),publish:true,confirmed:true},600069).is_err());
   let preview=send(&mut reopened,root,prepare(),600070).unwrap();let token=preview["valuation_preview"]["token"].as_str().unwrap().to_string();
   let published_valuation=send(&mut reopened,root,F::ValuationFinish{token,publish:true,confirmed:true},600071).unwrap();
   assert_eq!(published_valuation["valuation_publication"],preview["valuation_preview"]["publication"]);
   let reread=send(&mut Runtime::default(),root,F::ValuationView{selection:valuation_selection},600072).unwrap();
   assert_eq!(reread["valuation_view"]["facts"].as_array().unwrap().len(),2);
   assert_eq!(reread["valuation_view"]["research"],actual["research_view"]["facts"]);
   let frozen:nanfeng_core::valuation::ValuationPublication=serde_json::from_value(published_valuation["valuation_publication"].clone()).unwrap();
   assert_eq!(reread["valuation_view"]["publication_fingerprints"][&frozen.id],fingerprint(&frozen));
   // JSON Value sorts map keys; hashing the IPC object is not the domain anchor.
   assert_ne!(fingerprint(&published_valuation["valuation_publication"]),fingerprint(&frozen));
   let observation:nanfeng_core::valuation::OpportunityObservation=serde_json::from_value(json!({
    "id":"f".repeat(32),"scope":scope,"valuation":{"id":published_valuation["valuation_publication"]["id"],"fingerprint":fingerprint(&serde_json::from_value::<nanfeng_core::valuation::ValuationPublication>(published_valuation["valuation_publication"].clone()).unwrap())},
    "recorded_ms":600073,"observed_ms":600072,"valid_until_ms":900000,"price":null,"currency":"USD","price_evidence":null,
    "thesis_health":"valid","evidence_quality":"complete","latest_financials_processed":true,"cooldown_elapsed":true,
    "order_budget":null,"investable_cash":null,"minimum_cash_reserve":null,"liquidity_capacity":null,"portfolio_value":null,"position_value":null,"concentration_value":null,"position_limit":null,"concentration_limit":null,
    "assessment_reason":"No price or private portfolio source; preserve unknown conditions","recorded_by":scope.owner
   })).unwrap();
   let prepare_observation=||F::ValuationObservationPrepare{observation:Box::new(observation.clone())};
   let observation_preview=send(&mut reopened,root,prepare_observation(),600074).unwrap();
   super::overview_contract::assert_preview_slots_survive_cross_security_read(&reopened,root,600074);
   assert_eq!(observation_preview["valuation_observation_preview"]["report"]["status"],"unknown");
   let token=observation_preview["valuation_observation_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut reopened,root,F::ValuationObservationFinish{token:"wrong".into(),publish:false,confirmed:false},600075).is_err());
   let cancelled=send(&mut reopened,root,F::ValuationObservationFinish{token:token.clone(),publish:false,confirmed:false},600075).unwrap();
   assert_eq!(cancelled["valuation_observation_cancelled_token"],token);
   let mut forged=observation.clone();forged.investable_cash=Some("100".parse().unwrap());
   assert!(send(&mut reopened,root,F::ValuationObservationPrepare{observation:Box::new(forged)},600076).is_err());
   let observation_preview=send(&mut reopened,root,prepare_observation(),600076).unwrap();
   let token=observation_preview["valuation_observation_preview"]["token"].as_str().unwrap().to_string();
   send(&mut reopened,root,F::ValuationObservationFinish{token,publish:true,confirmed:true},600077).unwrap();
   let read_observation=send(&mut Runtime::default(),root,F::ValuationView{selection:nanfeng_storage::identity_valuation::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone()}},600078).unwrap();
   assert_eq!(read_observation["valuation_view"]["reports"].as_array().unwrap().len(),1);
   assert_eq!(read_observation["valuation_view"]["reports"][0]["observation"],serde_json::to_value(&observation).unwrap());
   assert_eq!(read_observation["valuation_view"]["reports"][0]["status"],"unknown");
   // A separate quote archive cannot be substituted with the original growth report.
   let quote_bytes=b"SYNRESEARCH synthetic manual quote 9 USD at 600080";
   let quote_original=OriginalReport{id:"1a".repeat(16),scope:scope.clone(),canonical_source:SourceReference::Archive("isolated synthetic price source, not market data".into()),published_ms:600080,collected_ms:600081,document:quote_bytes.to_vec(),document_sha256:bytes_hash(quote_bytes),archive_extraction:None};
   let quote_evidence=ResearchEvidence{id:"1b".repeat(16),scope:scope.clone(),original_report_id:quote_original.id.clone(),source:quote_original.canonical_source.clone(),title:"Synthetic quote 9 USD at 600080".into(),author:"Contract".into(),published_ms:600080,collected_ms:600082,applicable_from_ms:600080,applicable_to_ms:Some(900000),locator:EvidenceLocator{label:"Exact price, currency and timestamp".into(),byte_start:0,byte_end:quote_bytes.len() as u32},archive_text_reference:None,document:quote_bytes.to_vec(),document_sha256:bytes_hash(quote_bytes),kind:EvidenceKind::PublicFact,extraction:ExtractionMethod::Manual,model:None,supersedes:None};
   send(&mut reopened,root,F::ResearchSave{fact:Box::new(ResearchFact::Original(quote_original)),authorized:true},600083).unwrap();
   send(&mut reopened,root,F::ResearchSave{fact:Box::new(ResearchFact::Evidence(quote_evidence.clone())),authorized:true},600083).unwrap();
   let mut priced=observation.clone();priced.id="1c".repeat(16);priced.price=Some("9".parse().unwrap());priced.price_evidence=Some(nanfeng_core::research::EvidenceAnchor{evidence_id:quote_evidence.id.clone(),fingerprint:fingerprint(&quote_evidence)});priced.observed_ms=600084;priced.recorded_ms=600085;
   let quote_preview=send(&mut reopened,root,F::ValuationObservationPrepare{observation:Box::new(priced.clone())},600085).unwrap();
   let gates=quote_preview["valuation_observation_preview"]["report"]["gates"].as_array().unwrap();
   for name in ["cash","liquidity","position","concentration"]{assert_eq!(gates.iter().find(|g|g["name"]==name).unwrap()["state"],"unknown");}
   assert_eq!(gates.iter().find(|g|g["name"]=="price").unwrap()["state"],"pass");
   assert_ne!(quote_preview["valuation_observation_preview"]["report"]["status"],"ready_for_review");
   let token=quote_preview["valuation_observation_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut reopened,root,F::ValuationObservationFinish{token:token.clone(),publish:true,confirmed:false},600086).is_err());
   send(&mut reopened,root,F::ValuationObservationFinish{token,publish:true,confirmed:true},600086).unwrap();
   let quote_read=send(&mut Runtime::default(),root,F::ValuationView{selection:nanfeng_storage::identity_valuation::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone()}},600087).unwrap();
   assert_eq!(quote_read["valuation_view"]["reports"].as_array().unwrap().len(),2);
   assert_eq!(quote_read["valuation_view"]["reports"][1]["observation"],serde_json::to_value(&priced).unwrap());
   let decision_draft:nanfeng_storage::research::decisions::Draft=serde_json::from_value(json!({
    "snapshot_policy":{"market_offset":0,"market_max_age":86400000,"fx_max_age":86400000},"parent":null,"account":"","catalog":scope.catalog,"instrument":scope.entity,"decision_ms":null,
    "research_ids":[thesis.id],"valuation_ids":[frozen.id],"opportunity_id":observation_preview["valuation_observation_preview"]["observation"]["id"],
    "body":{"currency":"USD","listing":"","listing_revision":0,"title":"Public human watch decision","stage":"decision","action":"watch","planned_price":null,"planned_quantity":null,"planned_amount":null,"target_weight":null,
    "missing_values":"No personal financial source; cash and positions remain unknown","reason":"Review new price evidence before any financial decision","assumptions":"Only synthetic public sources","risks":"Review and unknown gates remain","invalidation":"Synthetic thesis invalidation","alternatives":"Wait for evidence","opportunity_cost":"No automatic order","validation_ms":86400000,"validation_metric":"Review source validity","confidence":50,"revision_reason":"First explicit public decision","staged_purchase":null}
   })).unwrap();
   let make_decision=||F::TypedDecisionPrepare{draft:Box::new(decision_draft.clone())};
   let prepared=send(&mut reopened,root,make_decision(),600090).unwrap();
   super::overview_contract::assert_preview_slots_survive_cross_security_read(&reopened,root,600090);
   let token=prepared["typed_decision_preview"]["token"].as_str().unwrap().to_string();
   assert_eq!(prepared["typed_decision_preview"]["sources"]["financial"],Value::Null);
   assert_eq!(prepared["typed_decision_preview"]["sources"]["listing"],Value::Null);
   assert_eq!(prepared["typed_decision_preview"]["sources"]["opportunity"]["status"],"review");
   for gate in prepared["typed_decision_preview"]["sources"]["opportunity"]["gates"].as_array().unwrap().iter().filter(|g|matches!(g["name"].as_str(),Some("cash"|"liquidity"|"position"|"concentration"))){assert_eq!(gate["state"],"unknown");}
   assert!(send(&mut reopened,root,F::TypedDecisionFinish{token:"wrong".into(),publish:false,confirmed:false},600091).is_err());
   let cancelled=send(&mut reopened,root,F::TypedDecisionFinish{token:token.clone(),publish:false,confirmed:false},600092).unwrap();
   assert_eq!(cancelled["typed_decision_cancelled_token"],token);
   assert_eq!(send(&mut reopened,root,F::TypedDecisionView,600093).unwrap()["typed_decision_view"]["decisions"],json!([]));
   let mut private=decision_draft.clone();private.account="a".repeat(32);
   assert!(send(&mut reopened,root,F::TypedDecisionPrepare{draft:Box::new(private)},600094).is_err());
   let prepared=send(&mut reopened,root,make_decision(),600095).unwrap();
   let token=prepared["typed_decision_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut reopened,root,F::TypedDecisionFinish{token:token.clone(),publish:true,confirmed:false},600096).is_err());
   let saved=send(&mut reopened,root,F::TypedDecisionFinish{token:token.clone(),publish:true,confirmed:true},600097).unwrap();
   assert!(send(&mut reopened,root,F::TypedDecisionFinish{token,publish:true,confirmed:true},600098).is_err());
   assert_eq!(saved["typed_decision_frozen"]["draft"],prepared["typed_decision_preview"]["draft"]);
   assert_eq!(saved["typed_decision_frozen"]["sources"],prepared["typed_decision_preview"]["sources"]);
   let reread_decision=Runtime::default().dispatch(root,Request{namespace:"guest".into(),security:None,operation:F::TypedDecisionView},600099).unwrap();
   assert_eq!(reread_decision["typed_decision_view"]["decisions"],json!([saved["typed_decision_frozen"]]));
   let review_draft:nanfeng_storage::research::reviews::ordinary::Draft=serde_json::from_value(json!({"parent":null,"instrument":scope.entity,"decision_ids":[saved["typed_decision_frozen"]["id"]],"meeting":null,"body":{"title":"隔离公共复盘","original_judgment":"核对原观察判断","observed_result":"证据尚不完整","discipline_and_risks":"继续观察，不从涨跌倒推理由","alternative_explanation":"资料时间差","data_gaps":"无私人收益、仓位或执行来源","revision_reason":"本人首次复盘","actions":[{"id":"1".repeat(32),"text":"补齐原证据","due_ms":700000,"state":"planned","outcome":""}]}})).unwrap();
   let rp=send(&mut reopened,root,F::OrdinaryReviewPrepare{draft:Box::new(review_draft.clone())},600100).unwrap();
   let rt=rp["ordinary_review_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut reopened,root,F::OrdinaryReviewFinish{token:"wrong".into(),publish:false,confirmed:false},600101).is_err());
   assert_eq!(send(&mut reopened,root,F::OrdinaryReviewFinish{token:rt.clone(),publish:false,confirmed:false},600102).unwrap()["ordinary_review_cancelled_token"],rt);
   let rp=send(&mut reopened,root,F::OrdinaryReviewPrepare{draft:Box::new(review_draft)},600103).unwrap();
   let rt=rp["ordinary_review_preview"]["token"].as_str().unwrap().to_string();
   assert!(send(&mut reopened,root,F::OrdinaryReviewFinish{token:rt.clone(),publish:true,confirmed:false},600104).is_err());
   let rs=send(&mut reopened,root,F::OrdinaryReviewFinish{token:rt.clone(),publish:true,confirmed:true},600105).unwrap();
   assert!(send(&mut reopened,root,F::OrdinaryReviewFinish{token:rt,publish:true,confirmed:true},600106).is_err());
   let rv=Runtime::default().dispatch(root,Request{namespace:"guest".into(),security:None,operation:F::OrdinaryReviewView},600107).unwrap();
   assert_eq!(rv["ordinary_review_view"]["history"],json!([rs["ordinary_review_frozen"]]));
   assert_eq!(rs["ordinary_review_frozen"]["sources"]["decisions"][0],saved["typed_decision_frozen"]);
   assert!(send(&mut reopened,root,F::ExecutionLinkChoices{decision_id:saved["typed_decision_frozen"]["id"].as_str().unwrap().into()},600100).is_err());
   assert_eq!(send(&mut reopened,root,F::ResearchView{selection:selection.clone()},600100).unwrap()["research_view"]["facts"],quote_read["valuation_view"]["research"]);
       let from_decision=send(&mut reopened,root,F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::CreateFromDecision{decision_id:saved["typed_decision_frozen"]["id"].as_str().unwrap().into(),task_key:"decision/local-watch".into(),interval_ms:60000})},600100).unwrap();
    super::overview_contract::assert_preview_slots_survive_cross_security_read(&reopened,root,600100);
    assert_eq!(from_decision["watch_preview"]["report"]["job"]["source_decision"],saved["typed_decision_frozen"]["id"]);
    send(&mut reopened,root,F::WatchConfirm{token:from_decision["watch_preview"]["token"].as_str().unwrap().into(),publish:false,confirmed:false},600100).unwrap();
    // Original watch job facts: cancel preview, exact create receipt, bounded run and reopen.
    let create_watch=||F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::Create{valuation_id:published_valuation["valuation_publication"]["id"].as_str().unwrap().into(),opportunity_observation:Some(priced.id.clone()),task_key:"public/local-watch".into(),interval_ms:60000,utc_offset_minutes:0,budget:"0".parse().unwrap(),reservation:"0".parse().unwrap(),allow_evaluation:true})};
    let wp=send(&mut reopened,root,create_watch(),600100).unwrap();
    let wt=wp["watch_preview"]["token"].as_str().unwrap().to_string();
    assert!(send(&mut reopened,root,F::WatchConfirm{token:"wrong".into(),publish:false,confirmed:false},600100).is_err());
    let wc=send(&mut reopened,root,F::WatchConfirm{token:wt,publish:false,confirmed:false},600100).unwrap();
    assert!(wc["watch_cancelled_token"].is_string());
    assert_eq!(send(&mut reopened,root,F::WatchView,600100).unwrap()["watch_view"]["reports"],json!([]));
    let wp=send(&mut reopened,root,create_watch(),600100).unwrap();
    let wt=wp["watch_preview"]["token"].as_str().unwrap().to_string();let jid=wp["watch_preview"]["job_id"].as_str().unwrap().to_string();
    assert!(send(&mut reopened,root,F::WatchConfirm{token:wt.clone(),publish:true,confirmed:false},600100).is_err());
    send(&mut reopened,root,F::WatchConfirm{token:wt.clone(),publish:true,confirmed:true},600100).unwrap();
    assert!(send(&mut reopened,root,F::WatchConfirm{token:wt,publish:true,confirmed:true},600100).is_err());
    let wr=send(&mut reopened,root,F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::Open{job_id:jid.clone()})},600101).unwrap();
    assert_eq!(wr["watch_preview"]["report"]["runs"].as_array().unwrap().len(),1);
    let wt=wr["watch_preview"]["token"].as_str().unwrap().to_string();
    send(&mut reopened,root,F::WatchConfirm{token:wt,publish:true,confirmed:true},600102).unwrap();
    let watch_read=Runtime::default().dispatch(root,Request{namespace:"guest".into(),security:None,operation:F::WatchView},600103).unwrap();
    assert_eq!(watch_read["watch_view"]["reports"].as_array().unwrap().len(),1);
    assert_eq!(watch_read["watch_view"]["reports"][0]["runs"].as_array().unwrap().len(),1);
    assert!(send(&mut reopened,root,F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::Open{job_id:jid.clone()})},600104).is_err());
    let notice=watch_read["watch_view"]["reports"][0]["notifications"][0]["id"].as_str().unwrap().to_string();
    let handled=send(&mut reopened,root,F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::HandleNotification{job_id:jid.clone(),notification_id:notice,handling_kind:nanfeng_core::watch_jobs::NotificationHandlingKind::Acknowledge,snoozed_until_ms:None,reason:String::new()})},600104).unwrap();
    send(&mut reopened,root,F::WatchConfirm{token:handled["watch_preview"]["token"].as_str().unwrap().into(),publish:true,confirmed:true},600104).unwrap();
    let handled_read=send(&mut Runtime::default(),root,F::WatchView,600104).unwrap();
    assert_eq!(handled_read["watch_view"]["handling"].as_array().unwrap().len(),1);
    assert_eq!(handled_read["watch_view"]["reports"][0]["notifications"],watch_read["watch_view"]["reports"][0]["notifications"]);
    let cancel=send(&mut reopened,root,F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::Cancel{job_id:jid.clone(),reason:"Human stop public task".into()})},600105).unwrap();
    send(&mut reopened,root,F::WatchConfirm{token:cancel["watch_preview"]["token"].as_str().unwrap().into(),publish:true,confirmed:true},600106).unwrap();
    assert!(send(&mut reopened,root,F::WatchPrepare{command:Box::new(nanfeng_storage::identity_watch::Command::Open{job_id:jid})},660107).is_err());
    assert_eq!(send(&mut reopened,root,F::TypedDecisionView,600108).unwrap()["typed_decision_view"]["decisions"],reread_decision["typed_decision_view"]["decisions"]);
    if let Ok(output)=std::env::var("NANFENG_ORDINARY_WATCH_CONTRACT_OUTPUT"){std::fs::write(output,serde_json::to_vec(&json!({"boot":boot,"values":quote_read,"create":wp,"run":wr,"read":watch_read,"cancel":cancel,"handled":handled,"handled_read":handled_read,"final":send(&mut reopened,root,F::WatchView,660108).unwrap()})).unwrap()).unwrap();}
// Later arrival of an older public source must not recalculate a frozen decision.
   let mut late=quote_evidence.clone();late.id="1d".repeat(16);late.collected_ms=600094;late.locator.byte_start=1;late.title="Later-arriving historical synthetic quote evidence".into();
   send(&mut reopened,root,F::ResearchSave{fact:Box::new(ResearchFact::Evidence(late)),authorized:true},600101).unwrap();
   let after_late=send(&mut Runtime::default(),root,F::TypedDecisionView,600102).unwrap();
   assert_eq!(after_late["typed_decision_view"]["decisions"],reread_decision["typed_decision_view"]["decisions"]);
   if let Ok(output)=std::env::var("NANFENG_ORDINARY_DECISION_CONTRACT_OUTPUT") {
    std::fs::write(output,serde_json::to_vec(&json!({"boot":boot,"draft":decision_draft,"references":quote_read,"preview":prepared,"saved":saved,"reopened":reread_decision})).unwrap()).unwrap();
   }
   let mut incomplete=valuation.clone();incomplete.id="d".repeat(32);incomplete.valuation_id="e".repeat(32);incomplete.created_ms=600088;incomplete.per_share_scenarios.as_mut().unwrap()[0].value=None;
   let unknown=send(&mut reopened,root,F::ValuationCandidate{candidate:Box::new(incomplete.clone()),confirmed:true},600088).unwrap();
   assert_eq!(unknown["valuation_calculation"]["status"]["status"],"unknown");
   assert!(send(&mut reopened,root,F::ValuationPrepare{candidate_id:incomplete.id,reason:"Cannot freeze missing values".into()},600089).is_err());
   if let Ok(output)=std::env::var("NANFENG_ORDINARY_VALUATION_CONTRACT_OUTPUT") {
    std::fs::write(output,serde_json::to_vec(&json!({"boot":boot,"research":actual,"candidate":valuation,"calculated":calculated,"canceled":canceled,"preview":preview,"published":published_valuation,"reopened":reread})).unwrap()).unwrap();
   }
   let other=Store::open(root,"account:other",&security()).unwrap();let other_selection=nanfeng_storage::identity_research::Selection{catalog:other.scope.catalog.clone(),entity:other.scope.entity.clone(),..selection.clone()};
   assert!(other.view(&other_selection,300061).unwrap().facts.is_empty());
   assert!(other.view(&selection,300061).is_err());
   let list=reopened.dispatch(root,Request{namespace:"guest".into(),security:None,operation:F::Accounts},300061).unwrap();
   assert_eq!(list["ordinary_securities"].as_array().unwrap().len(),1);
   assert!(send(&mut reopened,root,F::SummaryHistory,300061).is_err());
   super::nonempty_recovery_contract::verify_complete_source(root, &security(), &selection);
   // A current public-chain receipt for the normal component test; isolated synthetic inputs only.
   if let Ok(output)=std::env::var("NANFENG_ORDINARY_RESEARCH_CONTRACT_OUTPUT") {
    std::fs::write(output,serde_json::to_vec(&json!({"boot":boot,"ready":ready,"preview":research_preview,"published":published,"reopened":actual})).unwrap()).unwrap();
   }
  }).unwrap().join().unwrap();
 }
}


#[cfg(test)]
#[path = "ordinary_financial_supplement_contract.rs"]
mod financial_supplement_contract;

#[cfg(test)]
#[path = "ordinary_sec_replay_contract.rs"]
mod sec_replay_contract;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AttributionRequest {
    namespace:String,
    security:Security,
    snapshot:Option<nanfeng_core::valuation_attribution::Snapshot>,
    query:Option<nanfeng_core::valuation_attribution::Query>,
    #[serde(default)]
    confirmed:bool,
}
impl Runtime {
    pub(crate) fn attribution(&self,parent:&Path,request:AttributionRequest,now:i64)->Result<Value,String>{
        let (root,readonly)=self.backup.source(parent,&request.namespace,true)?;
        let check=Store::open_readonly(&root,&request.namespace,&request.security)?;
        if !same_security(&check.security,&request.security){return Err("归因证券声明已变化".into())}
        drop(check);
        let mut store=if request.snapshot.is_some()&&!readonly {
            Store::open(&root,&request.namespace,&request.security)?
        }else{Store::open_readonly(&root,&request.namespace,&request.security)?};
        if let Some(mut snapshot)=request.snapshot {
            if readonly{return Err("恢复资料为只读".into())}
            snapshot.recorded_ms=now;
            store.attribution_save(&snapshot,request.confirmed,now)?;
        }
        let points=store.attribution_snapshots()?;
        let result=if let Some(query)=request.query{
            if query.known_ms>now{return Err("知识时点晚于当前时间".into())}
            Some(nanfeng_core::valuation_attribution::calculate(&points,&query)?)
        }else{None};
        Ok(json!({"snapshots":points,"result":result,"security":store.security}))
    }
}
#[tauri::command]
pub(crate) async fn ordinary_valuation_attribution(app:tauri::AppHandle,request:AttributionRequest)->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(move||{
        let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("ordinary-research");
        let state=app.state::<State>();
        let runtime=state.0.lock().map_err(|_|"普通研究会话不可用")?;
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_millis().try_into().map_err(|_|"系统时间超限")?;
        runtime.attribution(&root,request,now)
    }).await.map_err(|_|"归因读取中断")?
}
