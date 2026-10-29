use super::*;
use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
use nanfeng_storage::{financial_summary as s, identity_fund_orders::{Draft, Preview}, ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r};

#[test]
fn frozen_internal_reinvestment_independent_rights_nav_dividend_fx_recovery() {
    reinvestment_case(None);
}
#[test]
fn reinvestment_missing_or_invalid_original_rights_cannot_be_overridden_by_coverage() {
    for mutation in 0..6{reinvestment_case(Some(mutation));}
}
#[test]
fn frozen_actual_gross_rights_fee_tax_net_reinvestment_golden_recovery() {
    reinvestment_case(Some(7));
}
#[test]
fn frozen_actual_fee_only_net_reinvestment_golden_recovery() {
    reinvestment_case(Some(6));
}
#[test]
fn frozen_cross_date_rights_use_entitlement_fx_not_confirmation_fx() {
    reinvestment_case(Some(8));
}
#[test]
fn cross_date_nonzero_costs_without_independent_times_are_unknown() {
    reinvestment_case(Some(9));
}
#[test]
fn frozen_cross_date_actual_cost_times_gold_normal_readonly_recovery() {
    reinvestment_case(Some(10));
}
fn reinvestment_case(mutation:Option<u8>) {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"synthetic",&session(&p)).unwrap();
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let a=l.preview_mapped(Input::Account{label:"internal reinvestment cash".into(),opening:d("1000"),opening_ms:10,evidence:"independent synthetic opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&a.token,101).unwrap().result.account.id;
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"internal reinvestment fund".into(),true,"synthetic permission".into(),true,102).unwrap();
    let statement=|shares:&str,nav:&str,at:i64| serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"REINVEST001","currency":"USD","scope":"single_fund_position","shares":shares,"nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("100","2",150),true,170).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    for (kind,shares,value,nav,at,now) in [(FundOrderKind::OpeningPosition,"100","200","2",150,172),(FundOrderKind::ReinvestDividend,"10","25","2.5",250,260)] {
        let distribution=if kind==FundOrderKind::ReinvestDividend{Some("actual-distribution-250".to_string())}else{None};
        let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind,currency:"USD".into(),amount:Some(d(value)),shares:if kind==FundOrderKind::OpeningPosition{Some(d(shares))}else{None},order_ms:at,estimate:None,estimate_ms:None,reason:"independent reinvestment units".into(),distribution_ref:distribution.clone(),corrects:None},now).unwrap();
        let id=match &candidate{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&candidate,true,now+1).unwrap();
        let mut wire=serde_json::json!({"order_id":id,"shares":shares,"value":value,"nav":nav,"confirmation_ms":at,"nav_ms":at,"disclosure_ms":at,"status":"confirmed"});
        if let Some(reference)=distribution {
            wire["distribution_ref"]=serde_json::json!(reference);
            wire["distribution_rights"]=serde_json::json!({"distribution_ref":"actual-distribution-250","currency":"USD","amount":"25","effective_ms":250,"fee":"0","tax":"0","source":"independent original distribution entitlement field; synthetic local source"});
            match mutation {
                Some(0)=>{wire.as_object_mut().unwrap().remove("distribution_rights");},
                Some(1)=>{wire["distribution_rights"].as_object_mut().unwrap().remove("fee");},
                Some(2)=>wire["distribution_rights"]["amount"]=serde_json::json!("26"),
                Some(3)=>wire["distribution_rights"]["distribution_ref"]=serde_json::json!("other-ref"),
                Some(4)=>wire["distribution_rights"]["currency"]=serde_json::json!("EUR"),
                Some(5)=>{wire["distribution_rights"]["effective_ms"]=serde_json::json!(251);wire["disclosure_ms"]=serde_json::json!(251);},
                Some(6)=>{wire["distribution_rights"]["amount"]=serde_json::json!("26");wire["distribution_rights"]["fee"]=serde_json::json!("1");},
                Some(7)=>{wire["distribution_rights"]["amount"]=serde_json::json!("28");wire["distribution_rights"]["fee"]=serde_json::json!("1");wire["distribution_rights"]["tax"]=serde_json::json!("2");},
                Some(8)=>wire["distribution_rights"]["effective_ms"]=serde_json::json!(225),
                Some(9)=>{wire["distribution_rights"]["effective_ms"]=serde_json::json!(225);wire["distribution_rights"]["amount"]=serde_json::json!("28");wire["distribution_rights"]["fee"]=serde_json::json!("1");wire["distribution_rights"]["tax"]=serde_json::json!("2");},
                Some(10)=>{wire["distribution_rights"]["effective_ms"]=serde_json::json!(225);wire["distribution_rights"]["amount"]=serde_json::json!("28");wire["distribution_rights"]["fee"]=serde_json::json!("1");wire["distribution_rights"]["tax"]=serde_json::json!("2");wire["distribution_rights"]["fee_effective_ms"]=serde_json::json!(230);wire["distribution_rights"]["tax_effective_ms"]=serde_json::json!(240);},
                _=>(),
            }
        }
        let cf=l.archive_fund_confirmation(&id,"independent-confirmation.json".into(),serde_json::to_vec(&wire).unwrap(),true,now+2).unwrap();
        if kind==FundOrderKind::ReinvestDividend && matches!(mutation,Some(1..=4)) {
            assert!(!cf.issues.is_empty());assert!(l.prepare_fund_confirmation(&cf.id,now+3).is_err());return;
        }
        assert!(cf.issues.is_empty(),"qualified independent source rejected: {:?}",cf.issues);
        if kind==FundOrderKind::ReinvestDividend && mutation.is_none(){assert_eq!(cf.wire.as_ref().unwrap().distribution_rights.as_ref().unwrap().amount,d("25"));}
        if kind==FundOrderKind::ReinvestDividend && mutation==Some(0){assert!(serde_json::to_value(cf.wire.as_ref().unwrap()).unwrap().get("distribution_rights").is_none());}
        let cp=l.prepare_fund_confirmation(&cf.id,now+3).unwrap();l.finish_fund_order_preview(&cp,true,now+4).unwrap();
    }
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"complete internal reinvestment scope".into(),cash_accounts:vec![account],groups:vec![group],reason:"real cash unchanged".into()},280).unwrap();let scope=l.finish_fund_portfolio_scope(&sp,true,281).unwrap().unwrap();
    let f=l.archive_fund(&fp.id,"closing.json".into(),statement("110","3",350),true,370).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,371).unwrap();
    for (at,rate,known) in [(200,"0.8",420),(250,"0.85",421),(400,"0.9",422)] {
        let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
    }
    if matches!(mutation,Some(8|9|10)) {
        let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":"0.82","effective_ms":225,"source":"independent entitlement-date FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
        l.archive_fx_file(&raw,"synthetic local permission".into(),true,423).unwrap();
    }
    if mutation==Some(10) {
        for(at,rate,known)in[(230,"0.83",424),(240,"0.84",425)] {
            let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent actual cost date FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
            l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
        }
    }
    let query=r::Query{summary:s::Query{currency:"EUR".into(),at_ms:400,known_ms:450,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:s::ValuationPolicy::FundAssetsV3,fund_scope:Some(s::FundScopeQuery{id:scope.id,nav_max_age_ms:1000})},from_ms:200};
    let preview=l.prepare_portfolio_return(r::Draft{query,choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"independent reinvestment gold".into()},451).unwrap();
    assert_eq!(preview.report.sources.opening.total,Some(d("960")));assert_eq!(preview.report.sources.closing.total,Some(d("1197")));assert_eq!(preview.report.result.money_pnl,Some(d("237")));assert!(preview.report.sources.flows.is_empty());
    let legacy=l.finish_portfolio_return(&preview,true,452).unwrap().unwrap();let legacy_bytes=serde_json::to_vec(&legacy).unwrap();
    let unknown=l.portfolio_return_contribution(&legacy.id).unwrap().mixed_fund_factors.unwrap();assert_eq!(unknown.issue.as_deref(),Some("mixed_period_coverage_missing"));assert!(unknown.total.is_none());assert!(unknown.dividend.is_none());
    let sources=&preview.report.sources;let mut refs=std::collections::BTreeSet::from([sources.opening.fingerprint.clone(),sources.closing.fingerprint.clone()]);
    for side in [&sources.opening,&sources.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
    let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.user_id.clone(),scope_id:sources.closing.fund_portfolio.as_ref().unwrap().scope.id.clone(),source_fingerprint:sources.fingerprint.clone(),from_ms:200,to_ms:400,known_ms:450,declared_ms:453,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"Synthetic complete period; independent internal rights, no external cash, not external certification".into()};
    let frozen=l.finish_portfolio_return_with_period_coverage(&preview,true,Some(coverage),453).unwrap().unwrap();let bytes=serde_json::to_vec(&frozen).unwrap();
    let contribution=serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap();let factors=&contribution["mixed_fund_factors"];
    if mutation==Some(9) {
        assert_eq!(factors["issue"],"mixed_reinvestment_cost_time_missing");
        assert!(factors["total"].is_null());assert!(factors["dividend"].is_null());return;
    }
    if mutation==Some(8) {
        assert_eq!(factors["nav_change"],"94.5","original frozen PNL237 exists; cross-date rights must retain independent timing");
        assert_eq!(factors["dividend"],"20.5");assert_eq!(factors["fx_change"],"122");assert_eq!(factors["total"],"237");
        assert_eq!(factors["version"],"frozen-fund-cash-factors-v5");
        let fund=factors["items"].as_array().unwrap().iter().find(|i|!i["fund"].is_null()).unwrap();
        assert_eq!(fund["reinvestment_legs"][0]["at_ms"],225);assert_eq!(fund["reinvestment_legs"][0]["reinvestment_at_ms"],250);
        drop(l);let mut l=Ledger::open_identity(&parent,keys,&grant).unwrap();
        assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);
        return;
    }
    if matches!(mutation,Some(6|7|10)) {
        // Independent source: gross 28 - fee 1 - tax 2 = net 25 = 10 * NAV 2.5.
        // Endpoint 960 -> 1197, unchanged cash, hence PNL 237.
        // NAV (330-200-25)*.9=94.5; gross 28*.85=23.8;
        // fee -1*.85=-.85; tax -2*.85=-1.7; FX 100+20+25*.05=121.25.
        assert_eq!(factors["nav_change"],"94.5","valid frozen PNL237 exists before factor assertion");
        assert_eq!(factors["dividend"],if mutation==Some(10){"22.96"}else if mutation==Some(7){"23.8"}else{"22.1"});assert_eq!(factors["fee"],if mutation==Some(10){"-0.83"}else{"-0.85"});assert_eq!(factors["tax"],if mutation==Some(10){"-1.68"}else if mutation==Some(7){"-1.7"}else{"0"});
        assert_eq!(factors["fx_change"],if mutation==Some(10){"122.05"}else{"121.25"});assert_eq!(factors["total"],"237");
        assert_eq!(factors["version"],if mutation==Some(10){"frozen-fund-cash-factors-v5"}else{"frozen-fund-cash-factors-v4"});
        let valid=l.portfolio_return_contribution(&frozen.id).unwrap().mixed_fund_factors.unwrap();
        if mutation==Some(10) {
            for changed in 0..9 {
                let mut value=valid.clone();let index=value.items.iter().position(|i|i.fund.is_some()).unwrap();let leg=&mut value.items[index].reinvestment_legs[0];
                match changed {
                    0=>leg.fee_conversion=None,
                    1=>leg.tax_conversion=None,
                    2=>leg.reinvestment_at_ms=Some(225),
                    3=>leg.reinvestment_at_ms=Some(401),
                    4=>leg.fee_conversion.as_mut().unwrap().request.at_ms=224,
                    5=>leg.tax_conversion.as_mut().unwrap().request.at_ms=251,
                    6=>leg.fee_conversion.as_mut().unwrap().request.known_ms=451,
                    7=>leg.tax_conversion.as_mut().unwrap().request.owner="22222222222222222222222222222222".into(),
                    _=>leg.fee_conversion.as_mut().unwrap().amount=Some(d("0.84")),
                }
                let rejected=nanfeng_core::mixed_fund_factors::calculate(value,Some(d("237")),None);
                assert!(rejected.issue.is_some(),"cross-date cost mutation {changed}");
                assert!(rejected.total.is_none() && rejected.dividend.is_none() && rejected.fee.is_none() && rejected.tax.is_none());
                assert!(rejected.items.iter().all(|i|i.total.is_none() && i.nav_change.is_none() && i.fx_change.is_none() && i.dividend.is_none() && i.fee.is_none() && i.tax.is_none()));
            }
        }
        for changed in 0..10 {
            let mut value=valid.clone();let index=value.items.iter().position(|i|i.fund.is_some()).unwrap();
            match changed {
                0=>value.items[index].reinvestment_legs[0].fee=d("-1"),
                1=>value.items[index].reinvestment_legs[0].tax=d("-1"),
                2=>value.items[index].reinvestment_legs[0].fee=d("30"),
                3=>value.items[index].reinvestment_legs[0].native=d("29"),
                4=>value.items[index].reinvestment_legs[0].share_delta=d("11"),
                5=>value.items[index].reinvestment_legs[0].conversion.request.owner="22222222222222222222222222222222".into(),
                6=>value.items[index].reinvestment_legs[0].conversion.amount=Some(d("99")),
                7=>{let leg=value.items[index].reinvestment_legs[0].clone();value.items[index].reinvestment_legs.push(leg);},
                8=>value.version="frozen-fund-cash-factors-v3".into(),
                _=>value.items[index].reinvestment_legs[0].confirmation_source.clear(),
            }
            let rejected=nanfeng_core::mixed_fund_factors::calculate(value,Some(d("237")),None);
            assert!(rejected.issue.is_some(),"cost mutation {changed}");
            assert!(rejected.total.is_none() && rejected.dividend.is_none() && rejected.fee.is_none() && rejected.tax.is_none());
            assert!(rejected.items.iter().all(|i|i.total.is_none() && i.nav_change.is_none() && i.fx_change.is_none() && i.dividend.is_none() && i.fee.is_none() && i.tax.is_none()));
        }
        let mut draft=preview.report.draft.clone();draft.query.summary.currency="USD".into();let np=l.prepare_portfolio_return(draft,454).unwrap();
        let ns=&np.report.sources;let mut nc=frozen.period_coverage.clone().unwrap();nc.source_fingerprint=ns.fingerprint.clone();nc.declared_ms=455;
        let mut refs=std::collections::BTreeSet::from([ns.opening.fingerprint.clone(),ns.closing.fingerprint.clone()]);for side in [&ns.opening,&ns.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}nc.source_refs=refs.into_iter().collect();
        let nf=l.finish_portfolio_return_with_period_coverage(&np,true,Some(nc),455).unwrap().unwrap();let nb=serde_json::to_vec(&nf).unwrap();
        let native=serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap();let n=&native["mixed_fund_factors"];
        assert_eq!(n["nav_change"],"105");assert_eq!(n["dividend"],if matches!(mutation,Some(7|10)){"28"}else{"26"});assert_eq!(n["fee"],"-1");assert_eq!(n["tax"],if matches!(mutation,Some(7|10)){"-2"}else{"0"});assert_eq!(n["fx_change"],"0");assert_eq!(n["total"],"130");
        let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
        let backup=l.backup_finance(&root.path().join("backup-costs")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
        let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
        assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);drop(l);
        let recovered=root.path().join("recovered-costs");let (pending,rp)=nanfeng_storage::financial_recovery::prepare(&recovered,&grant,&package,&code,470).unwrap();let (mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
        assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
        assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
        let mut l=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&grant,keys,480).unwrap();
        assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&nf.id).unwrap()).unwrap(),nb);
        assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap(),native);
        return;
    }
    if let Some(mutation)=mutation {
        assert_eq!(factors["issue"],if mutation==0{"mixed_reinvestment_rights_missing"}else{"mixed_reinvestment_source_invalid"});assert!(factors["nav_change"].is_null());assert!(factors["fx_change"].is_null());assert!(factors["total"].is_null());assert!(factors.get("dividend").is_none());return;
    }
    assert_eq!(factors["nav_change"],"94.5","original frozen PNL237 is valid; internal rights must split NAV/dividend/FX");assert_eq!(factors["dividend"],"21.25");assert_eq!(factors["fx_change"],"121.25");assert_eq!(factors["total"],"237");
    let fund=factors["items"].as_array().unwrap().iter().find(|i|!i["fund"].is_null()).unwrap();assert_eq!(fund["fx_change"],"21.25");assert_eq!(fund["total"],"137");assert!(fund.get("capital_legs").is_none());
    let valid=l.portfolio_return_contribution(&frozen.id).unwrap().mixed_fund_factors.unwrap();
    for mutation in 0..12 {
        let mut value=valid.clone();let index=value.items.iter().position(|i|i.fund.is_some()).unwrap();
        match mutation {
            0=>value.items[index].reinvestment_legs[0].native=d("26"),
            1=>value.items[index].reinvestment_legs[0].share_delta=d("11"),
            2=>value.items[index].reinvestment_legs[0].fund_component_id="wrong".into(),
            3=>value.items[index].reinvestment_legs[0].at_ms=200,
            4=>value.items[index].reinvestment_legs[0].fee=d("1"),
            5=>value.items[index].reinvestment_legs[0].conversion.request.owner="22222222222222222222222222222222".into(),
            6=>value.items[index].reinvestment_legs[0].conversion.amount=Some(d("99")),
            7=>{let leg=value.items[index].reinvestment_legs[0].clone();value.items[index].reinvestment_legs.push(leg);},
            8=>{let leg=value.items[index].reinvestment_legs.pop().unwrap();let cash=value.items.iter().position(|i|i.fund.is_none()).unwrap();value.items[cash].reinvestment_legs.push(leg);},
            9=>value.items[index].closing.units=Some(d("111")),
            10=>value.items[index].reinvestment_legs[0].confirmation_source.clear(),
            _=>value.version="frozen-fund-cash-factors-v2".into(),
        }
        let rejected=nanfeng_core::mixed_fund_factors::calculate(value,Some(d("237")),None);assert!(rejected.issue.is_some(),"mutation {mutation}");assert!(rejected.total.is_none());assert!(rejected.dividend.is_none());assert!(rejected.items.iter().all(|i|i.total.is_none() && i.dividend.is_none() && i.nav_change.is_none() && i.fx_change.is_none()));
    }
    let mut native_draft=preview.report.draft.clone();native_draft.query.summary.currency="USD".into();let np=l.prepare_portfolio_return(native_draft,454).unwrap();
    let ns=&np.report.sources;let mut nc=frozen.period_coverage.clone().unwrap();nc.source_fingerprint=ns.fingerprint.clone();nc.declared_ms=455;
    let mut nr=std::collections::BTreeSet::from([ns.opening.fingerprint.clone(),ns.closing.fingerprint.clone()]);for side in [&ns.opening,&ns.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{nr.extend(row.sources.clone());}}nc.source_refs=nr.into_iter().collect();
    let nf=l.finish_portfolio_return_with_period_coverage(&np,true,Some(nc),455).unwrap().unwrap();let native=serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap();assert_eq!(native["mixed_fund_factors"]["nav_change"],"105");assert_eq!(native["mixed_fund_factors"]["dividend"],"25");assert_eq!(native["mixed_fund_factors"]["fx_change"],"0");assert_eq!(native["mixed_fund_factors"]["total"],"130");let nb=serde_json::to_vec(&nf).unwrap();
    let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap(),native);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&nf.id).unwrap()).unwrap(),nb);drop(l);
    let recovered=root.path().join("recovered");let (pending,rp)=nanfeng_storage::financial_recovery::prepare(&recovered,&grant,&package,&code,470).unwrap();let (mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
    let mut l=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&grant,keys,480).unwrap();assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap(),native);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&nf.id).unwrap()).unwrap(),nb);
}
