use nanfeng_core::{market_insights::{Draft, ReviewDraft, OriginalLinkDraft}, research::ResearchScope};
use nanfeng_storage::ordinary_market::Store;
use nanfeng_storage::ordinary_research::Security;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::Manager;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request { namespace: String, operation: Operation }
impl Request{
 pub(crate) fn namespace(&self)->&str{&self.namespace}
 pub(crate) fn is_read(&self)->bool{matches!(&self.operation,Operation::MarketInsightList{..})}
}
#[derive(Deserialize)]
#[serde(tag="action", rename_all="snake_case", deny_unknown_fields)]
enum Operation {
    MarketInsightList { #[serde(default)] security: Option<Security> },
    MarketInsightCreate { draft: Draft, confirmed: bool },
    MarketInsightReview { draft: ReviewDraft, confirmed: bool },
    MarketInsightLinkOriginal { draft: OriginalLinkDraft, security: Security, scope: ResearchScope, original_fingerprint: String, confirmed: bool },
}
#[derive(Default)]
pub(crate) struct State(std::sync::Mutex<()>);
pub(crate) fn dispatch(root: &std::path::Path, research_root: &std::path::Path, request: Request, now: i64) -> Result<Value,String> {
    let mut originals=None;
    match request.operation {
        Operation::MarketInsightList{security} => { if let Some(security)=security { originals=Some(Store::originals(research_root,&request.namespace,&security)?); } },
        Operation::MarketInsightCreate{draft,confirmed} => { Store::save(root,&request.namespace,draft,confirmed,now)?; },
        Operation::MarketInsightReview{draft,confirmed} => { Store::review(root,&request.namespace,draft,confirmed,now)?; },
        Operation::MarketInsightLinkOriginal{draft,security,scope,original_fingerprint,confirmed} => {
            let receipts=Store::originals(research_root,&request.namespace,&security)?;
            if !receipts.iter().any(|r|r.id==draft.original_id&&r.scope==scope&&r.fingerprint==original_fingerprint) { return Err("原文读取范围或指纹变化，请重新核对".into()); }
            Store::link_original(root,research_root,&request.namespace,draft,security,original_fingerprint,confirmed,now)?;
            originals=Some(receipts);
        },
    }
    let snapshot=Store::read_linked(root,research_root,&request.namespace)?;
    Ok(json!({"market_insights":snapshot.insights,"market_insight_reviews":snapshot.reviews,"market_insight_original_links":snapshot.original_links,"ordinary_originals":originals}))
}
#[tauri::command]
pub(crate) async fn ordinary_market_action(app:tauri::AppHandle,request:Request) -> Result<Value,String> {
    tauri::async_runtime::spawn_blocking(move || {
    let state=app.state::<State>();
    let research=app.state::<crate::ordinary_research::State>();
    let _guard=state.0.lock().map_err(|_|"普通观察会话不可用")?;
    let base=app.path().app_data_dir().map_err(|_|"普通观察目录不可用")?;
    let runtime=research.0.lock().map_err(|_|"普通来源会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?
        .as_millis().try_into().map_err(|_|"系统时间超限")?;
    let result=runtime.market(&base,request,now);
    result
    }).await.map_err(|_|"普通观察任务中断，请重新读取状态")?
}
