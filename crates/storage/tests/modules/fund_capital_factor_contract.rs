use super::*;
use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
use nanfeng_storage::{financial_summary as s, identity_fund_orders::{Draft, Preview}, ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r, fund_settlements::{Draft as CashDraft, Choice}};

#[test]
fn frozen_actual_subscription_redemption_nav_fx_golden_recovery() {
    capital_case(None);
}
#[test]
fn actual_capital_missing_fee_unexplained_cash_and_date_gap_reject_complete_factors() {
    for mutation in 0..4 {capital_case(Some(mutation));}
}
fn capital_case(mutation:Option<u8>) {
    capital_case_with_security(mutation,false);
}
#[test]
fn general_security_subscription_redemption_independent_factors() {
    capital_case_with_security(None,true);
}
#[test]
fn general_capital_missing_amount_fee_date_receipt_refuses_factors() {
    for mutation in 0..4 {capital_case_with_security(Some(mutation),true);}
}
fn capital_case_with_security(mutation:Option<u8>,general:bool) {
    capital_case_with_period_trades(mutation,general,false);
}
#[test]
fn general_capital_period_security_buy_sell_independent_factors() {
    capital_case_with_period_trades(None,true,true);
}
fn capital_case_with_period_trades(mutation:Option<u8>,general:bool,period_trades:bool) {
    capital_case_with_period_source(mutation,general,period_trades,false);
}
#[test]
fn general_capital_period_file_trade_sources_independent_factors() {
    capital_case_with_period_source(None,true,true,true);
}
fn capital_case_with_period_source(mutation:Option<u8>,general:bool,period_trades:bool,file_trades:bool) {
    capital_case_with_settlement_fees(mutation,general,period_trades,file_trades,false);
}
#[test]
fn general_capital_nonzero_subscription_redemption_fees_independent_factors() {
    capital_case_with_settlement_fees(None,true,false,false,true);
}
fn capital_case_with_settlement_fees(mutation:Option<u8>,general:bool,period_trades:bool,file_trades:bool,settlement_fees:bool) {
    capital_case_with_independent_entitlement(mutation,general,period_trades,file_trades,settlement_fees,false);
}
#[test]
fn general_capital_fees_independent_cross_date_entitlement_reinvestment_factors() {
    capital_case_with_independent_entitlement(None,true,false,false,true,true);
}
fn capital_case_with_independent_entitlement(mutation:Option<u8>,general:bool,period_trades:bool,file_trades:bool,settlement_fees:bool,independent:bool) {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"synthetic",&session(&p)).unwrap();
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let a=l.preview_mapped(Input::Account{label:"actual capital cash".into(),opening:d("1000"),opening_ms:10,evidence:"independent synthetic opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&a.token,101).unwrap().result.account.id;
    if general {
        use nanfeng_core::{securities::InstrumentKind,trade_executions::TradeSide,market_intake::{SourceContract,DataKind,Permission,Coverage}};
        let security=l.define_security("CAPITAL","XNAS","USD","Synthetic security","fixture",InstrumentKind::Stock,"UTC",1,103).unwrap();
        let trade=l.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:110,settlement_ms:110,evidence:"independent opening trade cost201".into()},111,None,Some(security.listing.clone())).unwrap();l.confirm(&trade.token,112).unwrap();
        if period_trades {
            for(side,price,fee,tax,at,known)in[(TradeSide::Buy,"115","2","1",220,230),(TradeSide::Sell,"118","1","1",280,290)] {
                if file_trades {
                    use nanfeng_core::{broker_csv,import_batches::{RowChoice,RowDecision}};
                    use nanfeng_storage::financial_files::{FileDecision,Mapping,NormalizedFile,NormalizedValues};
                    let (direction,quantity)=if side==TradeSide::Buy{("BUY","1")}else{("SELL","-1")};
                    let raw=format!("Description,TradeID,ClientAccountID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,LevelofDetail\nSynthetic,T-PERIOD-{at},U_SYN,USD,STK,CAPITAL,NASDAQ,{direction},{quantity},{price},-{fee},USD,{tax},19700101;000000,19700101,Executions\n").into_bytes();
                    let document=broker_csv::parse(&raw).unwrap();assert!(document.issues.is_empty());
                    let normalized=NormalizedFile{document,trade_times:vec![(at,at)],balance_times:vec![],values:vec![NormalizedValues{quantity:"1".into(),fee:fee.into(),tax:tax.into()}],policy:serde_json::json!({"fixture":"explicit independent synthetic millisecond time; not real broker format accuracy"})};
                    let file=l.archive_file(format!("period-{at}.csv"),raw,normalized).unwrap();
                    let review=l.prepare_file(&file.id,vec![Mapping{group:file.groups[0].id.clone(),account:account.clone(),listing:security.listing.clone()}],known).unwrap();
                    let decisions=review.groups.iter().map(|g|FileDecision{batch_id:g.batch_id.clone(),decisions:g.preview.rows.iter().map(|r|RowDecision{candidate_id:r.row.id.clone(),choice:RowChoice::Import,reason:"explicitly reviewed synthetic file execution".into()}).collect()}).collect();
                    l.confirm_file_review(&review.id,decisions,known+1).unwrap();
                    let saved=l.read(&account,known+2).unwrap();let trade=saved.trades.iter().find(|t|t.trade_ms==at).unwrap();
                    assert_eq!(saved.trade_source_locations[&trade.id].file_id,file.id);
                    assert_eq!(l.file_summary(&file.id).unwrap().raw_sha256,file.raw_sha256);
                    continue;
                }
                let trade=l.preview_mapped(Input::Trade{account:account.clone(),side,quantity:d("1"),price:d(price),fee:d(fee),tax:d(tax),trade_ms:at,settlement_ms:at,evidence:format!("independent synthetic period trade at {at}; complete engineering source, not broker certification")},known,None,Some(security.listing.clone())).unwrap();
                l.confirm(&trade.token,known+1).unwrap();
            }
        }
        let source=SourceContract{name:"synthetic endpoint quotes".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:1,to_ms:1000,delay_ms:Some(0)};
        for(at,price,known)in[(190,"110",414),(390,"120",416)]{
            let raw=serde_json::to_vec(&serde_json::json!({"kind":"quote","effective_ms":at,"price":price,"status":"derived_estimate","interval":"tick"})).unwrap();l.archive_market_file(&security.listing,0,"1970-01-01".into(),source.clone(),raw,known).unwrap();
            let mut session=source.clone();session.kind=DataKind::Session;session.coverage=Coverage::Complete;
            let raw=serde_json::to_vec(&serde_json::json!({"kind":"session","effective_ms":at,"status":"trading"})).unwrap();l.archive_market_file(&security.listing,0,"1970-01-01".into(),session,raw,known+1).unwrap();
        }
    }
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"actual capital fund".into(),true,"synthetic permission".into(),true,102).unwrap();
    let statement=|shares:&str,nav:&str,at:i64| serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"CAPITAL001","currency":"USD","scope":"single_fund_position","shares":shares,"nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("100","2",150),true,170).unwrap(); l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    let order=|l:&mut Ledger<TestKeys>,kind,shares:&str,value:&str,nav:&str,at:i64,now:i64| {
        let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind,currency:"USD".into(),amount:if kind==FundOrderKind::Redeem{None}else{Some(d(value))},shares:if kind==FundOrderKind::Subscribe{None}else{Some(d(shares))},order_ms:at,estimate:None,estimate_ms:None,reason:"independent actual units".into(),distribution_ref:None,corrects:None},now).unwrap();
        let v=match &candidate{Preview::Candidate(v)=>v,_=>panic!("candidate")};let id=v.order.id.clone();let fingerprint=v.order.source_fingerprint.clone();
        l.finish_fund_order_preview(&candidate,true,now+1).unwrap();
        let raw=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":shares,"value":value,"nav":nav,"confirmation_ms":at,"nav_ms":at,"disclosure_ms":at,"status":"confirmed"})).unwrap();
        let cf=l.archive_fund_confirmation(&id,"actual-confirmation.json".into(),raw,true,now+2).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,now+3).unwrap();l.finish_fund_order_preview(&cp,true,now+4).unwrap();
        if kind!=FundOrderKind::OpeningPosition {
            if kind==FundOrderKind::Subscribe && mutation==Some(3){return;}
            let mut wire=serde_json::json!({"order_id":id,"confirmation_id":cf.id,"order_source_fingerprint":fingerprint,"confirmation_evidence_fingerprint":cf.raw_sha256,"currency":"USD","source":"independent-bank","source_ref":format!("actual-capital-{at}"),"status":"settled","settlement_ms":at,"actual_amount":value,"fee_amount":"0"});
            if settlement_fees {
                let (actual,fee)=if kind==FundOrderKind::Subscribe {("52","2")} else {("27","1")};
                wire["actual_amount"]=serde_json::json!(actual);wire["fee_amount"]=serde_json::json!(fee);
            }
            if kind==FundOrderKind::Subscribe {match mutation{Some(0)=>wire["fee_amount"]=serde_json::Value::Null,Some(1)=>wire["actual_amount"]=serde_json::json!("51"),Some(2)=>wire["settlement_ms"]=serde_json::json!(at+1),_=>()}}
            let raw=serde_json::to_vec(&wire).unwrap();
            let file=l.archive_fund_settlement(&id,"actual-settlement.json".into(),raw,true,now+5).unwrap();
            let cash=l.prepare_fund_settlement(CashDraft{file_id:file.id,cash_account:account.clone(),choice:Choice::Create{business_order:at as u32,order_domain:"capital-factor-gold".into()},reason:"independent bank principal".into()},now+6).unwrap();l.finish_fund_settlement(&cash,true,now+7).unwrap();
        }
    };
    order(&mut l,FundOrderKind::OpeningPosition,"100","200","2",150,172);
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"complete capital scope".into(),cash_accounts:vec![account.clone()],groups:vec![group],reason:"both actual principal ends".into()},190).unwrap();let scope=l.finish_fund_portfolio_scope(&sp,true,191).unwrap().unwrap();
    order(&mut l,FundOrderKind::Subscribe,"20","50","2.5",250,260);order(&mut l,FundOrderKind::Redeem,"10","28","2.8",300,310);
    if independent {
        use nanfeng_core::research::{SourceReference,bytes_hash};
        use nanfeng_storage::{fund_account_originals::Original,fund_distribution_entitlements::Draft as RightsDraft};
        let group=l.fund_portfolio_inventory().unwrap().groups[0].group.clone();
        let first_doc=serde_json::to_vec(&serde_json::json!({"version":1,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"rights":{"distribution_ref":"independent-capital-rights-320","currency":"USD","amount":"28","effective_ms":"320","fee":"0","tax":"0","source":"independent synthetic gross rights and actual fee/tax dates"}})).unwrap();
        let first=Original{id:format!("{:032x}",800),scope:l.fund_account_original_scope(&fp.id).unwrap(),canonical_source:SourceReference::Archive("capital-gross-rights-320.json".into()),published_ms:320,collected_ms:337,document_sha256:bytes_hash(&first_doc),document:first_doc,archive_extraction:None};
        l.archive_fund_account_original(&fp.id,&first,true,337).unwrap();
        let initial=l.prepare_fund_distribution_entitlement(RightsDraft{statement_id:f.id.clone(),original_id:first.id.clone(),original_sha256:first.document_sha256.clone(),reason:"review initial gross rights before separate cost events".into()},338).unwrap();l.confirm_fund_distribution_entitlement(&initial,true,339).unwrap();
        let document=serde_json::to_vec(&serde_json::json!({"version":3,"supersedes_original_id":first.id,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,
            "cost_events":[{"event_id":"actual-fee-330","kind":"fee","amount":"1","effective_ms":"330"},{"event_id":"actual-tax-332","kind":"tax","amount":"2","effective_ms":"332"}],
            "rights":{"distribution_ref":"independent-capital-rights-320","currency":"USD","amount":"28","effective_ms":"320","fee":"1","tax":"2","fee_effective_ms":"330","tax_effective_ms":"332","source":"independent synthetic gross rights and actual fee/tax dates"}})).unwrap();
        let original=Original{id:format!("{:032x}",801),scope:l.fund_account_original_scope(&fp.id).unwrap(),canonical_source:SourceReference::Archive("capital-rights-320.json".into()),published_ms:332,collected_ms:340,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        l.archive_fund_account_original(&fp.id,&original,true,340).unwrap();
        let rights=l.prepare_fund_distribution_entitlement(RightsDraft{statement_id:f.id.clone(),original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),reason:"review independent gross rights, separate fee/tax dates".into()},341).unwrap();
        l.confirm_fund_distribution_entitlement(&rights,true,342).unwrap();
        let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind:FundOrderKind::ReinvestDividend,currency:"USD".into(),amount:Some(d("25")),shares:None,order_ms:335,estimate:None,estimate_ms:None,reason:"net25 reinvests as10 shares at2.5; gross28 less fee1 tax2".into(),distribution_ref:Some("independent-capital-rights-320".into()),corrects:None},343).unwrap();
        let id=match &candidate{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};l.finish_fund_order_preview(&candidate,true,344).unwrap();
        let raw=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"10","value":"25","nav":"2.5","confirmation_ms":335,"nav_ms":335,"disclosure_ms":335,"status":"confirmed","distribution_ref":"independent-capital-rights-320",
            "distribution_rights":{"distribution_ref":"independent-capital-rights-320","currency":"USD","amount":"28","effective_ms":320,"fee":"1","tax":"2","fee_effective_ms":330,"tax_effective_ms":332,"source":"independent synthetic confirmation matches original rights"}})).unwrap();
        let cf=l.archive_fund_confirmation(&id,"rights-reinvestment.json".into(),raw,true,345).unwrap();let cp=l.prepare_fund_confirmation(&cf.id,346).unwrap();l.finish_fund_order_preview(&cp,true,347).unwrap();
    }
    let f=l.archive_fund(&fp.id,"closing.json".into(),statement(if independent{"120"}else{"110"},"3",350),true,370).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,371).unwrap();
    for (at,rate,known) in [(200,"0.8",420),(250,"0.85",421),(300,"0.87",422),(400,"0.9",423)] {
        let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
    }
    if independent {for(at,rate,known)in[(320,"0.88",424),(330,"0.89",425),(332,"0.895",426),(335,"0.898",427)]{
        let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent actual-date FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
    }}
    let query=r::Query{summary:s::Query{currency:"EUR".into(),at_ms:400,known_ms:450,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:if independent{s::ValuationPolicy::FundEntitlementsV4}else{s::ValuationPolicy::FundAssetsV3},fund_scope:Some(s::FundScopeQuery{id:scope.id,nav_max_age_ms:1000})},from_ms:200};
    let sources=l.portfolio_return_sources(&query).unwrap();
    let choices=sources.flows.iter().map(|flow|r::Choice{id:flow.id.clone(),kind:r::Kind::Settlement,reason:"reviewed both actual principal ends".into()}).collect();
    let preview=l.prepare_portfolio_return(r::Draft{query,choices,points:vec![],reviewed:true,approximate_requested:false,reason:"independent actual capital gold".into()},451).unwrap();
    assert_eq!(preview.report.sources.opening.total,Some(d(if general{"975.2"}else{"960"})));
    if mutation.is_none(){assert_eq!(preview.report.sources.closing.total,Some(d(if independent{"1236.6"}else if settlement_fees{"1209.6"}else if period_trades{"1210.5"}else if general{"1212.3"}else{"1177.2"})));assert_eq!(preview.report.result.money_pnl,Some(d(if independent{"261.4"}else if settlement_fees{"234.4"}else if period_trades{"235.3"}else if general{"237.1"}else{"217.2"})));}
    let sources=&preview.report.sources;let mut refs=std::collections::BTreeSet::from([sources.opening.fingerprint.clone(),sources.closing.fingerprint.clone()]);
    for side in [&sources.opening,&sources.closing] {for row in &side.fund_portfolio.as_ref().unwrap().rows {refs.extend(row.sources.clone());}}
    if independent {refs=preview.period_source_refs.clone().unwrap().into_iter().collect();}
    let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.user_id.clone(),scope_id:sources.closing.fund_portfolio.as_ref().unwrap().scope.id.clone(),source_fingerprint:sources.fingerprint.clone(),from_ms:200,to_ms:400,known_ms:450,declared_ms:453,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"Synthetic complete period with actual subscribe/redeem; not external certification".into()};
    let legacy=if general{Some(l.finish_portfolio_return(&preview,true,452).unwrap().unwrap())}else{None};
    let legacy_bytes=legacy.as_ref().map(|f|serde_json::to_vec(f).unwrap());
    let frozen=l.finish_portfolio_return_with_period_coverage(&preview,true,Some(coverage),453).unwrap().unwrap();let bytes=serde_json::to_vec(&frozen).unwrap();
    let contribution=serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap();let factors=&contribution["mixed_fund_factors"];
    if general {
        let factors=&contribution["general_mixed_factors"];
        if independent {
            // Independent USD cash774+security240+fund120*3=1374; opening1219.
            // NAV=360-200-(50-28)-25=113; gross28, rights fee1/tax2,
            // capital fees2+1: PNL20+113+28-4-2=155.
            // EUR endpoint1374*.9-975.2=261.4. Gross28*.88=24.64,
            // fee=-(2*.85+1*.87+1*.89)=-3.46, tax=-2*.895=-1.79.
            // Fund actual-net-cash boundary stays143.29; cash account118.11.
            assert_eq!(contribution["total_money_contribution"],"261.4");
            let mut draft=preview.report.draft.clone();draft.query.summary.currency="USD".into();
            let np=l.prepare_portfolio_return(draft,454).unwrap();
            assert_eq!(np.report.sources.opening.total,Some(d("1219")));assert_eq!(np.report.sources.closing.total,Some(d("1374")));assert_eq!(np.report.result.money_pnl,Some(d("155")));
            for(component,gold)in[("account:","118.11"),("fund:","143.29")]{assert_eq!(contribution["components"].as_array().unwrap().iter().find(|i|i["component_id"].as_str().unwrap().starts_with(component)).unwrap()["money_contribution"],gold);}
            assert!(factors["issue"].is_null(),"general independent capital fee issue: {}",factors["issue"]);
            for(k,v)in[("price","18"),("nav","101.7"),("dividend","24.64"),("fee","-3.46"),("tax","-1.79"),("fx","122.31"),("total","261.4")]{assert_eq!(factors[k],v,"independent EUR {k}");}
            assert_eq!(factors["accounts"]["total"],"118.11");assert_eq!(factors["funds"]["total"],"143.29");
            let mut nc=frozen.period_coverage.clone().unwrap();nc.source_fingerprint=np.report.sources.fingerprint.clone();nc.declared_ms=455;nc.source_refs=np.period_source_refs.clone().unwrap();
            let nf=l.finish_portfolio_return_with_period_coverage(&np,true,Some(nc),455).unwrap().unwrap();let nr=serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap();
            for(k,v)in[("price","20"),("nav","113"),("dividend","28"),("fee","-4"),("tax","-2"),("fx","0"),("total","155")]{assert_eq!(nr["general_mixed_factors"][k],v,"independent USD {k}");}
            assert_eq!(nr["general_mixed_factors"]["accounts"]["total"],"20");assert_eq!(nr["general_mixed_factors"]["funds"]["total"],"135");
            assert_eq!(frozen.general_factor_version.as_deref(),Some("frozen-general-mixed-factors-v4-independent-entitlements"));
            assert_eq!(factors["funds"]["version"],"frozen-general-fund-component-factors-v4-independent-entitlements");
            assert_eq!(factors["accounts"]["fx"],"100.11");assert_eq!(factors["funds"]["fx_change"],"22.2");
            let valid=l.portfolio_return_contribution(&frozen.id).unwrap().general_mixed_factors.unwrap().funds.unwrap();
            let fund=valid.items.iter().position(|i|i.fund.is_some()).unwrap();let cash=valid.items.iter().position(|i|i.fund.is_none()).unwrap();
            assert_eq!(valid.items[fund].capital_legs.len(),2);assert_eq!(valid.items[cash].capital_legs.len(),2);
            let proof=valid.items[fund].distribution.as_ref().unwrap();assert_eq!(proof.originals.len(),2);assert_eq!(proof.consumptions.len(),1);
            let split=nanfeng_core::distribution_endpoint_factors::calculate_v7(proof,"USD","EUR",200,400,450,d("0.9")).unwrap();
            assert_eq!(split.opening_pending,d("0"));assert_eq!(split.closing_pending,d("0"));assert_eq!(split.consumed,d("25"));assert_eq!(split.shares,d("10"));
            assert_eq!(split.dividend,d("24.64"));assert_eq!(split.fee,d("-0.89"));assert_eq!(split.tax,d("-1.79"));
            assert_eq!(valid.items[cash].total,None);assert_eq!(valid.items[cash].fee,None);
            for mutation in 0..6 {
                let mut report=valid.clone();
                match mutation{0=>report.version="unknown-general-component".into(),1=>report.version="frozen-general-fund-component-factors-v3-settlement-fees".into(),2=>report.items[fund].capital_legs[0].settlement_fee=None,
                    3=>report.items[fund].distribution.as_mut().unwrap().originals[1].publication.rights.fee_effective_ms=Some(331),
                    4=>report.items[fund].distribution.as_mut().unwrap().consumptions[0].consumption.net=d("28"),
                    _=>report.items[cash].capital_legs.clear()}
                let rejected=nanfeng_core::mixed_fund_factors::calculate_fund_components(report,Some(d("143.29")),None);assert!(rejected.issue.is_some(),"mutation {mutation}");assert_eq!(rejected.total,None);assert!(rejected.items.iter().all(|i|i.total.is_none()));
            }
            let nb=serde_json::to_vec(&nf).unwrap();let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
            let backup=l.backup_finance(&root.path().join("independent-backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
            let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&nf,&nr,&nb)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.as_ref().unwrap().id).unwrap()).unwrap(),*legacy_bytes.as_ref().unwrap());drop(l);
            let rr=root.path().join("independent-recovered");let(pending,rp)=nanfeng_storage::financial_recovery::prepare(&rr,&grant,&package,&code,470).unwrap();let(mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&nf,&nr,&nb)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
            let mut l=nanfeng_storage::financial_recovery::open(&rr,&workspace.id,&grant,keys,480).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&nf,&nr,&nb)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.as_ref().unwrap().id).unwrap()).unwrap(),*legacy_bytes.as_ref().unwrap());
            return;
        }
        if settlement_fees {
            // Independent sources: confirmed 20*2.5=50, cash paid52/fee2;
            // confirmed 10*2.8=28, cash received27/fee1. Shares100+20-10=110.
            // USD cash799-52+27=774, securities240, fund330 ->1344; PNL125.
            // EUR opening975.2, closing1344*.9=1209.6 ->234.4.
            let mut draft=preview.report.draft.clone();draft.query.summary.currency="USD".into();
            let np=l.prepare_portfolio_return(draft,454).unwrap();
            assert_eq!(np.report.sources.opening.total,Some(d("1219")));
            assert_eq!(np.report.sources.closing.total,Some(d("1344")));
            assert_eq!(np.report.result.money_pnl,Some(d("125")));
            assert_eq!(contribution["total_money_contribution"],"234.4");
            for(component,expected)in[("account:","118.11"),("fund:","116.29")] {
                let row=contribution["components"].as_array().unwrap().iter().find(|row|row["component_id"].as_str().unwrap().starts_with(component)).unwrap();
                assert_eq!(row["money_contribution"],expected,"actual-net-cash boundary {component}");
            }
            assert!(factors["issue"].is_null(),"nonzero actual fee issue: {}",factors["issue"]);
            // Keep the established actual-net-cash component boundary. The
            // fund owns its fee at actual-day FX:2*.85+1*.87=2.57. Cash carry
            // includes the .13 closing/actual-day fee-rate difference.
            for(key,value)in[("price","18"),("nav","97.2"),("fee","-2.57"),("tax","0"),("fx","121.77"),("total","234.4")]{assert_eq!(factors[key],value,"independent fee EUR {key}");}
            assert_eq!(factors["accounts"]["total"],"118.11");assert_eq!(factors["funds"]["total"],"116.29");
            assert_eq!(frozen.general_factor_version.as_deref(),Some("frozen-general-mixed-factors-v3-settlement-fees"));
            let mut nc=frozen.period_coverage.clone().unwrap();nc.source_fingerprint=np.report.sources.fingerprint.clone();nc.declared_ms=455;
            let ns=&np.report.sources;let mut refs=std::collections::BTreeSet::from([ns.opening.fingerprint.clone(),ns.closing.fingerprint.clone()]);
            for side in [&ns.opening,&ns.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}nc.source_refs=refs.into_iter().collect();
            let nf=l.finish_portfolio_return_with_period_coverage(&np,true,Some(nc),455).unwrap().unwrap();
            let nr=serde_json::to_value(l.portfolio_return_contribution(&nf.id).unwrap()).unwrap();
            for(key,value)in[("price","20"),("nav","108"),("fee","-3"),("tax","0"),("fx","0"),("total","125")]{assert_eq!(nr["general_mixed_factors"][key],value,"independent fee USD {key}");}
            assert_eq!(nr["general_mixed_factors"]["accounts"]["total"],"20");assert_eq!(nr["general_mixed_factors"]["funds"]["total"],"105");
            let valid=l.portfolio_return_contribution(&frozen.id).unwrap().general_mixed_factors.unwrap().funds.unwrap();
            for mutation in 0..5 {
                let mut report=valid.clone();let fund=report.items.iter().position(|i|i.fund.is_some()).unwrap();let cash=report.items.iter().position(|i|i.fund.is_none()).unwrap();
                match mutation{0=>report.items[fund].capital_legs[0].settlement_fee=None,1=>report.items[cash].capital_legs[0].settlement_fee=Some(d("3")),2=>report.version="frozen-general-fund-component-factors-v2".into(),3=>report.items[fund].capital_legs[0].native=d("50"),_=>report.items[fund].capital_legs[0].conversion.request.at_ms=251}
                let rejected=nanfeng_core::mixed_fund_factors::calculate_fund_components(report,Some(d("116.29")),None);assert!(rejected.issue.is_some());assert!(rejected.total.is_none());assert!(rejected.items.iter().all(|i|i.total.is_none()));
            }
            let nb=serde_json::to_vec(&nf).unwrap();let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
            let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
            let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&nf,&nr,&nb)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.as_ref().unwrap().id).unwrap()).unwrap(),*legacy_bytes.as_ref().unwrap());drop(l);
            let rr=root.path().join("recovered");let(pending,rp)=nanfeng_storage::financial_recovery::prepare(&rr,&grant,&package,&code,470).unwrap();let(mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&nf,&nr,&nb)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
            assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
            let mut l=nanfeng_storage::financial_recovery::open(&rr,&workspace.id,&grant,keys,480).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&nf,&nr,&nb)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.as_ref().unwrap().id).unwrap()).unwrap(),*legacy_bytes.as_ref().unwrap());
            return;
        }
        if period_trades {
            // Cash: 799 - 118 + 116 - 50 + 28 = 775; holdings 240,
            // fund 330. USD PNL126 = price23 + NAV108 - fee3 - tax2.
            // EUR endpoint975.2 -> 1210.5: closing-rate changes113.4 + FX121.9.
            assert_eq!(contribution["total_money_contribution"],"235.3");
            assert!(factors["issue"].is_null(),"period trade issue: {}",factors["issue"]);
            for(key,value)in[("price","20.7"),("nav","97.2"),("fee","-2.7"),("tax","-1.8"),("fx","121.9"),("total","235.3")]{assert_eq!(factors[key],value,"independent period {key}");}
            assert_eq!(factors["accounts"]["total"],"116.44");assert_eq!(factors["funds"]["total"],"118.86");
            assert_eq!(factors["accounts"]["trades"].as_array().unwrap().len(),3);
            assert_eq!(factors["accounts"]["costs"].as_array().unwrap().len(),2);
            let mut native_query=preview.report.draft.query.clone();native_query.summary.currency="USD".into();
            let native_preview=l.prepare_portfolio_return(r::Draft{query:native_query,choices:preview.report.draft.choices.clone(),points:vec![],reviewed:true,approximate_requested:false,reason:"independent period trades USD".into()},454).unwrap();
            assert_eq!(native_preview.report.sources.opening.total,Some(d("1219")));assert_eq!(native_preview.report.sources.closing.total,Some(d("1345")));assert_eq!(native_preview.report.result.money_pnl,Some(d("126")));
            let ns=&native_preview.report.sources;let mut refs=std::collections::BTreeSet::from([ns.opening.fingerprint.clone(),ns.closing.fingerprint.clone()]);
            for side in [&ns.opening,&ns.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
            let mut coverage=frozen.period_coverage.clone().unwrap();coverage.source_fingerprint=ns.fingerprint.clone();coverage.source_refs=refs.into_iter().collect();coverage.declared_ms=455;
            let native_frozen=l.finish_portfolio_return_with_period_coverage(&native_preview,true,Some(coverage),455).unwrap().unwrap();
            let native_contribution=serde_json::to_value(l.portfolio_return_contribution(&native_frozen.id).unwrap()).unwrap();
            for(key,value)in[("price","23"),("nav","108"),("fee","-3"),("tax","-2"),("fx","0"),("total","126")]{assert_eq!(native_contribution["general_mixed_factors"][key],value,"independent period USD {key}");}
            let native_bytes=serde_json::to_vec(&native_frozen).unwrap();let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
            let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
            let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&native_frozen,&native_contribution,&native_bytes)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.as_ref().unwrap().id).unwrap()).unwrap(),*legacy_bytes.as_ref().unwrap());drop(l);
            let recovery_root=root.path().join("recovered");let(pending,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&code,470).unwrap();let(mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&native_frozen,&native_contribution,&native_bytes)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
            assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.as_ref().unwrap().id).unwrap()).unwrap(),*legacy_bytes.as_ref().unwrap());
            assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
            let mut l=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,keys,480).unwrap();
            for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&native_frozen,&native_contribution,&native_bytes)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);}
            assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
            return;
        }
        if mutation.is_some() {
            assert!(!factors["issue"].is_null());assert!(factors["total"].is_null());assert!(factors["nav"].is_null());assert!(factors["fx"].is_null());return;
        }
        assert_eq!(contribution["total_money_contribution"],"237.1");
        assert!(factors["issue"].is_null(),"general capital issue: {}",factors["issue"]);
        for(key,value)in[("price","18"),("nav","97.2"),("fx","121.9"),("total","237.1")]{assert_eq!(factors[key],value,"independent {key}");}
        assert_eq!(factors["accounts"]["total"],"118.24");assert_eq!(factors["funds"]["total"],"118.86");
        assert_eq!(frozen.general_factor_version.as_deref(),Some("frozen-general-mixed-factors-v2-capital-boundaries"));
        let boundary=factors["funds"]["items"].as_array().unwrap().iter().find(|i|i["fund"].is_null()).unwrap();
        assert!(boundary["total"].is_null());assert!(boundary["nav_change"].is_null());assert!(boundary["fx_change"].is_null());
        assert_eq!(boundary["capital_legs"].as_array().unwrap().len(),2,"cash counterparts retained as actual proofs, not another subtotal");
        let valid=l.portfolio_return_contribution(&frozen.id).unwrap().general_mixed_factors.unwrap().funds.unwrap();
        for mutation in 0..8 {
            let mut report=valid.clone();let fund=report.items.iter().position(|i|i.fund.is_some()).unwrap();let cash=report.items.iter().position(|i|i.fund.is_none()).unwrap();
            match mutation {
                0=>{report.items[cash].capital_legs.pop();},
                1=>report.items[cash].capital_legs[0].receipt_source="foreign receipt".into(),
                2=>report.items[fund].capital_legs[0].native=d("51"),
                3=>report.items[cash].capital_legs[0].conversion.request.owner="22222222222222222222222222222222".into(),
                4=>report.items[fund].capital_legs[0].share_delta=d("21"),
                5=>report.items[fund].closing.units=Some(d("111")),
                6=>report.items[cash].capital_legs[0].conversion.amount=Some(d("-99")),
                _=>report.version="frozen-fund-cash-factors-v2".into(),
            }
            let rejected=nanfeng_core::mixed_fund_factors::calculate_fund_components(report,Some(d("118.86")),None);
            assert!(rejected.issue.is_some());assert!(rejected.total.is_none());assert!(rejected.items.iter().all(|i|i.total.is_none()));
        }
        assert!(nanfeng_core::mixed_fund_factors::calculate(valid,Some(d("118.86")),None).issue.is_some(),"new component version never enters legacy whole-scope path");
        let legacy=legacy.as_ref().unwrap();let legacy_bytes=legacy_bytes.as_ref().unwrap();
        assert!(legacy.general_factor_version.is_none());assert!(!String::from_utf8(legacy_bytes.clone()).unwrap().contains("general_factor_version"));
        assert!(l.portfolio_return_contribution(&legacy.id).unwrap().general_mixed_factors.is_none());
        let mut native_draft=preview.report.draft.clone();native_draft.query.summary.currency="USD".into();
        let native_preview=l.prepare_portfolio_return(native_draft,454).unwrap();
        assert_eq!(native_preview.report.sources.opening.total,Some(d("1219")));assert_eq!(native_preview.report.sources.closing.total,Some(d("1347")));assert_eq!(native_preview.report.result.money_pnl,Some(d("128")));
        let mut native_coverage=frozen.period_coverage.clone().unwrap();native_coverage.source_fingerprint=native_preview.report.sources.fingerprint.clone();native_coverage.declared_ms=455;
        let ns=&native_preview.report.sources;let mut refs=std::collections::BTreeSet::from([ns.opening.fingerprint.clone(),ns.closing.fingerprint.clone()]);
        for side in [&ns.opening,&ns.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}native_coverage.source_refs=refs.into_iter().collect();
        let native_frozen=l.finish_portfolio_return_with_period_coverage(&native_preview,true,Some(native_coverage),455).unwrap().unwrap();
        let native_contribution=serde_json::to_value(l.portfolio_return_contribution(&native_frozen.id).unwrap()).unwrap();
        for(key,value)in[("price","20"),("nav","108"),("fx","0"),("total","128")]{assert_eq!(native_contribution["general_mixed_factors"][key],value,"independent USD {key}");}
        let native_bytes=serde_json::to_vec(&native_frozen).unwrap();
        let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
        let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
        let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
        for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&native_frozen,&native_contribution,&native_bytes)]{
            assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);
        }assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),*legacy_bytes);drop(l);
        let recovery_root=root.path().join("recovered");let(pending,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&code,470).unwrap();let(mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
        for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&native_frozen,&native_contribution,&native_bytes)]{
            assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);
        }
        assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),*legacy_bytes);
        assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
        let mut l=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,keys,480).unwrap();
        for(f,expected,raw)in[(&frozen,&contribution,&bytes),(&native_frozen,&native_contribution,&native_bytes)]{
            assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&f.id).unwrap()).unwrap(),*raw);
        }
        assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
        assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),*legacy_bytes);
        return;
    }
    if let Some(mutation)=mutation{assert!(factors["total"].is_null());assert!(factors["nav_change"].is_null());assert!(factors["fx_change"].is_null());assert_eq!(factors["issue"],match mutation{0|1=>"mixed_capital_source_invalid",2=>"mixed_period_fund_confirmation_present",_=>"mixed_period_economic_flow_present"});return;}
    assert_eq!(factors["nav_change"],"97.2","actual principal must be excluded from NAV return");assert_eq!(factors["fx_change"],"120");assert_eq!(factors["total"],"217.2");
    let items=factors["items"].as_array().unwrap();let fund=items.iter().find(|i|!i["fund"].is_null()).unwrap();
    assert_eq!(fund["nav_change"],"97.2");assert_eq!(fund["fx_change"],"21.66");assert_eq!(fund["total"],"118.86");assert_eq!(fund["capital_legs"].as_array().unwrap().len(),2);
    let cash=items.iter().find(|i|i["fund"].is_null()).unwrap();assert_eq!(cash["nav_change"],"0");assert_eq!(cash["fx_change"],"98.34");
    let valid=l.portfolio_return_contribution(&frozen.id).unwrap().mixed_fund_factors.unwrap();
    for mutation in 0..8 {
        let mut report=valid.clone();let index=report.items.iter().position(|i|i.fund.is_some()).unwrap();
        match mutation {
            0=>report.items[index].capital_legs.pop().map(|_|()).unwrap(),
            1=>report.items[index].capital_legs[0].native=d("51"),
            2=>report.items[index].capital_legs[0].conversion.request.owner="22222222222222222222222222222222".into(),
            3=>report.items[index].capital_legs[0].at_ms=200,
            4=>report.items[index].capital_legs[0].share_delta=d("21"),
            5=>report.items[index].capital_legs[0].conversion.amount=Some(d("99")),
            6=>report.items[index].closing.units=Some(d("111")),
            _=>report.version="frozen-fund-cash-factors-v1".into(),
        }
        let rejected=nanfeng_core::mixed_fund_factors::calculate(report,Some(d("217.2")),None);
        assert!(rejected.issue.is_some());assert!(rejected.total.is_none());assert!(rejected.items.iter().all(|i|i.total.is_none() && i.nav_change.is_none() && i.fx_change.is_none()));
    }
    let mut native_draft=preview.report.draft.clone();native_draft.query.summary.currency="USD".into();
    let native_preview=l.prepare_portfolio_return(native_draft,454).unwrap();let native_sources=&native_preview.report.sources;
    let mut native_coverage=frozen.period_coverage.clone().unwrap();native_coverage.source_fingerprint=native_sources.fingerprint.clone();native_coverage.declared_ms=455;
    let mut refs=std::collections::BTreeSet::from([native_sources.opening.fingerprint.clone(),native_sources.closing.fingerprint.clone()]);
    for side in [&native_sources.opening,&native_sources.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
    native_coverage.source_refs=refs.into_iter().collect();let native_frozen=l.finish_portfolio_return_with_period_coverage(&native_preview,true,Some(native_coverage),455).unwrap().unwrap();
    let native_contribution=serde_json::to_value(l.portfolio_return_contribution(&native_frozen.id).unwrap()).unwrap();let native=&native_contribution["mixed_fund_factors"];
    assert_eq!(native["nav_change"],"108");assert_eq!(native["fx_change"],"0");assert_eq!(native["total"],"108");
    assert!(native["items"][0]["capital_legs"][0]["conversion"]["rate"].is_null());
    let native_bytes=serde_json::to_vec(&native_frozen).unwrap();
    let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();drop(l);
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&native_frozen.id).unwrap()).unwrap(),native_contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&native_frozen.id).unwrap()).unwrap(),native_bytes);drop(l);
    let recovery_root=root.path().join("recovered");let (pending,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&code,470).unwrap();let (mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
    assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));drop(l);
    let mut l=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,keys,480).unwrap();assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
    assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&native_frozen.id).unwrap()).unwrap(),native_contribution);assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&native_frozen.id).unwrap()).unwrap(),native_bytes);
}
