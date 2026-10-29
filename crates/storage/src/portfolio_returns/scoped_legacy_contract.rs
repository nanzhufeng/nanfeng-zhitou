//! A complete historical-schema freeze fixture, not a production-data sample.
use super::*;
use crate::{credentials::CredentialError,ledger_workflow::Input,vault::DatabaseKey};
use std::{collections::HashMap,sync::{Arc,Mutex}};
#[derive(Default)]
struct Keys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for Keys {
    fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{
        let mut keys=self.0.lock().unwrap();
        if keys.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}
        let mut bytes=[0;32];getrandom::fill(&mut bytes).unwrap();keys.insert(id.to_string(),bytes);
        Ok(DatabaseKey::from_bytes(bytes))
    }
    fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{
        self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)
    }
}
#[test]
fn complete_legacy_freeze_keeps_original_bytes_and_audit_after_new_cash_and_reopen(){
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let path=root.path().join("legacy-freeze");std::fs::create_dir(&path).unwrap();
    let p=crate::identity_workspace::Profile{authority:"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),user_id:"11111111111111111111111111111111".into(),
        username:"synthetic-legacy".into(),email:"synthetic@example.test".into(),device_id:"dddddddddddddddddddddddddddddddd".into(),
        device_label:"synthetic".into(),verified_ms:100,expires_ms:200};
    let mut cache=crate::identity_workspace::IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let session=nanfeng_core::auth::AuthenticatedSession::new(p.user_id.clone(),crate::identity_workspace::ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();
    let grant=cache.save_verified(&p,"synthetic",&session).unwrap();
    let mut ledger=Ledger::open_identity(&path,keys.clone(),&grant).unwrap();
    let d=|v:&str|v.parse().unwrap();
    let p=ledger.preview(Input::Account{label:"legacy cash".into(),opening:d("1000"),opening_ms:10,evidence:"synthetic".into()},20).unwrap();
    let account=ledger.confirm(&p.token,21).unwrap().result.account.id;
    let p=ledger.prepare_fund_portfolio_scope(crate::fund_portfolio::Draft{label:"legacy scope".into(),cash_accounts:vec![account.clone()],groups:vec![],reason:"synthetic legacy schema".into()},30).unwrap();
    let scope=ledger.finish_fund_portfolio_scope(&p,true,31).unwrap().unwrap();
    let query=Query{from_ms:100,summary:summary::Query{currency:"USD".into(),at_ms:150,known_ms:200,market_offset:0,
        market_max_age:1000,fx_max_age:1000,valuation_policy:summary::ValuationPolicy::FundAssetsV3,
        fund_scope:Some(summary::FundScopeQuery{id:scope.id,nav_max_age_ms:1000})}};
    let mut cursor=summary::capture(ledger.vault.database(),&ledger.owner,true).unwrap();
    cursor.corporate_actions=None;
    let sources=source(ledger.vault.database(),&ledger.owner,&query,&cursor).unwrap();
    assert!(sources.closing.rows[0].security_positions.is_none());
    let draft=Draft{query,choices:vec![],points:vec![],reviewed:true,approximate_requested:true,reason:"complete old-schema cash fixture".into()};
    let (proofs,issues)=fee_tax_proofs(ledger.vault.database(),&ledger.owner,&draft,&sources);
    let report=calculate(&draft,sources,proofs,issues,Some(nanfeng_core::strict_xirr::VERSION)).unwrap();
    assert_eq!(report.result.xirr.algorithm,nanfeng_core::strict_xirr::VERSION);
    assert_eq!(report.result.money_pnl,Some(d("0")));
    let frozen=Frozen{id:"00000000000000000000000000029001".into(),owner:ledger.owner.clone(),created_ms:201,report,period_coverage:None,contribution_version:None,general_factor_version:None};
    mixed_fund_endpoint_contribution_contract(&frozen);
    paired_component_version_contract(&frozen);
    let raw=bytes(&frozen).unwrap();
    let wire=String::from_utf8(raw.clone()).unwrap();
    assert!(!wire.contains("corporate_actions"));assert!(!wire.contains("security_positions"));
    ledger.vault.database().write(|tx|{tx.execute("INSERT INTO identity_portfolio_return_reports VALUES(?1,?2,?3,?4)",params![frozen.id,frozen.owner,raw,bytes_hash(&raw)])?;Ok(())}).unwrap();
    let before=audit(ledger.vault.database(),&ledger.owner).unwrap();
    assert_eq!(bytes(&ledger.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),raw);
    let contribution=ledger.portfolio_return_contribution(&frozen.id).unwrap();
    assert!(!wire.contains("general_factor_version"));
    assert!(contribution.general_mixed_factors.is_none());
    let mut future = frozen.clone();
    future.general_factor_version = Some("unknown-future-general-version".into());
    let rejected = general_factors::calculate(ledger.vault.database(), &future, &contribution).unwrap();
    assert_eq!(rejected.issue.as_deref(), Some("general_mixed_version_unknown"));
    assert!(rejected.total.is_none() && rejected.accounts.is_none() && rejected.funds.is_none());
    assert_eq!(contribution.total_money_contribution,Some(d("0")));
    assert_eq!(contribution.security_pnl.as_ref().unwrap().issue.as_deref(),Some("security_frozen_prefix_missing"));
    assert!(contribution.security_reporting.as_ref().unwrap().issue.is_some());
    let p=ledger.preview(Input::Cash{account,amount:d("25"),effective_ms:120,order:1,evidence:"later recorded correction".into()},300).unwrap();
    ledger.confirm(&p.token,301).unwrap();
    assert_eq!(audit(ledger.vault.database(),&ledger.owner).unwrap(),before);
    drop(ledger);let mut reopened=Ledger::open_identity(&path,keys,&grant).unwrap();
    assert_eq!(audit(reopened.vault.database(),&reopened.owner).unwrap(),before);
    assert_eq!(bytes(&reopened.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),raw);
    assert_eq!(reopened.portfolio_return_contribution(&frozen.id).unwrap(),contribution);
}

fn paired_component_version_contract(base: &Frozen) {
    let d = |v: &str| v.parse::<D>().unwrap();
    let mut f = base.clone();
    for side in [&mut f.report.sources.opening, &mut f.report.sources.closing] {
        let mut second = side.rows[0].clone();
        second.account = "synthetic-other-account".into();
        side.rows.push(second);
    }
    f.report.sources.closing.rows[0].cash = Some(d("900"));
    f.report.sources.closing.rows[0].converted_cash.as_mut().unwrap().amount = Some(d("900"));
    f.report.sources.closing.rows[1].cash = Some(d("1100"));
    f.report.sources.closing.rows[1].converted_cash.as_mut().unwrap().amount = Some(d("1100"));
    for (id, amount, index, other) in [("debit", "-100", 0, "credit"), ("credit", "100", 1, "debit")] {
        f.report.sources.flows.push(Flow { id: id.into(), owner: f.owner.clone(),
            account: f.report.sources.closing.rows[index].account.clone(), currency: "USD".into(),
            amount: d(amount), converted: Some(d(amount)), at_ms: 125, order: 1, order_domain: "synthetic".into(),
            source: "synthetic paired principal".into(), fixed_external: None, proof: None });
        f.report.draft.choices.push(Choice { id: id.into(), kind: Kind::Pair { other: other.into(),
            zero_fees_confirmed: true, fee_tax: None }, reason: "independent exact pair".into() });
    }
    let legacy_bytes = bytes(&f).unwrap();
    let old = contribution(&f);
    assert_eq!(old.version, nanfeng_core::contribution_attribution::VERSION);
    assert_eq!(old.components[0].money_contribution, Some(d("-100")));
    assert_eq!(old.components[1].money_contribution, Some(d("100")));
    assert_eq!(bytes(&f).unwrap(), legacy_bytes);
    f.contribution_version = Some(PAIRED_CONTRIBUTION_VERSION.into());
    let new = contribution(&f);
    assert_eq!(new.version, PAIRED_CONTRIBUTION_VERSION);
    assert!(new.components.iter().all(|c| c.money_contribution == Some(d("0"))));
    f.contribution_version = Some("unknown-future-version".into());
    assert!(contribution(&f).total_money_contribution.is_none());
}

// Synthetic historical-schema receipts are constructed explicitly; this is
// not evidence for old released or real-user receipts. Public reads/audit and
// close/reopen must preserve the original bytes and original failed results.
#[test]
fn single_sign_upgrade_replays_synthetic_v1_v2_freeze_bytes_and_rejects_unknown_versions() {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(Keys::default());
    let path=root.path().join("versioned-freeze"); std::fs::create_dir(&path).unwrap();
    let p=crate::identity_workspace::Profile {authority:"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        user_id:"11111111111111111111111111111111".into(),username:"synthetic-versioned".into(),
        email:"synthetic@example.test".into(),device_id:"dddddddddddddddddddddddddddddddd".into(),
        device_label:"synthetic".into(),verified_ms:100,expires_ms:200};
    let mut cache=crate::identity_workspace::IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let session=nanfeng_core::auth::AuthenticatedSession::new(p.user_id.clone(),crate::identity_workspace::ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();
    let grant=cache.save_verified(&p,"synthetic",&session).unwrap();
    let mut ledger=Ledger::open_identity(&path,keys.clone(),&grant).unwrap();
    let d=|v:&str|v.parse::<D>().unwrap(); let day=86_400_000i64;
    let p=ledger.preview_mapped(Input::Account {label:"old cash".into(),opening:d("100"),opening_ms:50,
        evidence:"synthetic old opening".into()},101,Some("CNY".into()),None).unwrap();
    let account=ledger.confirm(&p.token,102).unwrap().result.account.id;
    let p=ledger.prepare_fund_portfolio_scope(crate::fund_portfolio::Draft {label:"old scope".into(),
        cash_accounts:vec![account.clone()],groups:vec![],reason:"synthetic historical scope".into()},103).unwrap();
    let scope=ledger.finish_fund_portfolio_scope(&p,true,104).unwrap().unwrap();
    for at in [day,365*day] {
        let p=ledger.preview(Input::Cash {account:account.clone(),amount:d("10"),effective_ms:at,
            order:1,evidence:"synthetic old cash".into()},at+10).unwrap(); ledger.confirm(&p.token,at+11).unwrap();
    }
    let query=Query {from_ms:100,summary:summary::Query {currency:"CNY".into(),at_ms:365*day+100,
        known_ms:365*day+200,market_offset:480,market_max_age:day,fx_max_age:day,
        valuation_policy:summary::ValuationPolicy::FundAssetsV3,
        fund_scope:Some(summary::FundScopeQuery {id:scope.id,nav_max_age_ms:day})}};
    let sources=ledger.portfolio_return_sources(&query).unwrap();
    let draft=Draft {query,choices:sources.flows.iter().map(|f|Choice {id:f.id.clone(),
        kind:if f.at_ms==day {Kind::External} else {Kind::Within {category:IncomeExpense::Interest,
            source_ref:"synthetic old interest".into(),not_transfer_confirmed:true}},reason:"old review".into()}).collect(),
        points:vec![],reviewed:true,approximate_requested:false,reason:"explicit old freeze fixture".into()};
    assert!(calculate(&draft,sources.clone(),vec![],vec![],Some("unknown-xirr-v99")).is_err());
    let mut originals=vec![];
    for (n,algorithm,bits) in [(1,nanfeng_core::strict_xirr::VERSION,127),(2,nanfeng_core::strict_xirr::ENDPOINT_VERSION,65536)] {
        let report=calculate(&draft,sources.clone(),vec![],vec![],Some(algorithm)).unwrap();
        assert_eq!(report.result.xirr.algorithm,algorithm); assert_eq!(report.result.xirr.maximum_integer_bits,bits);
        assert_eq!(report.result.xirr.status,nanfeng_core::strict_xirr::StrictXirrStatus::NotAvailable {reason:"irregular_date_polynomial_degree_limit".into()});
        let frozen=Frozen {id:format!("{n:032x}"),owner:ledger.owner.clone(),created_ms:365*day+201+n,report,period_coverage:None,contribution_version:None,general_factor_version:None};
        let raw=bytes(&frozen).unwrap();
        ledger.vault.database().write(|tx| {tx.execute("INSERT INTO identity_portfolio_return_reports VALUES(?1,?2,?3,?4)",
            params![frozen.id,frozen.owner,raw,bytes_hash(&raw)])?;Ok(())}).unwrap();
        originals.push((frozen.id,raw));
    }
    audit(ledger.vault.database(),&ledger.owner).unwrap();
    let preview=ledger.prepare_portfolio_return(draft,365*day+300).unwrap();
    assert_eq!(preview.report.result.xirr.algorithm,nanfeng_core::strict_xirr::SINGLE_SIGN_VERSION);
    assert!(matches!(preview.report.result.xirr.status,nanfeng_core::strict_xirr::StrictXirrStatus::Unique {..}));
    ledger.finish_portfolio_return(&preview,true,365*day+301).unwrap().unwrap();
    for (id,raw) in &originals {assert_eq!(&bytes(&ledger.portfolio_return_by_id(id).unwrap()).unwrap(),raw);}
    drop(ledger); let mut ledger=Ledger::open_identity(&path,keys,&grant).unwrap();
    audit(ledger.vault.database(),&ledger.owner).unwrap();
    for (id,raw) in originals {assert_eq!(bytes(&ledger.portfolio_return_by_id(&id).unwrap()).unwrap(),raw);}
}

// Adapter contract: the ledger-account value stays 1000, while an independent
// fund changes 4 -> 6 USD. The fund must contribute 2, not silently disappear.
fn mixed_fund_endpoint_contribution_contract(base: &Frozen) {
    use nanfeng_core::{fund_nav::FundNavResolution,fx_reporting::{Conversion,ConversionRequest,ConversionStatus}};
    let d=|v:&str|v.parse::<D>().unwrap();
    let mut frozen=base.clone();
    for (source,amount,nav,at_ms) in [(&mut frozen.report.sources.opening,"4","2",100),(&mut frozen.report.sources.closing,"6","3",150)] {
        let funds=source.fund_portfolio.as_mut().unwrap();
        funds.rows.push(crate::fund_portfolio::Row {
            group:crate::fund_portfolio::Group{id:"independent-fund".into(),account:"fund-account".into(),catalog:"catalog".into(),fund:"fund".into(),label:"synthetic fund".into(),fund_code:"MIXED".into(),anchor:"statement".into(),explicit_account:true},
            sources:vec!["frozen-statement".into()],currency:Some("CNY".into()),confirmed_shares:Some(d("10")),value:Some(d(if amount=="4" {"20"} else {"30"})),pending_distribution:None,
            nav:FundNavResolution::Official{observation_id:format!("nav-{at_ms}"),nav:d(nav),nav_date_ms:at_ms,disclosure_date_ms:at_ms},
            converted:Some(Conversion{request:ConversionRequest{owner:frozen.owner.clone(),base:"CNY".into(),quote:"USD".into(),amount:d(if amount=="4" {"20"} else {"30"}),at_ms,known_ms:200,max_age_ms:1000},native_amount:d(if amount=="4" {"20"} else {"30"}),amount:Some(d(amount)),rate:Some(d("0.2")),status:ConversionStatus::Direct,observation_ids:vec![format!("fx-{at_ms}")],context_ids:vec![],currency_path:vec![],legs:vec![],issue:None}),issues:vec![],
        });
        source.total=Some(d(if amount=="4" {"1004"} else {"1006"}));
    }
    frozen.report.result.money_pnl=Some(d("2"));
    let before=bytes(&frozen).unwrap();
    let result=contribution(&frozen);
    assert_eq!(result.total_money_contribution,Some(d("2")));
    assert_eq!(result.components.iter().find(|r|r.component_id=="fund:independent-fund").unwrap().money_contribution,Some(d("2")));
    assert_eq!(bytes(&frozen).unwrap(),before);
    fund_settlement_component_boundaries(&frozen);
    // Equal totals cannot certify an unallocated fund settlement component.
    let mut settlement=frozen.clone();
    settlement.report.sources.flows.push(Flow{owner:settlement.owner.clone(),id:"settlement-cash".into(),account:base.report.sources.opening.rows[0].account.clone(),currency:"USD".into(),amount:d("-10"),converted:Some(d("-10")),at_ms:125,order:1,order_domain:"synthetic".into(),source:"synthetic exact fund settlement".into(),fixed_external:Some(false),proof:Some("fund-settlement:synthetic".into())});
    let rejected=contribution(&settlement);
    assert!(rejected.total_money_contribution.is_none());
    assert!(rejected.components.iter().all(|c|c.issue.as_deref()==Some("fund_contribution_flow_allocation_unproven")));
    for source in [&mut frozen.report.sources.opening,&mut frozen.report.sources.closing] {
        let funds=source.fund_portfolio.as_mut().unwrap();funds.scope.groups.push(funds.rows[0].group.clone());
    }
    // Missing endpoint FX is Unknown, never zero or current-source substitution.
    frozen.report.sources.closing.fund_portfolio.as_mut().unwrap().rows[0].converted=None;
    assert!(contribution(&frozen).total_money_contribution.is_none());
    frozen.report.sources.closing.fund_portfolio.as_mut().unwrap().rows.clear();
    assert!(contribution(&frozen).total_money_contribution.is_none());
    frozen.report.sources.opening.fund_portfolio.as_mut().unwrap().rows.clear();
    frozen.report.result.money_pnl=Some(d("0"));
    assert!(contribution(&frozen).total_money_contribution.is_none());
    let mut mismatch=base.clone();mismatch.report.result.money_pnl=Some(d("1"));
    assert!(contribution(&mismatch).total_money_contribution.is_none());
}

// Independent adapter golden values: purchase adds 20 of assets, debits 22
// including fee 2. Cash contributes 0, fund -2, total -2; a fund-only scope
// receives external 22 without inventing an unselected cash component.
fn fund_settlement_component_boundaries(base: &Frozen) {
    use nanfeng_core::{events::{Action,CashFact,Evidence,NewEvent,RecordedEvent},fund_orders::{FundOrder,FundOrderConfirmation,FundOrderKind},fund_settlements::{SettlementAmounts,SettlementWire}};
    use crate::fund_settlements::{Receipt,Preview,SourceFile,Draft as SettlementDraft,Choice as SettlementChoice};
    let d=|v:&str|v.parse::<D>().unwrap();
    let mut f=base.clone();
    let account=f.report.sources.opening.rows[0].account.clone();
    let group=f.report.sources.opening.fund_portfolio.as_ref().unwrap().rows[0].group.clone();
    for source in [&mut f.report.sources.opening,&mut f.report.sources.closing] {
        source.fund_portfolio.as_mut().unwrap().scope.groups=vec![group.clone()];
    }
    f.report.sources.closing.rows[0].converted_cash.as_mut().unwrap().amount=Some(d("978"));
    f.report.sources.closing.fund_portfolio.as_mut().unwrap().rows[0].converted.as_mut().unwrap().amount=Some(d("24"));
    f.report.result.money_pnl=Some(d("-2"));
    let context=AccountContext{owner:f.owner.clone(),account:account.clone(),currency:"USD".into()};
    let order=FundOrder{id:"order".into(),owner:f.owner.clone(),account:group.account.clone(),catalog:group.catalog.clone(),fund:group.fund.clone(),currency:"USD".into(),profile_id:None,profile_capability:None,kind:FundOrderKind::Subscribe,requested_amount:Some(d("20")),requested_shares:None,estimated_value:None,estimate_as_of_ms:None,order_date_ms:110,disclosure_date_ms:None,source:"synthetic".into(),source_dedup:"unique".into(),source_fingerprint:"a".repeat(64),reverses:None};
    let confirmation=FundOrderConfirmation{id:"confirmation".into(),order_id:order.id.clone(),confirmed_shares:Some(d("10")),confirmed_value:Some(d("20")),confirmed_nav:Some(d("2")),confirmation_date_ms:120,nav_date_ms:Some(120),disclosure_date_ms:120,evidence_fingerprint:"b".repeat(64),official:false,reviewer:Some(f.owner.clone())};
    let wire=SettlementWire{order_id:order.id.clone(),confirmation_id:confirmation.id.clone(),order_source_fingerprint:order.source_fingerprint.clone(),confirmation_evidence_fingerprint:confirmation.evidence_fingerprint.clone(),currency:"USD".into(),source:"synthetic-bank".into(),source_ref:"debit-1".into(),status:"settled".into(),settlement_ms:Some(125),actual_amount:Some(d("22")),fee_amount:Some(d("2")),split:None,merge:None};
    let cash_record=RecordedEvent{data_version:1,event:NewEvent{id:"cash-debit".into(),evidence:Evidence{source:"synthetic".into(),natural_key:"debit-1".into(),version:"v1".into(),raw:vec![]},action:Action::Record{fact:CashFact{amount:d("-22"),currency:"USD".into(),effective_ms:125,order:1,order_domain:"bank".into()}}},root:"cash-debit".into(),root_source:"synthetic".into(),root_key:"debit-1".into(),revision:0,seq:1,recorded_ms:130};
    let receipt=Receipt{preview:Preview{id:"receipt".into(),owner:f.owner.clone(),file:SourceFile{id:"file".into(),owner:f.owner.clone(),order_id:order.id.clone(),name:"synthetic.json".into(),raw:vec![],raw_sha256:"c".repeat(64),received_ms:130,local_use_declared:true,wire:Some(wire),issues:vec![]},order,confirmation,context:context.clone(),draft:SettlementDraft{file_id:"file".into(),cash_account:account.clone(),choice:SettlementChoice::Link{cash_event_id:"cash-debit".into()},reason:"synthetic reviewed".into()},amounts:SettlementAmounts{confirmed_amount:d("20"),actual_amount:d("22"),cash_amount:d("-22"),fee_amount:Some(d("2")),difference_from_confirmation:d("2"),unexplained_difference:Some(d("0")),settlement_ms:125,confirmation_ms:120,cash_account_flow:nanfeng_core::cash_analysis::FlowKind::External,portfolio_flow:nanfeng_core::cash_analysis::FlowKind::Uncertain},cash_basis:"basis".into(),prepared_ms:131},cash_record,recorded_ms:132};
    f.report.sources.flows=vec![Flow{id:"cash-debit".into(),owner:f.owner.clone(),account:account.clone(),currency:"USD".into(),amount:d("-22"),converted:Some(d("-22")),at_ms:125,order:1,order_domain:"bank".into(),source:serde_json::to_string(&receipt.cash_record).unwrap(),fixed_external:Some(false),proof:Some("fund-settlement:receipt".into())}];
    f.report.draft.choices=vec![Choice{id:"cash-debit".into(),kind:Kind::Settlement,reason:"reviewed".into()}];
    let allocate=|f:&Frozen,rs:&[Receipt]|allocate_fund_contribution_legs(f,rs,|_,amount,_|Some(amount),&f.report.sources.closing.fund_portfolio.as_ref().unwrap().scope);
    let before=bytes(&f).unwrap();
    let result=contribution_with_fund_legs(&f,allocate(&f,&[receipt.clone()]));
    assert_eq!(result.total_money_contribution,Some(d("-2")));
    assert_eq!(result.components[0].money_contribution,Some(d("0")));
    assert_eq!(result.components[1].money_contribution,Some(d("-2")));
    assert_eq!(result.request.components[0].external_flows[0].amount,d("-22"));
    assert_eq!(result.request.components[1].external_flows[0].amount,d("22"));
    assert_eq!(bytes(&f).unwrap(),before);
    assert!(allocate(&f,&[]).is_err());
    let mut wrong=f.clone();wrong.report.sources.flows[0].amount=d("-21");assert!(allocate(&wrong,&[receipt.clone()]).is_err());
    let mut wrong=f.clone();wrong.report.sources.flows[0].source="wrong source".into();assert!(allocate(&wrong,&[receipt.clone()]).is_err());
    let mut wrong=receipt.clone();wrong.preview.order.owner="other".into();assert!(allocate(&f,&[wrong]).is_err());
    assert!(allocate_fund_contribution_legs(&f,&[receipt.clone()],|_,_,_|None,&f.report.sources.closing.fund_portfolio.as_ref().unwrap().scope).is_err());
    let mut merged=receipt.clone();
    merged.preview.amounts.actual_amount=d("11");merged.preview.amounts.fee_amount=Some(d("1"));
    let wire=merged.preview.file.wire.as_mut().unwrap();wire.actual_amount=Some(d("11"));wire.fee_amount=Some(d("1"));
    wire.merge=Some(nanfeng_core::fund_settlements::SettlementMerge{allocation_index:1,allocation_count:2,cash_source:"bank".into(),cash_source_ref:"one-debit".into(),total_actual_amount:d("22"),total_fee_amount:Some(d("2"))});
    let mut second=merged.clone();second.preview.id="receipt-2".into();second.preview.order.id="order-2".into();second.preview.order.fund="fund-2".into();second.preview.file.wire.as_mut().unwrap().merge.as_mut().unwrap().allocation_index=2;
    // Two allocations share one bank debit but have distinct original row
    // locators. Reusing the first locator is correctly rejected by the gate.
    second.preview.file.wire.as_mut().unwrap().source_ref="debit-allocation-2".into();
    second.preview.file.id="file-2".into(); second.preview.file.order_id=second.preview.order.id.clone();
    second.preview.draft.file_id=second.preview.file.id.clone();
    second.preview.confirmation.id="confirmation-2".into(); second.preview.confirmation.order_id=second.preview.order.id.clone();
    second.preview.file.wire.as_mut().unwrap().order_id=second.preview.order.id.clone();
    second.preview.file.wire.as_mut().unwrap().confirmation_id=second.preview.confirmation.id.clone();
    let mut two=f.clone();let scope=&mut two.report.sources.closing.fund_portfolio.as_mut().unwrap().scope;
    let mut group2=group.clone();group2.id="second-group".into();group2.fund="fund-2".into();scope.groups.push(group2);
    let legs=allocate(&two,&[merged.clone(),second.clone()]).unwrap();assert_eq!(legs.len(),3);
    assert_eq!(legs.iter().filter(|l|l.component_id.starts_with("fund:")).map(|l|l.amount).collect::<Vec<_>>(),vec![d("11"),d("11")]);
    assert!(allocate(&f,&[merged.clone(),second]).is_err(),"partial merged scope must refuse despite equal total cash");
    assert!(allocate(&two,&[merged]).is_err(),"missing merged allocation must refuse");
    let mut only=f.clone();
    for source in [&mut only.report.sources.opening,&mut only.report.sources.closing] {source.rows.clear();source.fund_portfolio.as_mut().unwrap().scope.cash_accounts.clear();}
    let flow=&mut only.report.sources.flows[0];flow.id="fund-receipt".into();flow.account=group.account;flow.amount=d("22");flow.converted=Some(d("22"));flow.source=serde_json::to_string(&receipt).unwrap();flow.fixed_external=Some(true);flow.proof=Some("fund-only-settlement:receipt".into());
    only.report.draft.choices[0].id=flow.id.clone();
    let result=contribution_with_fund_legs(&only,allocate(&only,&[receipt]));
    assert_eq!(result.total_money_contribution,Some(d("-2")));
    assert_eq!(result.request.components.len(),1);
    assert!(result.request.components[0].component_id.starts_with("fund:"));
    assert_eq!(result.request.components[0].external_flows[0].amount,d("22"));
}
