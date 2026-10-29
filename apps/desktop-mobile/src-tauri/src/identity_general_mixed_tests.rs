// One complete four-asset boundary, independently valued in USD and EUR.
#[test]
fn native_general_mixed_json_confirmation_sources_lock_reopen() {
    native_general_mixed_case(false);
}
#[test]
fn native_general_capital_json_confirmation_sources_lock_reopen() {
    native_general_mixed_case(true);
}
fn native_general_mixed_case(capital:bool) {
    native_general_mixed_period_case(capital,false);
}
#[test]
fn native_general_period_file_json_confirmation_sources_lock_reopen() {
    native_general_mixed_period_case(true,true);
}
fn native_general_mixed_period_case(capital:bool,period_file:bool) {
    native_general_mixed_cost_case(capital,period_file,false);
}
#[test]
fn native_general_capital_fee_json_confirmation_sources_lock_reopen() {
    native_general_mixed_cost_case(true,false,true);
}
fn native_general_mixed_cost_case(capital:bool,period_file:bool,settlement_fee:bool) {
    native_general_mixed_entitlement_case(capital,period_file,settlement_fee,false);
}
#[test]
fn native_general_independent_entitlement_capital_fee_json_lock_reopen() {
    native_general_mixed_entitlement_case(true,false,true,true);
}
fn native_general_mixed_entitlement_case(capital:bool,period_file:bool,settlement_fee:bool,independent:bool) {
    native_general_mixed_calendar_case(capital,period_file,settlement_fee,independent,false);
}
#[test]
fn native_monthly_independent_entitlement_review_meeting_recovery() {
    native_general_mixed_calendar_case(true,false,true,true,true);
}
fn native_general_mixed_calendar_case(capital:bool,period_file:bool,settlement_fee:bool,independent:bool,monthly:bool) {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform,
        securities::InstrumentKind, trade_executions::TradeSide,
        market_intake::{SourceContract,DataKind,Permission,Coverage}};
    use nanfeng_storage::identity_fund_orders::{Draft,Preview};
    let (_temp,mut r,person)=runtime();r.mode="offline".into();
    let spec=nanfeng_core::research::meeting_calendar::Spec{frequency:nanfeng_core::research::meeting_calendar::Frequency::Monthly,start_month:"2024-01".into(),offset_minutes:0};
    let month=nanfeng_core::research::meeting_calendar::period(&spec,0).unwrap();
    // Calendar endpoints are authored before any facts, never patched into frozen reports.
    let t=|n:i64|if monthly{month.from_ms+(n-200)*(month.to_ms-month.from_ms)/200}else{n};
    let age=if monthly{month.to_ms-month.from_ms}else{1000};
    let date=|at:i64|chrono::DateTime::from_timestamp_millis(at).unwrap().format("%Y-%m-%d").to_string();
    let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let l=r.finance.as_mut().unwrap();
    let p=l.preview_mapped(Input::Account{label:"native general USD".into(),opening:d("1000"),opening_ms:t(10),evidence:"independent opening1000".into()},t(100),Some("USD".into()),None).unwrap();
    let account=l.confirm(&p.token,t(101)).unwrap().result.account.id;
    let security=l.define_security("GENERAL","XNAS","USD","synthetic security","fixture",InstrumentKind::Stock,"UTC",1,t(102)).unwrap();
    let p=l.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:t(110),settlement_ms:t(110),evidence:"independent pre-period buy201".into()},t(111),None,Some(security.listing.clone())).unwrap();l.confirm(&p.token,t(112)).unwrap();
    let p=l.preview(Input::Cash{account:account.clone(),amount:d("-100"),effective_ms:t(120),order:1,evidence:"actual funded100".into()},t(121)).unwrap();l.confirm(&p.token,t(122)).unwrap();
    let deposit=l.record_term_deposit(&account,d("100"),t(120),t(300),p.token,"actual principal receipt".into()).unwrap();
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"native CNY fund".into(),true,"synthetic local permission".into(),true,t(123)).unwrap();
    let currency=if capital{"USD"}else{"CNY"};let opening_shares=if capital{"100"}else{"10"};let opening_value=if capital{"200"}else{"20"};
    let statement=|nav:&str,at:i64|serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"GENERAL001","currency":currency,"scope":"single_fund_position","shares":if independent&&at>200{"120"}else if capital&&at>200{"110"}else{opening_shares},"nav":nav,"as_of_ms":t(at),"nav_date_ms":t(at),"disclosure_date_ms":t(at),"status":"confirmed","source":"independent synthetic fund original"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("2",150),true,t(170)).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,t(171)).unwrap();
    let statement_id=f.id.clone();
    let p=l.prepare_fund_order(Draft{statement_id:f.id,kind:FundOrderKind::OpeningPosition,currency:currency.into(),amount:Some(d(opening_value)),shares:Some(d(opening_shares)),order_ms:t(150),estimate:None,estimate_ms:None,reason:"independent opening units".into(),distribution_ref:None,corrects:None},t(172)).unwrap();
    let id=match &p{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&p,true,t(if monthly{172}else{173})).unwrap();
    let f=l.archive_fund_confirmation(&id,"confirmation.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":opening_shares,"value":opening_value,"nav":"2","confirmation_ms":t(150),"nav_ms":t(150),"disclosure_ms":t(150),"status":"confirmed"})).unwrap(),true,t(174)).unwrap();
    let p=l.prepare_fund_confirmation(&f.id,t(175)).unwrap();l.finish_fund_order_preview(&p,true,t(if monthly{175}else{176})).unwrap();
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
    let p=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"native four assets".into(),cash_accounts:vec![account.clone()],groups:vec![group],reason:"complete selected assets".into()},t(177)).unwrap();
    let scope=l.finish_fund_portfolio_scope(&p,true,t(if monthly{177}else{178})).unwrap().unwrap();
    if capital {
        use nanfeng_storage::fund_settlements::{Draft as CashDraft,Choice};
        for(kind,shares,value,nav,at,now)in[(FundOrderKind::Subscribe,"20","50","2.5",250,260),(FundOrderKind::Redeem,"10","28","2.8",300,320)]{
            let(at,now)=(t(at),t(now));
            let p=l.prepare_fund_order(Draft{statement_id:statement_id.clone(),kind,currency:"USD".into(),amount:if kind==FundOrderKind::Subscribe{Some(d(value))}else{None},shares:if kind==FundOrderKind::Redeem{Some(d(shares))}else{None},order_ms:at,estimate:None,estimate_ms:None,reason:"actual independent capital".into(),distribution_ref:None,corrects:None},now).unwrap();
            let v=match &p{Preview::Candidate(v)=>v,_=>panic!("candidate")};let order=v.order.id.clone();let fingerprint=v.order.source_fingerprint.clone();l.finish_fund_order_preview(&p,true,now+1).unwrap();
            let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":shares,"value":value,"nav":nav,"confirmation_ms":at,"nav_ms":at,"disclosure_ms":at,"status":"confirmed"})).unwrap();
            let f=l.archive_fund_confirmation(&order,"capital-confirmation.json".into(),raw,true,now+2).unwrap();let p=l.prepare_fund_confirmation(&f.id,now+3).unwrap();l.finish_fund_order_preview(&p,true,now+4).unwrap();
            let (actual,fee)=if settlement_fee {if kind==FundOrderKind::Subscribe{("52","2")}else{("27","1")}}else{(value,"0")};
            let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"confirmation_id":f.id,"order_source_fingerprint":fingerprint,"confirmation_evidence_fingerprint":f.raw_sha256,"currency":"USD","source":"synthetic actual bank","source_ref":format!("capital-{at}"),"status":"settled","settlement_ms":at,"actual_amount":actual,"fee_amount":fee})).unwrap();
            let f=l.archive_fund_settlement(&order,"capital-settlement.json".into(),raw,true,now+5).unwrap();let p=l.prepare_fund_settlement(CashDraft{file_id:f.id,cash_account:account.clone(),choice:Choice::Create{business_order:at as u32,order_domain:"native-general-capital".into()},reason:"actual cash principal".into()},now+6).unwrap();l.finish_fund_settlement(&p,true,now+7).unwrap();
        }
    }
    if independent {
        use nanfeng_core::research::{SourceReference,bytes_hash};
        use nanfeng_storage::{fund_account_originals::Original,fund_distribution_entitlements::Draft as RightsDraft};
        let group=l.fund_portfolio_inventory().unwrap().groups[0].group.clone();let original_scope=l.fund_account_original_scope(&fp.id).unwrap();
        let mut previous=None;
        for(n,version,fee,tax,published,known)in[(800,1,"0","0",320,337),(801,3,"1","2",332,340)] {
            let mut body=serde_json::json!({"version":version,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"rights":{"distribution_ref":"independent-native-rights-320","currency":"USD","amount":"28","effective_ms":t(320).to_string(),"fee":fee,"tax":tax,"source":"synthetic independent gross rights with separate actual cost dates"}});
            if let Some(parent)=previous {body["supersedes_original_id"]=serde_json::json!(parent);body["rights"]["fee_effective_ms"]=serde_json::json!(t(330).to_string());body["rights"]["tax_effective_ms"]=serde_json::json!(t(332).to_string());body["cost_events"]=serde_json::json!([{"event_id":"native-fee-330","kind":"fee","amount":"1","effective_ms":t(330).to_string()},{"event_id":"native-tax-332","kind":"tax","amount":"2","effective_ms":t(332).to_string()}]);}
            let document=serde_json::to_vec(&body).unwrap();let original=Original{id:format!("{n:032x}"),scope:original_scope.clone(),canonical_source:SourceReference::Archive(format!("native-independent-{n}.json")),published_ms:t(published),collected_ms:t(known),document_sha256:bytes_hash(&document),document,archive_extraction:None};
            l.archive_fund_account_original(&fp.id,&original,true,t(known)).unwrap();let rights=l.prepare_fund_distribution_entitlement(RightsDraft{statement_id:statement_id.clone(),original_id:original.id.clone(),original_sha256:original.document_sha256,reason:"explicit independent source review".into()},t(known)+1).unwrap();l.confirm_fund_distribution_entitlement(&rights,true,t(known)+2).unwrap();previous=Some(original.id);
        }
        let p=l.prepare_fund_order(Draft{statement_id:statement_id.clone(),kind:FundOrderKind::ReinvestDividend,currency:"USD".into(),amount:Some(d("25")),shares:None,order_ms:t(335),estimate:None,estimate_ms:None,reason:"gross28-fee1-tax2 net25 buys10@2.5".into(),distribution_ref:Some("independent-native-rights-320".into()),corrects:None},t(343)).unwrap();let id=match &p{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&p,true,t(if monthly{343}else{344})).unwrap();
        let raw=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"10","value":"25","nav":"2.5","confirmation_ms":t(335),"nav_ms":t(335),"disclosure_ms":t(335),"status":"confirmed","distribution_ref":"independent-native-rights-320","distribution_rights":{"distribution_ref":"independent-native-rights-320","currency":"USD","amount":"28","effective_ms":t(320),"fee":"1","tax":"2","fee_effective_ms":t(330),"tax_effective_ms":t(332),"source":"synthetic confirmation matches independent rights"}})).unwrap();let cf=l.archive_fund_confirmation(&id,"independent-reinvestment.json".into(),raw,true,t(345)).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,t(346)).unwrap();l.finish_fund_order_preview(&cp,true,t(if monthly{346}else{347})).unwrap();
    }
    let p=l.preview(Input::Cash{account:account.clone(),amount:d("102"),effective_ms:t(310),order:1,evidence:"actual credited102 principal100 interest3 tax1".into()},t(410)).unwrap();l.confirm(&p.token,t(411)).unwrap();
    l.settle_term_deposit(&account,&nanfeng_core::term_deposits::Settlement{id:"22222222222222222222222222222222".into(),deposit_id:deposit.terms.id,kind:nanfeng_core::term_deposits::SettlementKind::Matured,settled_ms:t(310),interest:d("3"),tax:d("1"),penalty:d("0"),receipt_cash_root:p.token,evidence:nanfeng_core::events::Evidence{source:"synthetic bank".into(),natural_key:"native general settlement".into(),version:"1".into(),raw:b"actual102=100+3-1".to_vec()}}).unwrap();
    let f=l.archive_fund(&fp.id,"closing.json".into(),statement("3",350),true,t(412)).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,t(413)).unwrap();
    let source=SourceContract{name:"synthetic quotes".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:t(1),to_ms:t(1000),delay_ms:Some(0)};
    for(at,price,known)in[(190,"110",414),(390,"120",416)]{
        let(at,known)=(t(if monthly{at+10}else{at}),t(known));
        l.archive_market_file(&security.listing,0,date(at),source.clone(),serde_json::to_vec(&serde_json::json!({"kind":"quote","effective_ms":at,"price":price,"status":"derived_estimate","interval":"tick"})).unwrap(),known).unwrap();
        let mut session=source.clone();session.kind=DataKind::Session;session.coverage=Coverage::Complete;
        l.archive_market_file(&security.listing,0,date(at),session,serde_json::to_vec(&serde_json::json!({"kind":"session","effective_ms":at,"status":"trading"})).unwrap(),known+1).unwrap();
    }
    for(base,quote,at,rate,known)in[("CNY","USD",200,"0.2",418),("CNY","USD",400,"0.2",419),("USD","EUR",200,"0.8",420),("USD","EUR",400,"0.9",421),("CNY","EUR",200,"0.16",422),("CNY","EUR",400,"0.27",423),("USD","EUR",310,"0.85",424)]{
        l.archive_fx_file(&serde_json::to_vec(&serde_json::json!({"base":base,"quote":quote,"rate":rate,"effective_ms":t(at),"source":"independent synthetic direct FX","status":"official","timezone":"UTC","offset":0,"market_date":date(t(at)),"session":"trading"})).unwrap(),"synthetic permission".into(),true,t(known)).unwrap();
    }
    if capital {for(at,rate,known)in[(250,"0.85",425),(300,"0.87",426)]{
        l.archive_fx_file(&serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":t(at),"source":"independent direct capital FX","status":"official","timezone":"UTC","offset":0,"market_date":date(t(at)),"session":"trading"})).unwrap(),"synthetic permission".into(),true,t(known)).unwrap();
    }}
    if independent {for(at,rate,known)in[(320,"0.88",427),(330,"0.89",428),(332,"0.895",429),(335,"0.898",430)]{
        l.archive_fx_file(&serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":t(at),"source":"independent rights actual-date FX","status":"official","timezone":"UTC","offset":0,"market_date":date(t(at)),"session":"trading"})).unwrap(),"synthetic permission".into(),true,t(known)).unwrap();
    }}
    let send=|r:&mut Runtime<Keys>,op:serde_json::Value|r.act(serde_json::from_value(serde_json::json!({"action":"finance","key":person.key(),"access_id":r.access_id,"operation":op})).unwrap());
    let mut originals=vec![];
    if period_file {
        for(side,price,fee,tax,at)in[("buy","115","2","1",220),("sell","118","1","1",280)] {
            let raw=format!("Trades,Header,{}\nTrades,Data,PERIOD-{at},GENERAL,XNAS,USD,{side},1,{price},{fee},{tax},1970-01-01T00:00:00.{at}Z,1970-01-01T00:00:00.{at}Z,synthetic original\n",nanfeng_core::broker_csv::HEADER.join(",")).into_bytes();
            let sha=nanfeng_core::research::bytes_hash(&raw);
            send(&mut r,serde_json::json!({"action":"file_archive","name":format!("period-{at}.csv"),"raw":raw,"policy":{"date_format":"rfc3339","offset_minutes":0,"negative_commission":false,"settlement_clock":"00:00:00"}})).unwrap();
            let file=r.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
            assert_eq!(file.raw_sha256,sha);assert!(file.document.issues.is_empty());
            let prepare=serde_json::json!({"action":"file_prepare","file_id":file.id,"mappings":[{"group":file.groups[0].id,"account":account,"listing":security.listing}]});
            send(&mut r,prepare.clone()).unwrap();
            let review=r.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
            send(&mut r,serde_json::json!({"action":"file_cancel","review_id":review.id})).unwrap();
            let read_at=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
            assert!(!r.finance.as_mut().unwrap().read(&account,read_at).unwrap().trades.iter().any(|t|t.trade_ms==at));
            send(&mut r,prepare).unwrap();
            let review=r.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
            let decisions:Vec<_>=review.groups.iter().map(|g|serde_json::json!({"batch_id":g.batch_id,"decisions":g.preview.rows.iter().map(|row|serde_json::json!({"candidate_id":row.row.id,"choice":"import","reason":"explicit synthetic original review"})).collect::<Vec<_>>()})).collect();
            send(&mut r,serde_json::json!({"action":"file_confirm","review_id":review.id,"decisions":decisions})).unwrap();
            let read_at=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
            let saved=r.finance.as_mut().unwrap().read(&account,read_at).unwrap();
            let trade=saved.trades.iter().find(|t|t.trade_ms==at).unwrap();
            assert_eq!(saved.trade_source_locations[&trade.id].file_id,file.id);
            originals.push(serde_json::json!({"file":file,"receipt":r.finance_result.as_ref().unwrap().file_receipt,"trade":trade,"location":saved.trade_source_locations[&trade.id]}));
        }
    }
    let mut cases=vec![];
    // Independent endpoints: cash776 + security240 + fund330 = 1346 USD.
    // Actual-day fund fees: -(2*.85 + 1*.87) = -2.57 EUR.
    let gold=if independent{[
        ("USD","1219","1376","157","20","113","3","-3","0","0","0"),
        ("EUR","975.2","1238.4","263.2","18","101.7","2.7","-2.69","122.31","100.11","22.2")
    ]}else if settlement_fee{[
        ("USD","1219","1346","127","20","108","3","-1","0","0","0"),
        ("EUR","975.2","1211.4","236.2","18","97.2","2.7","-0.9","121.77","100.11","21.66")
    ]}else if period_file{[
        ("USD","1219","1347","128","23","108","3","-3","0","0","0"),
        ("EUR","975.2","1212.3","237.1","20.7","97.2","2.7","-2.7","121.9","100.24","21.66")
    ]}else if capital{[
        ("USD","1219","1349","130","20","108","3","-1","0","0","0"),
        ("EUR","975.2","1214.1","238.9","18","97.2","2.7","-0.9","121.9","100.24","21.66")
    ]}else{[
        ("USD","1023","1047","24","20","2","3","-1","0","0","0"),
        ("EUR","818.4","945","126.6","18","2.7","2.7","-0.9","104.1","101.9","2.2")]};
    for(currency,opening,closing,pnl,price,nav,interest,tax,fx,account_fx,fund_fx)in gold{
        send(&mut r,serde_json::json!({"action":"portfolio_return_sources","query":{"from_ms":t(200),"summary":{"currency":currency,"at_ms":t(400),"known_ms":0,"market_offset":0,"market_max_age":age.min(86400000),"fx_max_age":age.min(86400000),"valuation_policy":if independent{"fund_entitlements_v4"}else{"fund_assets_v3"},"fund_scope":{"id":scope.id,"nav_max_age_ms":age}}}})).unwrap();
        let sources=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_sources.as_ref().unwrap()).unwrap();
        if monthly{g12_monthly_wire(&r,currency,"sources");}
        assert_eq!(sources["opening"]["total"],opening);assert_eq!(sources["closing"]["total"],closing);
        let choices:Vec<_>=sources["flows"].as_array().unwrap().iter().map(|f|serde_json::json!({"id":f["id"],"kind":{"kind":"settlement"},"reason":"actual internal principal and net interest"})).collect();
        let prepare=serde_json::json!({"action":"portfolio_return_prepare","draft":{"query":{"from_ms":t(200),"summary":sources["closing"]["query"]},"choices":choices,"points":[],"reviewed":true,"approximate_requested":false,"reason":"independent four-asset endpoints"}});
        send(&mut r,prepare.clone()).unwrap();
        let token=r.portfolio_return_pending.as_ref().unwrap().id.clone();
        assert!(send(&mut r,serde_json::json!({"action":"portfolio_return_finish","token":token,"publish":true,"confirmed":false})).is_err());
        send(&mut r,prepare).unwrap();
        let p=r.portfolio_return_pending.as_ref().unwrap();let preview=serde_json::to_value(p).unwrap();
        if monthly{g12_monthly_wire(&r,currency,"return_preview");}
        assert_eq!(preview["report"]["result"]["money_pnl"],pnl);
        let s=&p.report.sources;let q=&p.report.draft.query;
        let mut refs=std::collections::BTreeSet::from([s.opening.fingerprint.clone(),s.closing.fingerprint.clone()]);for side in [&s.opening,&s.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
        if independent {refs=p.period_source_refs.clone().unwrap().into_iter().collect();}
        let opening_prefix=serde_json::to_string(&s.opening.cursor).unwrap();
        let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.owner.clone(),scope_id:scope.id.clone(),source_fingerprint:s.fingerprint.clone(),from_ms:t(200),to_ms:t(400),known_ms:q.summary.known_ms,declared_ms:p.prepared_ms,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"synthetic complete four-asset period, no external certification".into()};
        send(&mut r,serde_json::json!({"action":"portfolio_return_finish","token":preview["id"],"publish":true,"confirmed":true,"period_coverage":coverage})).unwrap();
        let frozen=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap();
        if monthly{g12_monthly_wire(&r,currency,"return_saved");}
        send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();
        let contribution=serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap();
        if monthly{g12_monthly_wire(&r,currency,"contribution");}
        let factors=&contribution["general_mixed_factors"];
        assert!(factors["issue"].is_null(),"{}",factors["issue"]);
        assert_eq!(frozen["general_factor_version"],if independent{"frozen-general-mixed-factors-v4-independent-entitlements"}else if settlement_fee{"frozen-general-mixed-factors-v3-settlement-fees"}else if capital{"frozen-general-mixed-factors-v2-capital-boundaries"}else{"frozen-general-mixed-factors-v1"});
        for(key,gold)in[("total",pnl),("price",price),("nav",nav),("interest",interest),("tax",tax),("fx",fx)]{assert_eq!(factors[key],gold,"{currency}/{key}");}
        assert_eq!(factors["accounts"]["fx"],account_fx);assert_eq!(factors["funds"]["fx_change"],fund_fx);
        assert_eq!(factors["fee"],if independent{if currency=="USD"{"-4"}else{"-3.46"}}else if settlement_fee{if currency=="USD"{"-3"}else{"-2.57"}}else if period_file{if currency=="USD"{"-3"}else{"-2.7"}}else{"0"});
        if independent {
            assert_eq!(factors["dividend"],if currency=="USD"{"28"}else{"24.64"});assert_eq!(factors["accounts"]["total"],if currency=="USD"{"22"}else{"119.91"});assert_eq!(factors["funds"]["total"],if currency=="USD"{"135"}else{"143.29"});assert_eq!(factors["funds"]["version"],"frozen-general-fund-component-factors-v4-independent-entitlements");
        }else if settlement_fee {
            assert_eq!(factors["accounts"]["total"],if currency=="USD"{"22"}else{"119.91"});
            assert_eq!(factors["funds"]["total"],if currency=="USD"{"105"}else{"116.29"});
            assert_eq!(factors["funds"]["fee"],if currency=="USD"{"-3"}else{"-2.57"});
            assert_eq!(factors["funds"]["version"],"frozen-general-fund-component-factors-v3-settlement-fees");
        }
        if period_file {assert_eq!(factors["accounts"]["trades"].as_array().unwrap().len(),3);assert_eq!(factors["accounts"]["costs"].as_array().unwrap().len(),2);}
        assert_eq!(factors["term_sources"].as_array().unwrap().len(),2);
        assert_eq!(factors["source_fingerprint"],sources["fingerprint"]);
        assert_eq!(factors["opening_prefix"],opening_prefix);
        let meeting=if monthly{Some(g12_monthly_archive(&mut r,&person,&frozen,&spec,&month))}else{None};
        r.lock();assert!(send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).is_err());
        if period_file {
            for operation in [serde_json::json!({"action":"file_archive","name":"locked.csv","raw":[],"policy":{"date_format":"rfc3339","offset_minutes":0,"negative_commission":false,"settlement_clock":"00:00:00"}}),serde_json::json!({"action":"file_prepare","file_id":originals[0]["file"]["id"],"mappings":[]}),serde_json::json!({"action":"file_confirm","review_id":originals[0]["receipt"]["review_id"],"decisions":[]}),serde_json::json!({"action":"file_cancel","review_id":originals[0]["receipt"]["review_id"]})] {
                assert!(send(&mut r,operation).is_err(),"file operation must remain identity gated");
            }
        }
        r.act(Request::Offline{key:person.key()}).unwrap();
        send(&mut r,serde_json::json!({"action":"portfolio_return_by_id","id":frozen["id"]})).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap(),frozen);
        send(&mut r,serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap(),contribution);
        let mut case=serde_json::json!({"currency":currency,"sources":sources,"preview":preview,"frozen":frozen,"contribution":contribution});
        if let Some(meeting)=meeting{case["meeting"]=meeting;}
        cases.push(case);
    }
    let recovery=if monthly{Some(g12_monthly_recover(&mut r,&person,&cases))}else{None};
    let mut actual=serde_json::json!({"cases":cases,"originals":originals});if let Some(recovery)=recovery{actual["recovery"]=recovery;}
    println!("{}={}",if monthly{"G12_MONTHLY_ENTITLEMENT_NATIVE"}else if independent{"G10_GENERAL_ENTITLEMENT_NATIVE"}else if settlement_fee{"G10_CAPITAL_FEE_NATIVE"}else if period_file{"G10_PERIOD_FILE_NATIVE"}else if capital{"G10_GENERAL_CAPITAL_NATIVE"}else{"G10_GENERAL_MIXED_NATIVE"},actual);
}

fn g12_monthly_wire(r:&Runtime<Keys>,currency:&str,stage:&str){
    // Serialize the actual Response directly, retaining native field order for UI fingerprints.
    println!("G12_MONTHLY_WIRE_{currency}_{stage}={}",serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
}

#[inline(never)]
fn g12_monthly_archive(r:&mut Runtime<Keys>,person:&Profile,frozen:&serde_json::Value,spec:&nanfeng_core::research::meeting_calendar::Spec,month:&nanfeng_core::research::meeting_calendar::Period)->serde_json::Value{
    use crate::ledger::Request as F;
    use nanfeng_core::research::reviews as body;
    use nanfeng_storage::research::{reviews,meeting_calendar as meeting};
    let query=&frozen["report"]["draft"]["query"];assert_eq!(query["from_ms"],month.from_ms);assert_eq!(query["summary"]["at_ms"],month.to_ms);
    let currency=query["summary"]["currency"].as_str().unwrap();
    let draft=reviews::Draft{parent:None,return_id:frozen["id"].as_str().unwrap().into(),research_ids:vec![],valuation_ids:vec![],decision_ids:vec![],body:body::Body{
        title:format!("January independent rights {currency}"),original_judgment:"Synthetic complete four-asset coverage reviewed by a person".into(),observed_result:format!("Frozen independent profit {} {currency}",frozen["report"]["result"]["money_pnl"].as_str().unwrap()),discipline_and_risks:"Gross rights28, fees and taxes use their actual dates and FX".into(),alternative_explanation:"Currency translation is separate from investment performance".into(),data_gaps:"Synthetic permission only; real accuracy, source licensing and external trust not verified".into(),revision_reason:"First explicit monthly human review".into(),actions:vec![body::Action{id:"33333333333333333333333333333333".into(),text:"Review original fee and tax dates next month".into(),due_ms:month.due_ms+86400000,state:body::State::Planned,outcome:String::new()}]}};
    send_finance(r,person,F::InvestmentReviewPrepare{draft:Box::new(draft.clone())}).unwrap();
    let review_preview=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();let token=r.investment_review_pending.as_ref().unwrap().token.clone();
    assert!(send_finance(r,person,F::InvestmentReviewFinish{token,publish:true,confirmed:false}).is_err());
    send_finance(r,person,F::InvestmentReviewPrepare{draft:Box::new(draft)}).unwrap();
    let token=r.investment_review_pending.as_ref().unwrap().token.clone();
    let review_preview_confirm=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    g12_monthly_wire(r,currency,"review_preview");
    send_finance(r,person,F::InvestmentReviewFinish{token,publish:true,confirmed:true}).unwrap();
    let review_saved=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();let review=r.finance_result.as_ref().unwrap().investment_review_frozen.as_ref().unwrap().clone();
    g12_monthly_wire(r,currency,"review_saved");
    assert_eq!(serde_json::to_value(&review.sources.returns).unwrap(),*frozen);
    let pd=meeting::PlanDraft{label:format!("Synthetic January {currency}"),scope_id:query["summary"]["fund_scope"]["id"].as_str().unwrap().into(),currency:currency.into(),calendar:spec.clone(),reason:"Actual calendar bounds with explicit human archive".into()};
    send_finance(r,person,F::MeetingPlanPrepare{draft:Box::new(pd)}).unwrap();let plan_preview=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();let token=r.meeting_pending.as_ref().unwrap().token.clone();
    g12_monthly_wire(r,currency,"plan_preview");
    send_finance(r,person,F::MeetingFinish{token,publish:true,confirmed:true}).unwrap();let plan_saved=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    g12_monthly_wire(r,currency,"plan_saved");
    let meeting::Fact::Plan(plan)=r.finance_result.as_ref().unwrap().meeting_saved.as_ref().unwrap().as_ref()else{panic!("plan")};
    let plan_id=plan.id.clone();
    let ad=meeting::ArchiveDraft{plan_id:plan_id.clone(),index:0,parent:None,review_id:review.id.clone(),summary:"Human January archive; exact original sources and limitations retained".into()};
    send_finance(r,person,F::MeetingArchivePrepare{draft:Box::new(ad.clone())}).unwrap();let token=r.meeting_pending.as_ref().unwrap().token.clone();
    assert!(send_finance(r,person,F::MeetingFinish{token,publish:true,confirmed:false}).is_err());
    send_finance(r,person,F::MeetingArchivePrepare{draft:Box::new(ad)}).unwrap();let archive_preview=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();let token=r.meeting_pending.as_ref().unwrap().token.clone();
    g12_monthly_wire(r,currency,"archive_preview");
    send_finance(r,person,F::MeetingFinish{token:token.clone(),publish:true,confirmed:true}).unwrap();let archive_saved=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    g12_monthly_wire(r,currency,"archive_saved");
    let meeting::Fact::Archive(a)=r.finance_result.as_ref().unwrap().meeting_saved.as_ref().unwrap().as_ref()else{panic!("archive")};
    assert_eq!(a.period,*month);assert_eq!(a.preview_token.as_deref(),Some(token.as_str()));assert_eq!(serde_json::to_vec(&a.review).unwrap(),serde_json::to_vec(&review).unwrap());
    let archive=serde_json::to_value(a).unwrap();
    r.lock();assert!(send_finance(r,person,F::MeetingView{plan_id:Some(plan_id.clone()),start:Some(0)}).is_err());r.act(Request::Offline{key:person.key()}).unwrap();
    send_finance(r,person,F::MeetingView{plan_id:Some(plan_id),start:Some(0)}).unwrap();let reopened=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    g12_monthly_wire(r,currency,"reopened");
    assert!(reopened["meeting_view"]["archives"].as_array().unwrap().iter().any(|v|v==&archive));
    serde_json::json!({"review_preview_rejected":review_preview,"review_preview":review_preview_confirm,"review_saved":review_saved,"plan_preview":plan_preview,"plan_saved":plan_saved,"archive_preview":archive_preview,"archive_saved":archive_saved,"reopened":reopened})
}

#[inline(never)]
fn g12_monthly_recover(r:&mut Runtime<Keys>,person:&Profile,cases:&[serde_json::Value])->serde_json::Value{
    use crate::ledger::Request as F;
    let (raw,code)=g14_absent_backup(r,person);
    send_finance(r,person,F::RecoveryPrepare{raw,recovery_code:code.to_string()}).unwrap();let token=r.finance_result.as_ref().unwrap().recovery_preview.as_ref().unwrap().token.clone();
    send_finance(r,person,F::RecoveryConfirm{token}).unwrap();assert!(r.finance_result.as_ref().unwrap().readonly);let workspace=r.finance_workspace.clone().unwrap();
    let mut restored=vec![];
    for pass in 0..2{
        for case in cases{
            let original=&case["meeting"]["archive_saved"]["meeting_saved"]["value"];
            let plan_id=original["draft"]["plan_id"].as_str().unwrap().to_owned();
            send_finance(r,person,F::MeetingView{plan_id:Some(plan_id),start:Some(0)}).unwrap();let actual=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
            assert!(actual["meeting_view"]["archives"].as_array().unwrap().iter().any(|v|v==original));
            send_finance(r,person,F::PortfolioReturnById{id:case["frozen"]["id"].as_str().unwrap().into()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap(),case["frozen"]);
            restored.push(actual);
        }
        assert!(send_finance(r,person,F::MeetingFinish{token:"synthetic-no-token".into(),publish:true,confirmed:true}).unwrap_err().contains("只读"));
        if pass==0{r.lock();assert!(send_finance(r,person,F::MeetingView{plan_id:None,start:None}).is_err());r.act(Request::Offline{key:person.key()}).unwrap();send_finance(r,person,F::RecoveryList).unwrap();assert!(r.finance_result.as_ref().unwrap().recovery_workspaces.iter().any(|w|w.id==workspace));send_finance(r,person,F::RecoveryOpen{workspace:Some(workspace.clone())}).unwrap();assert!(r.finance_result.as_ref().unwrap().readonly);}
    }
    serde_json::json!({"workspace":workspace,"passes":restored,"sameDeviceSameKeysOnly":true})
}
