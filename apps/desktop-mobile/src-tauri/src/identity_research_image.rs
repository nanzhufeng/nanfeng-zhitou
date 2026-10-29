//! Authorization before and after lock-free local recognition, exact ephemeral candidate.
use super::*;
use nanfeng_core::research::{ResearchScope,ArchiveExtraction,bytes_hash,valid_image_ocr};
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Scope { Research(ResearchScope), Account(nanfeng_storage::fund_account_originals::Scope) }
impl From<ResearchScope> for Scope { fn from(s:ResearchScope)->Self{Self::Research(s)} }
impl From<nanfeng_storage::fund_account_originals::Scope> for Scope { fn from(s:nanfeng_storage::fund_account_originals::Scope)->Self{Self::Account(s)} }
// Recognition runs without the identity lock. Unwinding must release only this
// job; a cancellation, identity change, or replacement job remains authoritative.
struct RecognitionJob<'a,K:KeyRepository> {state:&'a Mutex<Option<Runtime<K>>>,job:(String,Scope,String)}
impl<K:KeyRepository> Drop for RecognitionJob<'_,K> {
    fn drop(&mut self) {
        if let Ok(mut guard)=self.state.lock() {
            if let Some(runtime)=guard.as_mut() {
                if runtime.research_image_job.as_ref()==Some(&self.job) {runtime.research_image_job=None;}
            }
        }
    }
}
fn authorize<K:KeyRepository>(runtime:&mut Runtime<K>,key:&str,lease:&str,scope:&Scope)->Result<(),String>{
    if let Scope::Account(s)=scope {
        runtime.act(Request::Finance{key:key.into(),access_id:lease.into(),operation:Box::new(crate::ledger::Request::FundAccountOriginalScope{profile_id:s.profile_id.clone()})})?;
        if runtime.finance_workspace.is_some()||runtime.finance_result.as_ref().and_then(|r|r.fund_account_original_scope.as_ref())!=Some(s){return Err("OCR账户身份或当前配置不一致".into())}return Ok(())
    }
    let Scope::Research(scope)=scope else {unreachable!()};
    runtime.act(Request::Finance{key:key.into(),access_id:lease.into(),operation:Box::new(crate::ledger::Request::ResearchView {
        selection:nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()}
    })})?;
    if runtime.finance_workspace.is_some()||runtime.finance_result.as_ref().and_then(|r|r.research_view.as_ref()).is_none_or(|v|v.scope!=*scope){return Err("OCR研究身份或可写范围不一致".into())}Ok(())
}
pub(super) fn run<K:KeyRepository>(state:&Mutex<Option<Runtime<K>>>,key:String,lease:String,scope:impl Into<Scope>,document:Vec<u8>,language:String,
    recognize:impl FnOnce(&[u8],&str)->Result<ArchiveExtraction,String>)->Result<String,String>{
    let scope=scope.into();
    let job=(lease.clone(),scope.clone(),uuid::Uuid::new_v4().simple().to_string());
    {
        let mut guard=state.lock().map_err(|_|"OCR身份不可用")?;let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
        authorize(runtime,&key,&lease,&scope)?;
        if runtime.research_image_job.is_some(){return Err("当前OCR仍在进行，请等待或取消当前会话".into())}
        runtime.research_image_pending=None;runtime.research_image_job=Some(job.clone());
    }
    let _job_cleanup=RecognitionJob{state,job:job.clone()};
    let extracted=recognize(&document,&language);
    let mut guard=state.lock().map_err(|_|"OCR结果不可记录")?;let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
    if runtime.research_image_job.as_ref()!=Some(&job){return Err("OCR原会话或研究范围已变化；未回填".into())}
    runtime.research_image_job=None;
    authorize(runtime,&key,&lease,&scope)?;
    let mut x=extracted?;
    let valid=if let Some(scan)=&mut x.pdf_scan {
        scan.candidate_id=job.2.clone();
        for page in &mut scan.pages {if let Some(e)=&mut page.extraction{e.image_ocr.as_mut().ok_or("扫描页OCR元数据缺失")?.candidate_id=job.2.clone();}}
        !scan.reviewed&&scan.language==language&&nanfeng_core::research::valid_pdf_scan(&document,&x,false)
    }else{
        x.image_ocr.as_mut().ok_or("OCR图像元数据缺失")?.candidate_id=job.2.clone();
        x.image_ocr.as_ref().is_some_and(|i|!i.reviewed&&i.language==language)&&(valid_image_ocr(&document,&x,false)||nanfeng_core::research::valid_image_empty(&document,&x,false))
    };
    if !valid{return Err("OCR返回不完整或未知；未生成部分候选".into())}
    runtime.research_image_pending=Some((lease,scope,bytes_hash(&document),x));Ok(job.2)
}
pub(super) async fn scan_command(state:IdentityState,resources:std::path::PathBuf,key:String,lease:String,scope:Scope,document:Vec<u8>,language:String,processing:nanfeng_core::research::ImageProcessingOptions,automatic:bool,crop_pages:Option<Vec<nanfeng_core::research::PdfPageCrop>>,preview:bool,rectification_pages:Option<Vec<nanfeng_core::research::PdfPageRectification>>)->Result<String,String>{
    tauri::async_runtime::spawn_blocking(move||std::thread::scope(|thread_scope|{
        std::thread::Builder::new().name("research-pdf-scan".into()).stack_size(8*1024*1024)
            .spawn_scoped(thread_scope,move||run(&state.0,key,lease,scope,document,language,|raw,language|{
                let exe=std::env::current_exe().map_err(|_|"扫描工作程序不可用".to_string())?;
                let result=crate::research_pdf_scan::execute_specs(&resources,&exe,raw,language,processing.clone(),automatic,crop_pages,preview,rectification_pages)?;
                crate::research_pdf_scan::freeze(result,language.into(),processing)
            })).map_err(|_|"扫描工作线程无法启动".to_string())?.join().map_err(|_|"扫描结果未知".to_string())?
    })).await.map_err(|_|"扫描结果未知".to_string())?
}
pub(super) async fn command(state:IdentityState,key:String,lease:String,scope:Scope,document:Vec<u8>,language:String,processing:Option<nanfeng_core::research::ImageProcessingOptions>,automatic:bool,crop:Option<[u32;4]>,rectification:Option<nanfeng_core::research::ImageRectification>)->Result<String,String>{
    tauri::async_runtime::spawn_blocking(move||std::thread::scope(|thread_scope|{
        std::thread::Builder::new().name("research-image-ocr".into()).stack_size(8*1024*1024)
            .spawn_scoped(thread_scope,move||run(&state.0,key,lease,scope,document,language,|raw,language|{
                if let Some(s)=rectification {
                    if automatic||crop.is_some(){return Err("透视或增强须本人明确方向，不能混用旧裁切或自动方向".into())}
                    let processing=processing.as_ref().ok_or("透视或增强须完整方向与缩小选项")?;
                    return crate::research_image_rectification::execute(&std::env::current_exe().map_err(|_|"透视工作程序不可用".to_string())?,raw,language,processing,&s)
                }
                if let Some(crop)=crop {
                    if automatic{return Err("裁切版本须本人明确方向；不能混用旧四方向试读".into())}
                    let processing=processing.as_ref().ok_or("裁切须完整方向与缩小选项")?;
                    return crate::research_image_crop::execute(&std::env::current_exe().map_err(|_|"裁切工作程序不可用".to_string())?,raw,language,processing,crop)
                }
                if automatic {
                    if processing.as_ref().is_some_and(|p|p.rotation_quarters!=0){return Err("自动方向不得同时指定旋转".into())}
                    crate::research_orientation::execute(&std::env::current_exe().map_err(|_|"方向工作程序不可用".to_string())?,raw,language,processing.as_ref().map_or(1,|p|p.scale_divisor))
                }else{crate::research_image_crop::execute_plain(&std::env::current_exe().map_err(|_|"图像工作程序不可用".to_string())?,raw,language,processing.as_ref())}
            }))
            .map_err(|_|"OCR工作线程无法启动".to_string())?.join().map_err(|_|"OCR工作线程结果未知".to_string())?
    })).await.map_err(|_|"OCR结果未知".to_string())?
}

// Called only after the authenticated finance facade has checked the lease and workspace.
pub(super) fn account_operation<K:KeyRepository>(r:&mut Runtime<K>,op:&crate::ledger::Request,now:i64)->Result<bool,String>{
    use crate::ledger::Request as F;
    if matches!(op,F::FundConfigure{..}|F::FundAccountConfigure{..}) && (r.research_image_job.as_ref().is_some_and(|(_,s,_)|matches!(s,Scope::Account(_)))||r.research_image_pending.as_ref().is_some_and(|(_,s,_,_)|matches!(s,Scope::Account(_)))) {r.research_image_job=None;r.research_image_pending=None;}
    if let F::FundOriginalScope{profile_id,file_id}=op {
        let current=Scope::Research(r.finance.as_mut().ok_or("缺账本")?.fund_original_scope(profile_id,file_id)?);
        if r.research_image_job.as_ref().is_some_and(|(_,s,_)|s!=&current)||r.research_image_pending.as_ref().is_some_and(|(_,s,_,_)|s!=&current){r.research_image_job=None;r.research_image_pending=None;}
    }
    if let F::FundOriginalArchive{profile_id,file_id,original,..}=op {
        if needs_candidate(original.archive_extraction.as_ref()) {
            if r.finance.as_mut().ok_or("缺账本")?.fund_original_scope(profile_id,file_id)?!=original.scope{return Err("基金归属与OCR研究范围不匹配".into())}
            check_reviewed(r,&Scope::Research(original.scope.clone()),&original.document,&original.document_sha256,original.archive_extraction.as_ref())?;
        }
        return Ok(false)
    }
    if let F::FundAccountOriginalScope{profile_id}=op {
        let current=r.finance.as_mut().ok_or("缺账本")?.fund_account_original_scope(profile_id)?;
        let differs=|s:&Scope|s!=&Scope::Account(current.clone());
        if r.research_image_job.as_ref().is_some_and(|(_,s,_)|differs(s))||r.research_image_pending.as_ref().is_some_and(|(_,s,_,_)|differs(s)){r.research_image_job=None;r.research_image_pending=None;}
    }
    let (scope,candidate)=match op {
        F::FundAccountImageRead{scope,candidate_id}|F::FundAccountImageChoose{scope,candidate_id,..}|F::FundAccountPdfChoose{scope,candidate_id,..}=>(scope,Some(candidate_id)),
        F::FundAccountOriginalArchive{original,..} if needs_candidate(original.archive_extraction.as_ref())=>(&original.scope,None),
        F::FundAccountImageOcr{..}|F::FundAccountPdfScan{..}=>return Err("账户OCR必须经锁外授权用例执行".into()),
        _=>return Ok(false),
    };
    if r.finance_workspace.is_some()||r.research_image_job.is_some(){return Err("当前工作区不可读取或保存OCR候选".into())}
    if r.finance.as_mut().ok_or("缺账本")?.fund_account_original_scope(&scope.profile_id)?!=*scope {
        r.research_image_pending=None;return Err("OCR账户或配置版本已失效".into())
    }
    let (lease,pending_scope,hash,x)=r.research_image_pending.as_mut().ok_or("请重新识别当前账户原件")?;
    let token=x.pdf_scan.as_ref().map(|s|&s.candidate_id).or_else(||x.image_ocr.as_ref().map(|s|&s.candidate_id));
    if lease!=&r.access_id||pending_scope!=&Scope::Account(scope.clone())||candidate.is_some_and(|c|Some(c)!=token){return Err("OCR会话、账户范围或候选令牌已变化".into())}
    match op {
        F::FundAccountOriginalArchive{original,..}=>{
            let mut reviewed=x.clone();if let Some(s)=&mut reviewed.pdf_scan{s.reviewed=true}else{reviewed.image_ocr.as_mut().ok_or("OCR元数据缺失")?.reviewed=true}
            if hash!=&original.document_sha256||bytes_hash(&original.document)!=*hash||original.archive_extraction.as_ref()!=Some(&reviewed){return Err("账户OCR原字节或完整候选不匹配；未保存".into())}return Ok(false)
        },
        F::FundAccountImageChoose{rotation_quarters,..}=>*x=nanfeng_core::research::select_orientation(x,*rotation_quarters).ok_or("方向候选不完整")?,
        F::FundAccountPdfChoose{page_number,rotation_quarters,..}=>*x=nanfeng_core::research::select_pdf_orientation(x,*page_number,*rotation_quarters).ok_or("扫描页方向候选不完整")?,
        _=>{},
    }
    let x=x.clone();let mut response=r.current_finance_response(now)?;response.research_image_ocr=Some(x);r.finance_result=Some(Box::new(response));Ok(true)
}
pub(super) fn needs_candidate(x:Option<&ArchiveExtraction>)->bool{x.is_some_and(|x|matches!(x.format.as_str(),"png"|"jpeg")||x.image_ocr.is_some()||x.pdf_scan.is_some())}
fn check_reviewed<K:KeyRepository>(r:&Runtime<K>,scope:&Scope,raw:&[u8],hash:&str,x:Option<&ArchiveExtraction>)->Result<(),String>{
    if r.finance_workspace.is_some()||r.research_image_job.is_some(){return Err("当前工作区不可保存OCR候选".into())}
    let(lease,pending_scope,pending_hash,pending)=r.research_image_pending.as_ref().ok_or("请重新识别当前范围原件")?;
    let mut reviewed=pending.clone();if let Some(s)=&mut reviewed.pdf_scan{s.reviewed=true}else{reviewed.image_ocr.as_mut().ok_or("OCR元数据缺失")?.reviewed=true}
    if lease!=&r.access_id||scope!=pending_scope||hash!=pending_hash||bytes_hash(raw)!=hash||x!=Some(&reviewed){return Err("OCR会话、范围、原件或完整候选已变化；未保存".into())}Ok(())
}
