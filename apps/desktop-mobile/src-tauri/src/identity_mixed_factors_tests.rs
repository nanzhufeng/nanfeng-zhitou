#[test]
fn native_mixed_factors_json_confirmation_lock_reopen() {
    native_mixed_factors_case(false,false,false);
}
#[test]
fn native_actual_capital_factors_json_confirmation_lock_reopen() {
    native_mixed_factors_case(true,false,false);
}
#[test]
fn native_internal_reinvestment_factors_json_confirmation_lock_reopen() {
    native_mixed_factors_case(false,true,false);
}
#[test]
fn native_actual_reinvestment_fee_tax_json_confirmation_lock_reopen() {
    native_mixed_factors_case(false,true,true);
}
fn native_mixed_factors_case(capital:bool,reinvestment:bool,costs:bool) {
    native_mixed_factors_case_at(capital,reinvestment,costs,false);
}
#[test]
fn native_cross_date_reinvestment_actual_cost_dates_json_lock_reopen() {
    native_mixed_factors_case_at(false,true,true,true);
}
fn native_mixed_factors_case_at(capital:bool,reinvestment:bool,costs:bool,cross_date:bool) {
    native_mixed_factors_case_independent(capital,reinvestment,costs,cross_date,false);
}
#[test]
fn native_independent_distribution_source_json_factors_lock_reopen(){
    native_mixed_factors_case_independent(false,true,true,true,true);
}
fn native_mixed_factors_case_independent(capital:bool,reinvestment:bool,costs:bool,cross_date:bool,independent:bool) {
    native_mixed_factors_case_empty(capital,reinvestment,costs,cross_date,independent,false);
}
#[test]
fn native_v4_empty_entitlements_json_factors_lock_reopen(){
    native_mixed_factors_case_empty(false,false,false,false,true,true);
}
fn native_mixed_factors_case_empty(capital:bool,reinvestment:bool,costs:bool,cross_date:bool,independent:bool,empty:bool) {
    native_mixed_factors_case_events(capital,reinvestment,costs,cross_date,independent,empty,false);
}
#[test]
fn native_repeated_distribution_events_v7_json_lock_reopen(){native_mixed_factors_case_events(false,false,false,true,true,false,true);}
#[test]
fn native_repeated_distribution_events_v7_consumption_json_lock_reopen(){native_mixed_factors_case_events(false,true,true,true,true,false,true);}
fn native_mixed_factors_case_events(capital:bool,reinvestment:bool,costs:bool,cross_date:bool,independent:bool,empty:bool,repeated:bool) {
    use nanfeng_core::{fund_orders::FundOrderKind,fund_platforms::FundPlatform};
    use nanfeng_storage::identity_fund_orders::{Draft,Preview};
    let (_temp,mut r,person)=runtime(); r.mode="offline".into();
    let send=|r:&mut Runtime<Keys>,operation:serde_json::Value|r.act(serde_json::from_value(serde_json::json!({"action":"finance","key":person.key(),"access_id":r.access_id,"operation":operation})).unwrap());
    let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let l=r.finance.as_mut().unwrap();
    let p=l.preview_mapped(Input::Account{label:"native USD cash".into(),opening:d("1000"),opening_ms:10,evidence:"independent opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&p.token,101).unwrap().result.account.id;
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"native USD fund".into(),true,"synthetic local permission".into(),true,102).unwrap();
    let statement=|shares:&str,nav:&str,at:i64|serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"STATIC001","currency":"USD","scope":"single_fund_position","shares":shares,"nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("100","2",150),true,170).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind:FundOrderKind::OpeningPosition,currency:"USD".into(),amount:Some(d("200")),shares:Some(d("100")),order_ms:150,estimate:None,estimate_ms:None,reason:"independent book cost".into(),distribution_ref:None,corrects:None},172).unwrap();
    let id=match &candidate{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&candidate,true,173).unwrap();
    let cf=l.archive_fund_confirmation(&id,"opening-confirmation.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"100","value":"200","nav":"2","confirmation_ms":150,"nav_ms":150,"disclosure_ms":150,"status":"confirmed"})).unwrap(),true,174).unwrap();
    let cp=l.prepare_fund_confirmation(&cf.id,175).unwrap();l.finish_fund_order_preview(&cp,true,176).unwrap();
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"native mixed scope".into(),cash_accounts:vec![account.clone()],groups:vec![group],reason:"complete explicit scope".into()},177).unwrap();
    let scope=l.finish_fund_portfolio_scope(&sp,true,178).unwrap().unwrap();
    if capital {
        for(kind,shares,value,nav,at,now)in[(FundOrderKind::Subscribe,"20","50","2.5",250,260),(FundOrderKind::Redeem,"10","28","2.8",300,310)] {
            let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind,currency:"USD".into(),amount:if kind==FundOrderKind::Subscribe{Some(d(value))}else{None},shares:if kind==FundOrderKind::Redeem{Some(d(shares))}else{None},order_ms:at,estimate:None,estimate_ms:None,reason:"independent actual principal".into(),distribution_ref:None,corrects:None},now).unwrap();
            let order=match &candidate{Preview::Candidate(v)=>v.order.clone(),_=>panic!("candidate")};
            l.finish_fund_order_preview(&candidate,true,now+1).unwrap();
            let cf=l.archive_fund_confirmation(&order.id,"actual-confirmation.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":shares,"value":value,"nav":nav,"confirmation_ms":at,"nav_ms":at,"disclosure_ms":at,"status":"confirmed"})).unwrap(),true,now+2).unwrap();
            let cp=l.prepare_fund_confirmation(&cf.id,now+3).unwrap();l.finish_fund_order_preview(&cp,true,now+4).unwrap();
            let file=l.archive_fund_settlement(&order.id,"actual-settlement.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order.id,"confirmation_id":cf.id,"order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":cf.raw_sha256,"currency":"USD","source":"independent-bank","source_ref":format!("native-capital-{at}"),"status":"settled","settlement_ms":at,"actual_amount":value,"fee_amount":"0"})).unwrap(),true,now+5).unwrap();
            let cash=l.prepare_fund_settlement(nanfeng_storage::fund_settlements::Draft{file_id:file.id,cash_account:account.clone(),choice:nanfeng_storage::fund_settlements::Choice::Create{business_order:at as u32,order_domain:"native-capital".into()},reason:"independent bank receipt".into()},now+6).unwrap();l.finish_fund_settlement(&cash,true,now+7).unwrap();
        }
    }
    if independent && !empty {
        let group=l.fund_portfolio_inventory().unwrap().groups[0].group.clone();
        let original_scope=l.fund_account_original_scope(&fp.id).unwrap();
        let mut parent:Option<String>=None;
        for(n,fee,tax,published)in[(201,"0","0",225),(202,"1","0",230),(203,"1","2",240)] {
            let mut body=serde_json::json!({"version":if parent.is_some(){2}else{1},"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"rights":{"distribution_ref":"native-independent-distribution-250","currency":"USD","amount":"28","effective_ms":"225","fee":fee,"tax":tax,"source":"independent actual original, not confirmation-derived"}});
            if let Some(id)=&parent{body["supersedes_original_id"]=serde_json::json!(id)}
            if fee!="0"{body["rights"]["fee_effective_ms"]=serde_json::json!("230")}
            if tax!="0"{body["rights"]["tax_effective_ms"]=serde_json::json!("240")}
            let document=serde_json::to_vec(&body).unwrap();
            let original=nanfeng_storage::fund_account_originals::Original{id:format!("{n:032x}"),scope:original_scope.clone(),canonical_source:nanfeng_core::research::SourceReference::Archive(format!("native-actual-{n}.json")),published_ms:published,collected_ms:published+1,document_sha256:nanfeng_core::research::bytes_hash(&document),document,archive_extraction:None};
            r.finance.as_mut().unwrap().archive_fund_account_original(&fp.id,&original,true,published+1).unwrap();
            let draft=serde_json::json!({"statement_id":f.id,"original_id":original.id,"original_sha256":original.document_sha256,"reason":"human-reviewed independent actual entitlement and costs"});
            send(&mut r,serde_json::json!({"action":"fund_distribution_prepare","draft":draft})).unwrap();
            let preview=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_distribution_preview.as_ref().unwrap()).unwrap();
            assert!(send(&mut r,serde_json::json!({"action":"fund_distribution_confirm","preview":preview,"confirmed":false})).is_err());
            let mut wrong=preview.clone();wrong["identity"]["owner"]=serde_json::json!("22222222222222222222222222222222");
            assert!(send(&mut r,serde_json::json!({"action":"fund_distribution_confirm","preview":wrong,"confirmed":true})).is_err());
            send(&mut r,serde_json::json!({"action":"fund_distribution_confirm","preview":preview,"confirmed":true})).unwrap();
            parent=Some(original.id);
        }
        send(&mut r,serde_json::json!({"action":"fund_distribution_history"})).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_distribution_history.as_ref().unwrap().len(),3);
        if repeated{
            let mut events=vec![serde_json::json!({"event_id":format!("{:032x}:fee",202),"kind":"fee","amount":"1","effective_ms":"230"}),serde_json::json!({"event_id":format!("{:032x}:tax",203),"kind":"tax","amount":"2","effective_ms":"240"})];
            for(n,event,fee,fee_at,published)in[
                (301,serde_json::json!({"event_id":"native-fee-second","kind":"fee","amount":"2","effective_ms":"238"}),"3","238",246),
                (302,serde_json::json!({"event_id":"native-fee-reversal","kind":"fee","amount":"2","effective_ms":"247","reverses":"native-fee-second"}),"1","247",247),
                (303,serde_json::json!({"event_id":"native-fee-corrected","kind":"fee","amount":"1.5","effective_ms":"248"}),"2.5","248",248),
            ]{
                events.push(event);let body=serde_json::json!({"version":3,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"supersedes_original_id":parent,"cost_events":events,"rights":{"distribution_ref":"native-independent-distribution-250","currency":"USD","amount":"28","effective_ms":"225","fee":fee,"tax":"2","fee_effective_ms":fee_at,"tax_effective_ms":"240","source":"independent actual bank events"}});
                let document=serde_json::to_vec(&body).unwrap();let original=nanfeng_storage::fund_account_originals::Original{id:format!("{n:032x}"),scope:original_scope.clone(),canonical_source:nanfeng_core::research::SourceReference::Archive(format!("native-events-{n}.json")),published_ms:published,collected_ms:published+1,document_sha256:nanfeng_core::research::bytes_hash(&document),document,archive_extraction:None};
                r.finance.as_mut().unwrap().archive_fund_account_original(&fp.id,&original,true,published+1).unwrap();
                send(&mut r,serde_json::json!({"action":"fund_distribution_prepare","draft":{"statement_id":f.id,"original_id":original.id,"original_sha256":original.document_sha256,"reason":"human reviewed each actual debit and reversal"}})).unwrap();
                let preview=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_distribution_preview.as_ref().unwrap()).unwrap();assert_eq!(preview["cost_events"],serde_json::json!(events));
                send(&mut r,serde_json::json!({"action":"fund_distribution_confirm","preview":preview,"confirmed":true})).unwrap();parent=Some(original.id);
            }
            send(&mut r,serde_json::json!({"action":"fund_distribution_history"})).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_distribution_history.as_ref().unwrap().len(),6);
        }
    }
    let l=r.finance.as_mut().unwrap();
    if repeated{for(at,rate,known)in[(238,"0.835",427),(247,"0.845",428),(248,"0.847",429)]{l.archive_fx_file(&serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent repeated-event FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap(),"synthetic local permission".into(),true,known).unwrap();}}
    if reinvestment {
        let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind:FundOrderKind::ReinvestDividend,currency:"USD".into(),amount:Some(d(if repeated{"23.5"}else{"25"})),shares:None,order_ms:250,estimate:None,estimate_ms:None,reason:"independent actual reinvestment".into(),distribution_ref:Some("native-independent-distribution-250".into()),corrects:None},260).unwrap();
        let id=match &candidate{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&candidate,true,261).unwrap();
        let mut wire=serde_json::json!({"order_id":id,"shares":"10","value":"25","nav":"2.5","confirmation_ms":250,"nav_ms":250,"disclosure_ms":250,"status":"confirmed","distribution_ref":"native-independent-distribution-250","distribution_rights":{"distribution_ref":"native-independent-distribution-250","currency":"USD","amount":if costs{"28"}else{"25"},"effective_ms":250,"fee":if costs{"1"}else{"0"},"tax":if costs{"2"}else{"0"},"source":"independent original gross entitlement, synthetic local permission"}});
        if cross_date{wire["distribution_rights"]["effective_ms"]=serde_json::json!(225);wire["distribution_rights"]["fee_effective_ms"]=serde_json::json!(230);wire["distribution_rights"]["tax_effective_ms"]=serde_json::json!(240);}
        if repeated{wire["shares"]=serde_json::json!("9.4");wire["value"]=serde_json::json!("23.5");wire["distribution_rights"]["fee"]=serde_json::json!("2.5");wire["distribution_rights"]["fee_effective_ms"]=serde_json::json!(248);}
        let raw=serde_json::to_vec(&wire).unwrap();
        send(&mut r,serde_json::json!({"action":"fund_confirmation_archive","order_id":id,"name":"independent-rights.json","raw":raw,"authorized":true})).unwrap();
        let cf=r.finance_result.as_ref().unwrap().fund_confirmation_file.as_ref().unwrap();
        assert!(cf.issues.is_empty());assert_eq!(cf.wire.as_ref().unwrap().distribution_rights.as_ref().unwrap().amount,d(if costs{"28"}else{"25"}));
        let file_id=cf.id.clone();
        send(&mut r,serde_json::json!({"action":"fund_confirmation_prepare","file_id":file_id})).unwrap();
        let token=r.fund_order_pending.as_ref().unwrap().id().to_string();
        assert!(send(&mut r,serde_json::json!({"action":"fund_order_finish","token":token,"publish":true,"confirmed":false})).is_err());
        send(&mut r,serde_json::json!({"action":"fund_confirmation_prepare","file_id":file_id})).unwrap();
        let token=r.fund_order_pending.as_ref().unwrap().id().to_string();
        send(&mut r,serde_json::json!({"action":"fund_order_finish","token":token,"publish":true,"confirmed":true})).unwrap();
    }
    let l=r.finance.as_mut().unwrap();
    if cross_date{for(at,rate,known)in[(225,"0.82",424),(230,"0.83",425),(240,"0.84",426)]{l.archive_fx_file(&serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent entitlement and actual cost FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap(),"synthetic local permission".into(),true,known).unwrap();}}
    if independent && !empty{let closing=l.archive_fund(&fp.id,"independent-actual-nav-250.json".into(),statement(if repeated&&reinvestment{"109.4"}else if repeated{"100"}else{"110"},"2.5",250),true,280).unwrap();l.confirm_fund(&closing.id,&closing.raw_sha256,true,281).unwrap();}
    let f=l.archive_fund(&fp.id,"closing.json".into(),statement(if repeated&&reinvestment{"109.4"}else if capital||reinvestment{"110"}else{"100"},"3",350),true,370).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,371).unwrap();
    for(at,rate,known)in[(200,"0.8",420),(250,"0.85",421),(300,"0.87",422),(400,"0.9",423)]{l.archive_fx_file(&serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap(),"synthetic local permission".into(),true,known).unwrap();}
    if independent {
        send(&mut r,serde_json::json!({"action":"summary_read","query":{"currency":"USD","at_ms":245,"known_ms":0,"market_offset":0,"market_max_age":1000,"fx_max_age":1000,"valuation_policy":"fund_entitlements_v4","fund_scope":{"id":scope.id,"nav_max_age_ms":1000}}})).unwrap();
        let summary=r.finance_result.as_ref().unwrap().summary.as_ref().unwrap();
        assert_eq!(summary.total,Some(d(if repeated{"1223"}else if empty{"1200"}else{"1225"})));assert_eq!(summary.query.valuation_policy,nanfeng_storage::financial_summary::ValuationPolicy::FundEntitlementsV4);
    }
    send(&mut r,serde_json::json!({"action":"portfolio_return_sources","query":{"from_ms":200,"summary":{"currency":"EUR","at_ms":400,"known_ms":0,"market_offset":0,"market_max_age":1000,"fx_max_age":1000,"valuation_policy":if independent{"fund_entitlements_v4"}else{"fund_assets_v3"},"fund_scope":{"id":scope.id,"nav_max_age_ms":1000}}}})).unwrap();
    let sources=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_sources.as_ref().unwrap()).unwrap();
    let choices:Vec<_>=sources["flows"].as_array().unwrap().iter().map(|flow|serde_json::json!({"id":flow["id"],"kind":{"kind":"settlement"},"reason":"reviewed both principal ends"})).collect();
    let prepare=serde_json::json!({"action":"portfolio_return_prepare","draft":{"query":{"from_ms":200,"summary":sources["closing"]["query"]},"choices":choices,"points":[],"reviewed":true,"approximate_requested":false,"reason":"independent native NAV/FX gold"}});
    send(&mut r,prepare.clone()).unwrap();
    let token=r.portfolio_return_pending.as_ref().unwrap().id.clone();
    assert!(send(&mut r,serde_json::json!({"action":"portfolio_return_finish","token":token,"publish":true,"confirmed":false})).is_err());
    send(&mut r,prepare.clone()).unwrap();
    let token=r.portfolio_return_pending.as_ref().unwrap().id.clone();
    send(&mut r,serde_json::json!({"action":"portfolio_return_finish","token":token,"publish":true,"confirmed":true})).unwrap();
    let legacy=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap();
    send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":legacy["id"]})).unwrap();
    let legacy_contribution=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap();
    assert_eq!(legacy_contribution["mixed_fund_factors"]["issue"],"mixed_period_coverage_missing");
    send(&mut r,prepare).unwrap();
    let preview=r.portfolio_return_pending.as_ref().unwrap();
    let preview_json=serde_json::to_value(preview).unwrap();
    let s=&preview.report.sources;let q=&preview.report.draft.query;
    let mut refs=std::collections::BTreeSet::from([s.opening.fingerprint.clone(),s.closing.fingerprint.clone()]);for side in [&s.opening,&s.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
    if independent{refs=preview.period_source_refs.as_ref().unwrap().iter().cloned().collect();assert_eq!(refs.iter().filter(|r|r.starts_with("distribution-original:")).count(),if repeated{6}else if empty{0}else{3});assert_eq!(refs.iter().filter(|r|r.starts_with("distribution-publication:")).count(),if repeated{6}else if empty{0}else{3});}
    let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:preview.owner.clone(),scope_id:scope.id.clone(),source_fingerprint:s.fingerprint.clone(),from_ms:q.from_ms,to_ms:q.summary.at_ms,known_ms:q.summary.known_ms,declared_ms:preview.prepared_ms,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"Synthetic human declaration: entire selected period reviewed; no omitted economic flow, not external certification".into()};
    send(&mut r,serde_json::json!({"action":"portfolio_return_finish","token":preview_json["id"],"publish":true,"confirmed":true,"period_coverage":coverage})).unwrap();
    let frozen=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap();let bytes=serde_json::to_vec(&frozen).unwrap();
    send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();
    let contribution=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap();
    assert_eq!(frozen["report"]["result"]["money_pnl"],if repeated&&reinvestment{"235.38"}else if repeated{"231.15"}else if reinvestment{"237"}else if capital{"217.2"}else{"210"});
    assert_eq!(contribution["mixed_fund_factors"]["nav_change"],if repeated&&reinvestment{"94.23"}else if reinvestment{"94.5"}else if capital{"97.2"}else{"90"});assert_eq!(contribution["mixed_fund_factors"]["fx_change"],if repeated{"121.9505"}else if cross_date{"122.05"}else if reinvestment{"121.25"}else{"120"});assert_eq!(contribution["mixed_fund_factors"]["total"],if repeated&&reinvestment{"235.38"}else if repeated{"231.15"}else if reinvestment{"237"}else if capital{"217.2"}else{"210"});
    assert_eq!(contribution["mixed_fund_factors"]["version"],if repeated{"frozen-fund-cash-factors-v7"}else if independent{"frozen-fund-cash-factors-v6"}else if cross_date{"frozen-fund-cash-factors-v5"}else if costs{"frozen-fund-cash-factors-v4"}else if reinvestment{"frozen-fund-cash-factors-v3"}else if capital{"frozen-fund-cash-factors-v2"}else{"frozen-fund-cash-factors-v1"});
    if repeated{assert_eq!(contribution["mixed_fund_factors"]["dividend"],"22.96");assert_eq!(contribution["mixed_fund_factors"]["fee"],"-2.0805");assert_eq!(contribution["mixed_fund_factors"]["tax"],"-1.68");if reinvestment{let item=contribution["mixed_fund_factors"]["items"].as_array().unwrap().iter().find(|i|i["distribution"].is_object()).unwrap();assert_eq!(item["distribution"]["consumptions"].as_array().unwrap().len(),1);assert_eq!(item["distribution"]["consumptions"][0]["consumption"]["net"],"23.5");assert_eq!(item["closing"]["native"],"328.2");assert_eq!(sources["closing"]["fund_portfolio"]["rows"][0]["pending_distribution"]["amount"],"0");}}
    if reinvestment{assert_eq!(contribution["mixed_fund_factors"]["dividend"],if cross_date{"22.96"}else if costs{"23.8"}else{"21.25"});assert!(sources["flows"].as_array().unwrap().is_empty());}
    if costs&&!repeated{assert_eq!(contribution["mixed_fund_factors"]["fee"],if cross_date{"-0.83"}else{"-0.85"});assert_eq!(contribution["mixed_fund_factors"]["tax"],if cross_date{"-1.68"}else{"-1.7"});}
    let mut cross_endpoints=vec![];
    if independent && !empty && !repeated{for(from,to,pnl,nav,div,fx)in[(200,245,"69","0","22.96","48.55"),(225,250,"76.79","42.5","0","36.8"),(200,250,"123.75","42.5","22.96","60.8")]{
        send(&mut r,serde_json::json!({"action":"portfolio_return_sources","query":{"from_ms":from,"summary":{"currency":"EUR","at_ms":to,"known_ms":0,"market_offset":0,"market_max_age":1000,"fx_max_age":1000,"valuation_policy":"fund_entitlements_v4","fund_scope":{"id":scope.id,"nav_max_age_ms":1000}}}})).unwrap();
        let sources=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_sources.as_ref().unwrap()).unwrap();
        send(&mut r,serde_json::json!({"action":"portfolio_return_prepare","draft":{"query":{"from_ms":from,"summary":sources["closing"]["query"]},"choices":[],"points":[],"reviewed":true,"approximate_requested":false,"reason":"independent EUR pending-endpoint gold"}})).unwrap();
        let preview=r.portfolio_return_pending.as_ref().unwrap();assert_eq!(preview.report.result.money_pnl,Some(d(pnl)));
        let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:preview.owner.clone(),scope_id:scope.id.clone(),source_fingerprint:preview.report.sources.fingerprint.clone(),from_ms:from,to_ms:to,known_ms:preview.report.draft.query.summary.known_ms,declared_ms:preview.prepared_ms,complete_period_declared:true,source_refs:preview.period_source_refs.clone().unwrap(),evidence:"independently reviewed exact original/FX prefixes; pending converts internally once".into()};
        let token=preview.id.clone();
        send(&mut r,serde_json::json!({"action":"portfolio_return_finish","token":token,"publish":true,"confirmed":true,"period_coverage":coverage})).unwrap();
        let frozen=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap();
        send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();
        let contribution=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap();let factors=&contribution["mixed_fund_factors"];
        assert!(factors["issue"].is_null());assert_eq!(factors["version"],"frozen-fund-cash-factors-v6");assert_eq!(factors["total"],pnl);assert_eq!(factors["nav_change"],nav);assert_eq!(factors["dividend"],div);assert_eq!(factors["fee"],"-0.83");assert_eq!(factors["tax"],"-1.68");assert_eq!(factors["fx_change"],fx);
        cross_endpoints.push(serde_json::json!({"frozen":frozen,"contribution":contribution}));
    }}
    let legacy_bytes=serde_json::to_vec(&legacy).unwrap();
    send(&mut r,serde_json::json!({"action":"portfolio_return_history"})).unwrap();let history_bytes=serde_json::to_vec(r.finance_result.as_ref().unwrap().portfolio_return_history.as_ref().unwrap()).unwrap();
    r.lock();assert!(send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).is_err());r.act(Request::Offline{key:person.key()}).unwrap();
    send(&mut r,serde_json::json!({"action":"portfolio_return_by_id","id":frozen["id"]})).unwrap();assert_eq!(serde_json::to_vec(&serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap()).unwrap(),bytes);
    send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap(),contribution);
    send(&mut r,serde_json::json!({"action":"portfolio_return_history"})).unwrap();assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().portfolio_return_history.as_ref().unwrap()).unwrap(),history_bytes);
    send(&mut r,serde_json::json!({"action":"portfolio_return_by_id","id":legacy["id"]})).unwrap();assert_eq!(serde_json::to_vec(&serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap()).unwrap(),legacy_bytes);
    send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":legacy["id"]})).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap(),legacy_contribution);
    for entry in &cross_endpoints{
        send(&mut r,serde_json::json!({"action":"portfolio_return_by_id","id":entry["frozen"]["id"]})).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap(),entry["frozen"]);
        send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":entry["frozen"]["id"]})).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap(),entry["contribution"]);
    }
    println!("{}={}",if repeated{"G10_REPEAT_V7_NATIVE"}else if independent{"G10_INDEPENDENT_NATIVE"}else if cross_date{"G10_CROSS_DATE_NATIVE"}else if costs{"G10_REINVESTMENT_COSTS_NATIVE"}else if reinvestment{"G10_REINVESTMENT_FACTORS_NATIVE"}else if capital{"G10_CAPITAL_FACTORS_NATIVE"}else{"G10_MIXED_FACTORS_NATIVE"},serde_json::json!({"sources":sources,"preview":preview_json,"frozen":frozen,"contribution":contribution,"legacy":legacy,"legacy_contribution":legacy_contribution,"cross_endpoints":cross_endpoints}));
}
