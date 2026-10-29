use super::*;
use nanfeng_core::{fund_orders::FundOrderKind,fund_platforms::FundPlatform,research::{SourceReference,bytes_hash}};
use nanfeng_storage::{ledger_workflow::{Ledger,Input},identity_fund_orders::{Draft as OrderDraft,Preview as OrderPreview},financial_summary as s,fund_account_originals::Original,fund_distribution_entitlements::Draft};

#[test]
fn independent_actual_cost_review_chain_preserves_historical_knowledge(){
    actual_cost_chain(false)
}
#[test]
fn independent_cross_endpoint_distribution_factor_gold(){actual_cost_chain(true)}
fn actual_cost_chain(verify_factors:bool){
    actual_cost_chain_mode(verify_factors,false)
}
#[test]
fn independent_repeated_cost_events_reversal_correction_preserve_cutoffs(){
    actual_cost_chain_mode(false,true)
}
#[test]
fn independent_repeated_cost_event_factor_v7_gold(){actual_cost_chain_mode(true,true)}
fn actual_cost_chain_mode(verify_factors:bool,repeated:bool){
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"synthetic",&session(&p)).unwrap();let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let a=l.preview_mapped(Input::Account{label:"actual costs cash".into(),opening:d("1000"),opening_ms:10,evidence:"synthetic unchanged cash".into()},100,Some("USD".into()),None).unwrap();let cash=l.confirm(&a.token,101).unwrap().result.account.id;
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"actual costs fund".into(),true,"synthetic permission".into(),true,102).unwrap();
    let statement=|shares:&str,nav:&str,at:i64|serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"COSTCHAIN001","currency":"USD","scope":"single_fund_position","shares":shares,"nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("100","2",150),true,170).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    let o=l.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.id.clone(),kind:FundOrderKind::OpeningPosition,currency:"USD".into(),amount:Some(d("200")),shares:Some(d("100")),order_ms:150,estimate:None,estimate_ms:None,reason:"opening".into()},172).unwrap();
    let id=match &o{OrderPreview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&o,true,173).unwrap();
    let cf=l.archive_fund_confirmation(&id,"opening-confirmation.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"100","value":"200","nav":"2","confirmation_ms":150,"nav_ms":150,"disclosure_ms":150,"status":"confirmed"})).unwrap(),true,174).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,175).unwrap();l.finish_fund_order_preview(&cp,true,176).unwrap();
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"cost lifecycle".into(),cash_accounts:vec![cash],groups:vec![group.id.clone()],reason:"exact scope".into()},180).unwrap();let scope=l.finish_fund_portfolio_scope(&sp,true,181).unwrap().unwrap();
    let query=|at,known|s::Query{currency:"USD".into(),at_ms:at,known_ms:known,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:s::ValuationPolicy::FundEntitlementsV4,fund_scope:Some(s::FundScopeQuery{id:scope.id.clone(),nav_max_age_ms:1000})};
    let mut oldq=query(200,200);oldq.valuation_policy=s::ValuationPolicy::FundAssetsV3;let old=l.reporting_summary(&oldq).unwrap();let old=l.freeze_summary(&oldq,&old.fingerprint,200).unwrap();let oldbytes=serde_json::to_vec(&old).unwrap();
    let original_scope=l.fund_account_original_scope(&fp.id).unwrap();
    let raw=|version,previous:Option<&str>,fee:&str,tax:&str|{
        let mut wire=serde_json::json!({"version":version,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"rights":{"distribution_ref":"actual-chain-225","currency":"USD","amount":"28","effective_ms":"225","fee":fee,"tax":tax,"source":"independent actual cost source"}});
        if let Some(id)=previous{wire["supersedes_original_id"]=serde_json::json!(id)}
        if fee!="0"{wire["rights"]["fee_effective_ms"]=serde_json::json!("230")}
        if tax!="0"{wire["rights"]["tax_effective_ms"]=serde_json::json!("240")}
        serde_json::to_vec(&wire).unwrap()
    };
    let publish=|l:&mut Ledger<TestKeys>,n,version,previous:Option<&str>,fee,tax,published,known|{
        let document=raw(version,previous,fee,tax);let original=Original{id:format!("{n:032x}"),scope:original_scope.clone(),canonical_source:SourceReference::Archive(format!("actual-cost-{n}.json")),published_ms:published,collected_ms:known,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        l.archive_fund_account_original(&fp.id,&original,true,known).unwrap();
        let preview=l.prepare_fund_distribution_entitlement(Draft{statement_id:f.id.clone(),original_id:original.id.clone(),original_sha256:original.document_sha256,reason:"explicit actual source review".into()},known).expect("legitimate independently disclosed cost revision must prepare");
        l.confirm_fund_distribution_entitlement(&preview,true,known).unwrap();original.id
    };
    let first=publish(&mut l,101,1,None,"0","0",225,225);
    let initial=l.reporting_summary(&query(225,225)).unwrap();assert_eq!(initial.total,Some(d("1228")),"independent gross entitlement with no future confirmation");
    let initial=l.freeze_summary(&initial.query,&initial.fingerprint,226).unwrap();let initialbytes=serde_json::to_vec(&initial).unwrap();
    let second=publish(&mut l,102,2,Some(&first),"1","0",230,235);
    let afterfee=l.reporting_summary(&query(235,235)).unwrap();assert_eq!(afterfee.total,Some(d("1227")));
    let fee=l.freeze_summary(&afterfee.query,&afterfee.fingerprint,236).unwrap();let feebytes=serde_json::to_vec(&fee).unwrap();
    if repeated {
        // v3 carries an append-only complete cost-event ledger. The initial legacy
        // fee is explicitly anchored to its first original, never silently re-dated.
        let mut events=vec![serde_json::json!({"event_id":format!("{second}:fee"),"kind":"fee","amount":"1","effective_ms":"230"})];
        let mut previous=second.clone();
        for(n,event,total_fee,total_tax,fee_date,tax_date,published,known,gold)in[
            (301,serde_json::json!({"event_id":"bank-fee-second","kind":"fee","amount":"2","effective_ms":"238"}),"3","0","238",None,238,239,"1225"),
            (302,serde_json::json!({"event_id":"bank-tax-first","kind":"tax","amount":"2","effective_ms":"240"}),"3","2","238",Some("240"),240,241,"1223"),
            (303,serde_json::json!({"event_id":"bank-fee-reversal","kind":"fee","amount":"2","effective_ms":"246","reverses":"bank-fee-second"}),"1","2","246",Some("240"),246,247,"1225"),
            (304,serde_json::json!({"event_id":"bank-fee-corrected","kind":"fee","amount":"1.5","effective_ms":"248"}),"2.5","2","248",Some("240"),248,249,"1223.5"),
        ] {
            events.push(event);
            let mut body=serde_json::json!({"version":3,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"supersedes_original_id":previous,"cost_events":events,"rights":{"distribution_ref":"actual-chain-225","currency":"USD","amount":"28","effective_ms":"225","fee":total_fee,"tax":total_tax,"fee_effective_ms":fee_date,"source":"independent bank cost ledger; immutable events"}});
            if let Some(at)=tax_date{body["rights"]["tax_effective_ms"]=serde_json::json!(at)}
            let document=serde_json::to_vec(&body).unwrap();
            let original=Original{id:format!("{n:032x}"),scope:original_scope.clone(),canonical_source:SourceReference::Archive(format!("repeated-cost-{n}.json")),published_ms:published,collected_ms:known,document_sha256:bytes_hash(&document),document,archive_extraction:None};
            l.archive_fund_account_original(&fp.id,&original,true,known).unwrap();
            let candidate=l.prepare_fund_distribution_entitlement(Draft{statement_id:f.id.clone(),original_id:original.id.clone(),original_sha256:original.document_sha256,reason:"human reviewed each independent actual cost and reversal".into()},known).expect("legitimate repeat fee/reversal ledger must prepare");
            let receipt=l.confirm_fund_distribution_entitlement(&candidate,true,known).unwrap();
            assert_eq!(l.confirm_fund_distribution_entitlement(&candidate,true,known).unwrap(),receipt,"same command is idempotent");
            assert_eq!(l.reporting_summary(&query(known,known)).unwrap().total,Some(d(gold)));
            previous=original.id;
        }
        for(at,known,gold)in[(225,249,"1228"),(235,249,"1227"),(239,249,"1225"),(241,249,"1223"),(247,249,"1225"),(249,249,"1223.5"),(239,239,"1225")] {
            assert_eq!(l.reporting_summary(&query(at,known)).unwrap().total,Some(d(gold)),"each actual event retains its own date; later reversal cannot erase an old cutoff");
        }
        assert_eq!(l.fund_distribution_entitlement_history().unwrap().len(),6);
        let mut repeated_frozen=vec![];
        if verify_factors {
            for(from,to,gold,div,fee,tax)in[(200,249,"23.5","28","-2.5","-2"),(235,249,"-3.5","0","-1.5","-2"),(239,247,"0","0","2","-2"),(241,247,"2","0","2","0"),(247,249,"-1.5","0","-1.5","0")] {
                let draft=nanfeng_storage::portfolio_returns::scoped::Draft{query:nanfeng_storage::portfolio_returns::scoped::Query{summary:query(to,249),from_ms:from},choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"independent repeated event endpoint gold".into()};
                let preview=l.prepare_portfolio_return(draft,250).unwrap();assert_eq!(preview.report.result.money_pnl,Some(d(gold)),"independent PNL before attribution");
                let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.user_id.clone(),scope_id:scope.id.clone(),source_fingerprint:preview.report.sources.fingerprint.clone(),from_ms:from,to_ms:to,known_ms:249,declared_ms:251,complete_period_declared:true,source_refs:preview.period_source_refs.clone().unwrap(),evidence:"each original debit and reversal at its actual date".into()};
                let frozen=l.finish_portfolio_return_with_period_coverage(&preview,true,Some(coverage),251).unwrap().unwrap();
                let factors=l.portfolio_return_contribution(&frozen.id).unwrap().mixed_fund_factors.unwrap();
                assert_eq!(factors.version,"frozen-fund-cash-factors-v7");assert_eq!(factors.issue,None);
                assert_eq!(factors.nav_change,Some(d("0")));assert_eq!(factors.dividend,Some(d(div)));assert_eq!(factors.fee,Some(d(fee)));assert_eq!(factors.tax,Some(d(tax)));assert_eq!(factors.fx_change,Some(d("0")));assert_eq!(factors.total,Some(d(gold)));
                repeated_frozen.push((frozen.id.clone(),serde_json::to_vec(&frozen).unwrap(),serde_json::to_vec(&factors).unwrap()));
            }
            let backup=l.backup_finance(&root.path().join("repeat-backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();let recovery_parent=root.path().join("repeat-recovered");
            let(recovery,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_parent,&grant,&package,&code,300).unwrap();let(mut readonly,workspace)=recovery.confirm(&rp.token,&grant,keys.clone(),301).unwrap();
            for(id,bytes,factors)in &repeated_frozen{assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_by_id(id).unwrap()).unwrap(),bytes);assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_contribution(id).unwrap().mixed_fund_factors.unwrap()).unwrap(),factors);}
            drop(readonly);let mut readonly=nanfeng_storage::financial_recovery::open(&recovery_parent,&workspace.id,&grant,keys.clone(),310).unwrap();
            for(id,bytes,factors)in &repeated_frozen{assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_by_id(id).unwrap()).unwrap(),bytes);assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_contribution(id).unwrap().mixed_fund_factors.unwrap()).unwrap(),factors);}
        }
        drop(l);let mut reopened=Ledger::open_identity(&parent,keys,&grant).unwrap();
        assert_eq!(serde_json::to_vec(&reopened.summary_by_id(&old.id).unwrap()).unwrap(),oldbytes);
        assert_eq!(serde_json::to_vec(&reopened.summary_by_id(&initial.id).unwrap()).unwrap(),initialbytes);
        assert_eq!(serde_json::to_vec(&reopened.summary_by_id(&fee.id).unwrap()).unwrap(),feebytes);
        assert_eq!(reopened.reporting_summary(&query(249,249)).unwrap().total,Some(d("1223.5")));
        for(id,bytes,factors)in &repeated_frozen{assert_eq!(&serde_json::to_vec(&reopened.portfolio_return_by_id(id).unwrap()).unwrap(),bytes);assert_eq!(&serde_json::to_vec(&reopened.portfolio_return_contribution(id).unwrap().mixed_fund_factors.unwrap()).unwrap(),factors);}
        return;
    }
    publish(&mut l,103,2,Some(&second),"1","2",240,245);
    for(at,known,gold)in[(225,225,"1228"),(235,235,"1227"),(245,245,"1225"),(225,245,"1228"),(235,245,"1227")] {
        assert_eq!(l.reporting_summary(&query(at,known)).unwrap().total,Some(d(gold)),"business and knowledge cutoffs independently preserve actual costs");
    }
    let current=l.reporting_summary(&query(245,245)).unwrap();let current=l.freeze_summary(&current.query,&current.fingerprint,246).unwrap();let currentbytes=serde_json::to_vec(&current).unwrap();
    assert_eq!(l.fund_distribution_entitlement_history().unwrap().len(),3);
    // All rejected revisions are independent immutable originals; none changes the published chain.
    for(n,parent,fee,tax)in[(104,first.as_str(),"0","2"),(105,second.as_str(),"2","2"),(106,"000000000000000000000000000000ff","1","2")] {
        let document=raw(2,Some(parent),fee,tax);let original=Original{id:format!("{n:032x}"),scope:original_scope.clone(),canonical_source:SourceReference::Archive(format!("rejected-cost-{n}.json")),published_ms:247,collected_ms:247,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        l.archive_fund_account_original(&fp.id,&original,true,247).unwrap();
        let candidate=l.prepare_fund_distribution_entitlement(Draft{statement_id:f.id.clone(),original_id:original.id,original_sha256:original.document_sha256,reason:"explicit rejected revision".into()},248).unwrap();assert!(l.confirm_fund_distribution_entitlement(&candidate,true,249).is_err());
    }
    let o=l.prepare_fund_order(OrderDraft{distribution_ref:Some("actual-chain-225".into()),corrects:None,statement_id:f.id.clone(),kind:FundOrderKind::ReinvestDividend,currency:"USD".into(),amount:Some(d("25")),shares:None,order_ms:250,estimate:None,estimate_ms:None,reason:"actual final net consumption".into()},260).unwrap();
    let id=match &o{OrderPreview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&o,true,261).unwrap();
    let wire=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"10","value":"25","nav":"2.5","confirmation_ms":250,"nav_ms":250,"disclosure_ms":250,"status":"confirmed","distribution_ref":"actual-chain-225","distribution_rights":{"distribution_ref":"actual-chain-225","currency":"USD","amount":"28","effective_ms":225,"fee":"1","tax":"2","fee_effective_ms":230,"tax_effective_ms":240,"source":"actual confirmation repeats final reviewed independent economics"}})).unwrap();
    let cf=l.archive_fund_confirmation(&id,"actual-final-confirmation.json".into(),wire,true,262).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,263).unwrap();l.finish_fund_order_preview(&cp,true,264).unwrap();
    let closing=l.archive_fund(&fp.id,"closing.json".into(),statement("110","2.5",250),true,266).unwrap();l.confirm_fund(&closing.id,&closing.raw_sha256,true,267).unwrap();
    let closed=l.reporting_summary(&query(250,280)).unwrap();assert_eq!(closed.total,Some(d("1275")));assert_eq!(closed.fund_portfolio.as_ref().unwrap().rows[0].pending_distribution.as_ref().unwrap().consumed,vec![id]);
    assert_eq!(l.reporting_summary(&query(245,280)).unwrap().total,Some(d("1225")),"future confirmation must not consume earlier pending assets");
    let mut return_gold=vec![];
    for(from,to,gold)in[(200,245,"25"),(225,250,"47"),(235,250,"48"),(245,250,"50"),(200,250,"75")] {
        let draft=nanfeng_storage::portfolio_returns::scoped::Draft{query:nanfeng_storage::portfolio_returns::scoped::Query{summary:query(to,280),from_ms:from},choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"independent actual cost endpoint PNL".into()};
        let preview=l.prepare_portfolio_return(draft,281).unwrap();assert_eq!(preview.report.result.money_pnl,Some(d(gold)));assert!(preview.report.sources.flows.is_empty());
        if verify_factors {
            let sources=&preview.report.sources;let mut refs=std::collections::BTreeSet::from([sources.opening.fingerprint.clone(),sources.closing.fingerprint.clone()]);
            for side in [&sources.opening,&sources.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
            for publication in l.fund_distribution_entitlement_history().unwrap(){refs.insert(format!("distribution-original:{}:{}",publication.original_id,publication.original_sha256));refs.insert(format!("distribution-publication:{}",publication.receipt_id));}
            let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.user_id.clone(),scope_id:scope.id.clone(),source_fingerprint:sources.fingerprint.clone(),from_ms:from,to_ms:to,known_ms:280,declared_ms:282,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"independent exact pending gross/actual costs/internal consumption interval".into()};
            let mut missing=coverage.clone();missing.source_refs.retain(|r|!r.starts_with("distribution-"));
            assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,Some(missing),282).is_err(),"v4 independent valuation must reject omitted distribution coverage instead of selecting old factors");
            let frozen=l.finish_portfolio_return_with_period_coverage(&preview,true,Some(coverage),282).unwrap().unwrap();
            let factors=l.portfolio_return_contribution(&frozen.id).unwrap().mixed_fund_factors.unwrap();
            let (nav,div,fee,tax)=match from{200 if to==245=>("0","28","-1","-2"),200=>("50","28","-1","-2"),225=>("50","0","-1","-2"),235=>("50","0","0","-2"),245=>("50","0","0","0"),_=>unreachable!()};
            assert_eq!(factors.nav_change,Some(d(nav)),"independent endpoint PNL exists before factor gold");assert_eq!(factors.dividend,Some(d(div)));assert_eq!(factors.fee,Some(d(fee)));assert_eq!(factors.tax,Some(d(tax)));assert_eq!(factors.fx_change,Some(d("0")));assert_eq!(factors.total,Some(d(gold)));assert!(factors.issue.is_none());
            assert_eq!(factors.version,"frozen-fund-cash-factors-v6");
            if from==200 {
                for mutation in 0..12 {
                    let mut changed=factors.clone();let input=changed.items.iter_mut().find_map(|i|i.distribution.as_mut()).unwrap();
                    match mutation{
                        0=>input.identity.owner="22222222222222222222222222222222".into(),
                        1=>input.originals[0].document[0]=b' ',
                        2=>input.originals[0].publication.original_sha256="0".repeat(64),
                        3=>input.originals[1].publication.supersedes_original_id=Some("f".repeat(32)),
                        4=>input.originals[0].publication.known_ms=281,
                        5=>input.closing_end+=1,
                        6=>input.events[0].amount=d("29"),
                        7=>input.events[0].at_ms+=1,
                        8=>input.events[0].conversion.request.owner="22222222222222222222222222222222".into(),
                        9=>{input.events.pop();},
                        10=>{if input.consumptions.is_empty(){input.opening_end=-1}else{input.consumptions[0].shares=d("11")}},
                        _=>{if input.consumptions.is_empty(){input.originals.remove(0);}else{input.consumptions[0].source="{}".into()}},
                    }
                    let rejected=nanfeng_core::mixed_fund_factors::calculate(changed,Some(d(gold)),None);
                    assert!(rejected.issue.is_some(),"mutation {mutation}");assert!(rejected.nav_change.is_none()&&rejected.fx_change.is_none()&&rejected.dividend.is_none()&&rejected.fee.is_none()&&rejected.tax.is_none()&&rejected.total.is_none());
                    assert!(rejected.items.iter().all(|i|i.nav_change.is_none()&&i.fx_change.is_none()&&i.dividend.is_none()&&i.fee.is_none()&&i.tax.is_none()&&i.total.is_none()));
                }
            }
            return_gold.push((frozen.id.clone(),serde_json::to_vec(&frozen).unwrap(),serde_json::to_vec(&factors).unwrap()));
        }
    }
    let history=serde_json::to_vec(&l.summary_history().unwrap()).unwrap();
    let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();
    let recovery_parent=root.path().join("recovered");let (recovery,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_parent,&grant,&package,&code,300).unwrap();let(mut readonly,workspace)=recovery.confirm(&rp.token,&grant,keys.clone(),301).unwrap();
    for(saved,bytes)in[(&old,&oldbytes),(&initial,&initialbytes),(&fee,&feebytes),(&current,&currentbytes)]{assert_eq!(&serde_json::to_vec(&readonly.summary_by_id(&saved.id).unwrap()).unwrap(),bytes)}
    assert_eq!(serde_json::to_vec(&readonly.summary_history().unwrap()).unwrap(),history);
    for(id,bytes,factors)in &return_gold{assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_by_id(id).unwrap()).unwrap(),bytes);assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_contribution(id).unwrap().mixed_fund_factors.unwrap()).unwrap(),factors);}
    drop(readonly);let mut readonly=nanfeng_storage::financial_recovery::open(&recovery_parent,&workspace.id,&grant,keys.clone(),310).unwrap();assert_eq!(serde_json::to_vec(&readonly.summary_history().unwrap()).unwrap(),history);
    for(id,bytes,factors)in &return_gold{assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_by_id(id).unwrap()).unwrap(),bytes);assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_contribution(id).unwrap().mixed_fund_factors.unwrap()).unwrap(),factors);}
    drop(l);let mut l=Ledger::open_identity(&parent,keys,&grant).unwrap();
    for(saved,bytes)in[(&old,&oldbytes),(&initial,&initialbytes),(&fee,&feebytes),(&current,&currentbytes)]{assert_eq!(&serde_json::to_vec(&l.summary_by_id(&saved.id).unwrap()).unwrap(),bytes)}
    assert_eq!(serde_json::to_vec(&l.summary_history().unwrap()).unwrap(),history);
    for(id,bytes,factors)in &return_gold{assert_eq!(&serde_json::to_vec(&l.portfolio_return_by_id(id).unwrap()).unwrap(),bytes);assert_eq!(&serde_json::to_vec(&l.portfolio_return_contribution(id).unwrap().mixed_fund_factors.unwrap()).unwrap(),factors);}
}

#[test]
fn independent_pending_distribution_endpoint_net_assets_before_confirmation(){
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"synthetic",&session(&p)).unwrap();let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let a=l.preview_mapped(Input::Account{label:"independent rights cash".into(),opening:d("1000"),opening_ms:10,evidence:"synthetic unchanged cash".into()},100,Some("USD".into()),None).unwrap();let cash=l.confirm(&a.token,101).unwrap().result.account.id;
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"independent rights fund".into(),true,"synthetic local permission".into(),true,102).unwrap();
    let statement=|shares:&str,nav:&str,at:i64|serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"PENDINGRIGHT001","currency":"USD","scope":"single_fund_position","shares":shares,"nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("100","2",150),true,170).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    let o=l.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.id.clone(),kind:FundOrderKind::OpeningPosition,currency:"USD".into(),amount:Some(d("200")),shares:Some(d("100")),order_ms:150,estimate:None,estimate_ms:None,reason:"independent opening".into()},172).unwrap();
    let id=match &o{OrderPreview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&o,true,173).unwrap();
    let wire=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"100","value":"200","nav":"2","confirmation_ms":150,"nav_ms":150,"disclosure_ms":150,"status":"confirmed"})).unwrap();
    let cf=l.archive_fund_confirmation(&id,"opening-confirmation.json".into(),wire,true,174).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,175).unwrap();l.finish_fund_order_preview(&cp,true,176).unwrap();
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"independent rights scope".into(),cash_accounts:vec![cash],groups:vec![group.id.clone()],reason:"cash and exact fund".into()},180).unwrap();let scope=l.finish_fund_portfolio_scope(&sp,true,181).unwrap().unwrap();
    let query=|policy,at,known|s::Query{currency:"USD".into(),at_ms:at,known_ms:known,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:policy,fund_scope:Some(s::FundScopeQuery{id:scope.id.clone(),nav_max_age_ms:1000})};
    let oldq=query(s::ValuationPolicy::FundAssetsV3,220,220);let old=l.reporting_summary(&oldq).unwrap();assert_eq!(old.total,Some(d("1200")));
    let old=l.freeze_summary(&oldq,&old.fingerprint,220).unwrap();let oldbytes=serde_json::to_vec(&old).unwrap();
    let document=serde_json::to_vec(&serde_json::json!({"version":1,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"rights":{"distribution_ref":"separate-rights-225","currency":"USD","amount":"25","effective_ms":"225","fee":"0","tax":"0","source":"independent actual entitlement original; not future confirmation"}})).unwrap();
    let original=Original{id:"00000000000000000000000000000097".into(),scope:l.fund_account_original_scope(&fp.id).unwrap(),canonical_source:SourceReference::Archive("distribution-rights.json".into()),published_ms:225,collected_ms:226,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    l.archive_fund_account_original(&fp.id,&original,true,226).unwrap();
    let draft=Draft{statement_id:f.id,original_id:original.id,original_sha256:original.document_sha256,reason:"person reviewed exact independent entitlement".into()};
    assert!(l.prepare_fund_distribution_entitlement(draft.clone(),224).is_err());
    let preview=l.prepare_fund_distribution_entitlement(draft,227).unwrap();assert!(l.confirm_fund_distribution_entitlement(&preview,false,228).is_err());
    let receipt=l.confirm_fund_distribution_entitlement(&preview,true,228).unwrap();assert_eq!(l.confirm_fund_distribution_entitlement(&preview,true,228).unwrap(),receipt);
    assert_eq!(l.fund_distribution_entitlement_history().unwrap().len(),1);
    assert_eq!(l.reporting_summary(&query(s::ValuationPolicy::FundAssetsV3,230,240)).unwrap().total,Some(d("1200")));
    assert_eq!(serde_json::to_vec(&l.summary_by_id(&old.id).unwrap()).unwrap(),oldbytes);
    let before=l.reporting_summary(&query(s::ValuationPolicy::FundEntitlementsV4,224,240)).unwrap();assert_eq!(before.total,Some(d("1200")));
    let unknown=l.reporting_summary(&query(s::ValuationPolicy::FundEntitlementsV4,227,227)).unwrap();assert_eq!(unknown.total,Some(d("1200")));
    // Independent gold: cash 1000 + 100 units * NAV2 + actual unconsumed rights25.
    // No reinvestment request or confirmation exists, so future units cannot explain this value.
    let pending=l.reporting_summary(&query(s::ValuationPolicy::FundEntitlementsV4,230,240)).unwrap();
    assert_eq!(pending.total,Some(d("1225")),"independent pending entitlement must enter endpoint net assets");
    assert_eq!(pending.fund_portfolio.as_ref().unwrap().rows[0].pending_distribution.as_ref().unwrap().amount,d("25"));
    for(n,amount,now)in[(98,"25",229),(99,"26",232)] {
        let mut original=receipt.preview.original.clone();original.id=format!("{n:032x}");original.collected_ms=now;
        let mut raw:serde_json::Value=serde_json::from_slice(&original.document).unwrap();raw["rights"]["source"]=serde_json::json!("another independent original description");raw["rights"]["amount"]=serde_json::json!(amount);
        original.document=serde_json::to_vec(&raw).unwrap();original.document_sha256=bytes_hash(&original.document);
        l.archive_fund_account_original(&fp.id,&original,true,now).unwrap();
        let p=l.prepare_fund_distribution_entitlement(Draft{statement_id:preview.draft.statement_id.clone(),original_id:original.id,original_sha256:original.document_sha256,reason:"explicit independent duplicate source review".into()},now+1).unwrap();
        if n==98{l.confirm_fund_distribution_entitlement(&p,true,now+2).unwrap();}else{assert!(l.confirm_fund_distribution_entitlement(&p,true,now+2).is_err());}
    }
    let pending=l.reporting_summary(&query(s::ValuationPolicy::FundEntitlementsV4,230,240)).unwrap();assert_eq!(pending.total,Some(d("1225")));
    let rights=pending.fund_portfolio.as_ref().unwrap().rows[0].pending_distribution.as_ref().unwrap();assert_eq!(rights.pending.len(),1);assert_eq!(rights.pending[0].supporting_publications.len(),2);
    let frozen=l.freeze_summary(&pending.query,&pending.fingerprint,241).unwrap();let frozenbytes=serde_json::to_vec(&frozen).unwrap();
    let mut latewire:serde_json::Value=serde_json::from_slice(&statement("100","2",150)).unwrap();latewire["source"]=serde_json::json!("distinct actual late-confirmed identity source");
    let late=l.archive_fund(&fp.id,"late-anchor.json".into(),serde_json::to_vec(&latewire).unwrap(),true,242).unwrap();assert_eq!(late.received_ms,242);let latereceipt=l.confirm_fund(&late.id,&late.raw_sha256,true,243).unwrap();assert_eq!(latereceipt.confirmed_ms,243);
    let mut too_early=preview.draft.clone();too_early.statement_id=late.id;
    assert!(l.prepare_fund_distribution_entitlement(too_early,240).is_err(),"future actual statement confirmation cannot provide an earlier identity anchor");
    let o=l.prepare_fund_order(OrderDraft{distribution_ref:Some("separate-rights-225".into()),corrects:None,statement_id:preview.draft.statement_id.clone(),kind:FundOrderKind::ReinvestDividend,currency:"USD".into(),amount:Some(d("25")),shares:None,order_ms:250,estimate:None,estimate_ms:None,reason:"actual later reinvestment".into()},260).unwrap();
    let id=match &o{OrderPreview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&o,true,261).unwrap();
    let wire=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"10","value":"25","nav":"2.5","confirmation_ms":250,"nav_ms":250,"disclosure_ms":250,"status":"confirmed","distribution_ref":"separate-rights-225","distribution_rights":{"distribution_ref":"separate-rights-225","currency":"USD","amount":"25","effective_ms":225,"fee":"0","tax":"0","source":"actual confirmation explicitly repeats independent economic rights"}})).unwrap();
    let cf=l.archive_fund_confirmation(&id,"actual-later-confirmation.json".into(),wire,true,262).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,263).unwrap();l.finish_fund_order_preview(&cp,true,264).unwrap();
    let closing=l.archive_fund(&fp.id,"closing.json".into(),statement("110","2.5",250),true,266).unwrap();l.confirm_fund(&closing.id,&closing.raw_sha256,true,267).unwrap();
    assert_eq!(l.reporting_summary(&query(s::ValuationPolicy::FundEntitlementsV4,240,280)).unwrap().total,Some(d("1225")),"confirmation after cutoff must not consume rights");
    let closed=l.reporting_summary(&query(s::ValuationPolicy::FundEntitlementsV4,250,280)).unwrap();assert_eq!(closed.total,Some(d("1275")));
    let closedrights=closed.fund_portfolio.as_ref().unwrap().rows[0].pending_distribution.as_ref().unwrap();assert_eq!(closedrights.amount,d("0"));assert_eq!(closedrights.consumed,vec![id]);assert!(closedrights.pending.is_empty());
    let mut frozenreturns=vec![];
    for(from,to,gold)in[(200,240,"25"),(230,250,"50"),(200,250,"75")] {
        let draft=nanfeng_storage::portfolio_returns::scoped::Draft{query:nanfeng_storage::portfolio_returns::scoped::Query{summary:query(s::ValuationPolicy::FundEntitlementsV4,to,280),from_ms:from},choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"independent endpoint PNL before factor attribution".into()};
        let p=l.prepare_portfolio_return(draft,281).unwrap();assert_eq!(p.report.result.money_pnl,Some(d(gold)));assert!(p.report.sources.flows.is_empty());
        let saved=l.finish_portfolio_return(&p,true,282).unwrap().unwrap();let raw=serde_json::to_vec(&saved).unwrap();frozenreturns.push((saved,raw));
    }
    let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
    let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();
    let recovery_parent=root.path().join("recovered");let (recovery,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_parent,&grant,&package,&code,300).unwrap();let (mut readonly,workspace)=recovery.confirm(&rp.token,&grant,keys.clone(),301).unwrap();
    assert_eq!(readonly.fund_distribution_entitlement_history().unwrap().len(),2);assert!(readonly.prepare_fund_distribution_entitlement(preview.draft.clone(),290).is_err());
    assert_eq!(serde_json::to_vec(&readonly.summary_by_id(&frozen.id).unwrap()).unwrap(),frozenbytes);
    assert_eq!(serde_json::to_vec(&readonly.summary_by_id(&old.id).unwrap()).unwrap(),oldbytes);
    for(saved,bytes)in &frozenreturns{assert_eq!(&serde_json::to_vec(&readonly.portfolio_return_by_id(&saved.id).unwrap()).unwrap(),bytes);}
    assert_eq!(serde_json::to_vec(&readonly.portfolio_return_history().unwrap()).unwrap(),history);
    drop(readonly);let mut readonly=nanfeng_storage::financial_recovery::open(&recovery_parent,&workspace.id,&grant,keys.clone(),310).unwrap();
    assert_eq!(serde_json::to_vec(&readonly.portfolio_return_history().unwrap()).unwrap(),history);assert_eq!(serde_json::to_vec(&readonly.summary_by_id(&frozen.id).unwrap()).unwrap(),frozenbytes);
    drop(l);let mut l=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(l.fund_distribution_entitlement_history().unwrap().len(),2);
    assert_eq!(serde_json::to_vec(&l.summary_by_id(&frozen.id).unwrap()).unwrap(),frozenbytes);assert_eq!(serde_json::to_vec(&l.summary_by_id(&old.id).unwrap()).unwrap(),oldbytes);
    for(saved,bytes)in &frozenreturns{assert_eq!(&serde_json::to_vec(&l.portfolio_return_by_id(&saved.id).unwrap()).unwrap(),bytes);}
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
    // Resolve permits a genuine zero-to-fee revision; existing actual consumption must reject it.
    let mut late=receipt.preview.original.clone();late.id="000000000000000000000000000000aa".into();late.published_ms=290;late.collected_ms=291;
    let mut raw:serde_json::Value=serde_json::from_slice(&late.document).unwrap();raw["version"]=serde_json::json!(2);raw["supersedes_original_id"]=serde_json::json!(receipt.preview.original.id);raw["rights"]["fee"]=serde_json::json!("1");raw["rights"]["fee_effective_ms"]=serde_json::json!("260");
    late.document=serde_json::to_vec(&raw).unwrap();late.document_sha256=bytes_hash(&late.document);l.archive_fund_account_original(&fp.id,&late,true,291).unwrap();
    let candidate=l.prepare_fund_distribution_entitlement(Draft{statement_id:preview.draft.statement_id.clone(),original_id:late.id,original_sha256:late.document_sha256,reason:"independent actual fee after already consumed entitlement".into()},292).unwrap();
    let rejection=l.confirm_fund_distribution_entitlement(&candidate,true,293).unwrap_err();assert_eq!(rejection,"distribution_cost_after_consumption_conflict");assert_eq!(l.fund_distribution_entitlement_history().unwrap().len(),2);
    let mut hidden=receipt.preview.original.clone();hidden.id="000000000000000000000000000000ab".into();hidden.published_ms=300;hidden.collected_ms=301;
    let mut raw:serde_json::Value=serde_json::from_slice(&hidden.document).unwrap();raw["version"]=serde_json::json!(3);raw["supersedes_original_id"]=serde_json::json!(receipt.preview.original.id);
    raw["cost_events"]=serde_json::json!([{"event_id":"post-consumption-fee","kind":"fee","amount":"1","effective_ms":"260"},{"event_id":"post-consumption-fee-reversal","kind":"fee","amount":"1","effective_ms":"270","reverses":"post-consumption-fee"}]);
    hidden.document=serde_json::to_vec(&raw).unwrap();hidden.document_sha256=bytes_hash(&hidden.document);l.archive_fund_account_original(&fp.id,&hidden,true,301).unwrap();
    let candidate=l.prepare_fund_distribution_entitlement(Draft{statement_id:preview.draft.statement_id.clone(),original_id:hidden.id,original_sha256:hidden.document_sha256,reason:"net-zero post-consumption events still require independent cash settlement".into()},302).unwrap();
    let rejection=l.confirm_fund_distribution_entitlement(&candidate,true,303).expect_err("net-zero events cannot bypass post-consumption settlement boundary");assert_eq!(rejection,"distribution_cost_after_consumption_conflict");assert_eq!(l.fund_distribution_entitlement_history().unwrap().len(),2);
    assert_eq!(serde_json::to_vec(&l.summary_by_id(&frozen.id).unwrap()).unwrap(),frozenbytes);
}
