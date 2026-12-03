//! Cash attribution reads the original Journal and reviewed source owners.
//! A description, cash sign or current mapping is never an allocation rule.
use std::collections::{BTreeMap, BTreeSet};
use nanfeng_core::{action_application::{ActionRequest, ActionScope}, events::{AccountContext, Journal}, decimal::DecimalValue as D, trade_executions::TradeExecution};
use crate::{financial_summary as summary, vault::EncryptedDatabase};
use serde::{Serialize, Deserialize};
pub(super) type Key = (String, String, String);
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cash {
    pub account: String, pub catalog: Option<String>, pub instrument: Option<String>,
    pub external:Option<bool>, pub currency: String, pub at_ms: i64, pub amount: D, pub kind: String,
    pub event: nanfeng_core::events::RecordedEvent, pub evidence: serde_json::Value,
}
pub(super) struct Projection {
    pub records: Vec<Cash>, pub unresolved: BTreeMap<String, Vec<String>>,
    pub security_issues: BTreeMap<Key, Vec<String>>,
}
pub(super) fn read(db: &EncryptedDatabase, owner: &str, source: &summary::Report,
    templates: &BTreeMap<Key, TradeExecution>, accounts:&BTreeSet<String>, from_ms: i64, to_ms: i64) -> Result<Projection,String> {
    let prefix=source.cursor.corporate_actions.as_ref().ok_or("证券现金缺少同源前缀")?;
    let mut result=Projection{records:vec![],unresolved:BTreeMap::new(),security_issues:BTreeMap::new()};
    let scoped_flows=if source.fund_portfolio.is_some(){
        crate::portfolio_returns::scoped::source(db,owner,&crate::portfolio_returns::scoped::Query{summary:source.query.clone(),from_ms:from_ms.saturating_sub(1).max(1)},&source.cursor)?.flows
    }else{vec![]};
    let mut associations=BTreeMap::new();
    for (key,t) in templates {
        let request=ActionRequest{scope:ActionScope{context:AccountContext{owner:owner.into(),account:t.account.clone(),currency:t.currency.clone()},catalog:t.catalog.clone(),instrument:t.instrument.clone(),listing:t.listing.clone(),listing_revision:t.listing_revision,unit:"listing_unit".into(),history:None},business_ms:to_ms,known_ms:source.query.known_ms};
        let position=crate::action_application::financial_position_at(db,request.clone(),prefix).map_err(|e|e.to_string())?;
        if let Some(report)=position.action_report {
            if report.dividends.iter().any(|e|!e.cash_booked) {
                result.security_issues.entry(key.clone()).or_default().push("分红权益尚未与实际现金完整关联".into());
            }
            for (receipt,entitlement) in crate::dividend_cash_receipts::booked_receipts_at(db,&position.request,prefix,&report).map_err(|e|e.to_string())? {
                let roots=if receipt.cash_roots.is_empty(){vec![receipt.cash_root.clone()]}else{receipt.cash_roots.clone()};
                let split=roots.len()>1;
                for root in roots {
                    if associations.insert((t.account.clone(),root),(key.clone(),split,serde_json::json!({"receipt":receipt,"entitlement":entitlement}))).is_some(){return Err("证券分红现金重复归属".into())}
                }
            }
        }
    }
    for account in accounts {
        let row=source.rows.iter().find(|r|&r.account==account).ok_or("证券现金账户不在来源范围")?;
        let context=AccountContext{owner:owner.into(),account:account.clone(),currency:row.currency.clone()};
        let journal=crate::events::read_journal(db,&context).map_err(|e|e.to_string())?;
        let seq=*source.cursor.cash.get(account).ok_or("证券现金前缀缺失")?;
        let records=journal.records().iter().filter(|r|r.seq<=seq && r.seq<=prefix.dividend_cash.unwrap_or(-1)).cloned().collect::<Vec<_>>();
        if records.len()>10000{return Err("证券现金记录超过单次读取范围".into())}
        let visible=records.iter().take_while(|r|r.recorded_ms<=source.query.known_ms).count();
        if records[visible..].iter().any(|r|r.recorded_ms<=source.query.known_ms){return Err("现金知识时间不是连续前缀".into())}
        let known=records[..visible].last().map_or(0,|r|r.seq);
        let frozen=Journal::from_records(context.clone(),records).map_err(|e|e.to_string())?;
        db.read_domain(|cn|crate::broker_economic_events::validate_reviewed_journal(cn,&context,&frozen)).map_err(|e|e.to_string())?;
        for event in frozen.active_at(known).map_err(|e|e.to_string())? {
            let f=event.event.action.fact().ok_or("证券现金缺少有效事实")?;
            if f.effective_ms<from_ms || f.effective_ms>to_ms {continue}
            let association=associations.get(&(account.clone(),event.root.clone()));
            let (key,kind,evidence,external)=if let Some((key,split,evidence))=association {
                (Some(key.clone()),if !*split{"dividend_net"}else if crate::broker_economic_events::income_kind(&event.event.evidence)?==Some(crate::broker_economic_events::Kind::Tax){"tax"}else{"dividend"}.to_owned(),evidence.clone(),Some(false))
            } else if event.event.evidence.source==crate::broker_dividend_receipts::SOURCE && event.event.evidence.version==crate::broker_dividend_corrections::VERSION {
                // Reuse the paid-receipt owner; correction is its own actual cash
                // event and does not rewrite the original gross/tax entitlement.
                let receipt:crate::broker_dividend_receipts::Receipt=serde_json::from_slice(&event.event.evidence.raw).map_err(|_|"分红更正原回执无效")?;
                if !crate::broker_dividend_receipts::matches_cash_record(&event,owner,account,&f.currency,f.amount,f.effective_ms,&receipt.token){return Err("分红更正现金绑定不一致".into())}
                let parsed=crate::broker_months::load_parsed(db,owner,&receipt.provenance.raw_id,&receipt.provenance.parser_version)?.ok_or("分红更正原始来源缺失")?;
                if parsed.raw_sha256!=receipt.provenance.raw_sha256 || crate::broker_economic_events::source_record(&parsed,&crate::broker_economic_events::Kind::Dividend,&receipt.provenance.record.stable_id)?!=receipt.provenance.record {return Err("分红更正原始来源不一致".into())}
                if let Some((key,_,original))=associations.get(&(account.clone(),receipt.association.cash_root.clone())) {
                    if original["receipt"]!=serde_json::to_value(&receipt.association).map_err(|e|e.to_string())? {return Err("分红更正与原已付回执不一致".into())}
                    (Some(key.clone()),"dividend_adjustment".into(),serde_json::to_value(receipt).map_err(|e|e.to_string())?,Some(false))
                } else {
                    result.unresolved.entry(account.clone()).or_default().push("分红更正缺少同源有效的原已付权益回执".into());
                    (None,"unresolved".into(),serde_json::Value::Null,None)
                }
            } else if event.event.evidence.source==crate::broker_economic_events::SOURCE {
                use crate::broker_economic_events as broker;
                broker::return_interpretation(&event.event.evidence)?;
                let (p,_)=broker::decode(&event.event.evidence)?;
                let parsed=crate::broker_months::load_parsed(db,owner,&p.raw_id,&p.parser_version)?.ok_or("证券现金原始资料缺失")?;
                if parsed.raw_sha256!=p.raw_sha256 || broker::source_record(&parsed,&p.kind,&p.record.stable_id)?!=p.record || &p.mapping.account!=account || p.record.money.amount!=f.amount || p.record.money.currency!=f.currency || p.effective_ms!=f.effective_ms {return Err("证券现金原始资料绑定不一致".into())}
                let key=p.mapping.security.as_ref().map(|s|(account.clone(),s.catalog.clone(),s.instrument.clone()));
                let kind=match p.kind {broker::Kind::CapitalFlow|broker::Kind::Transfer=>"capital",broker::Kind::Fee=>"fee",broker::Kind::Tax=>"tax",broker::Kind::Interest=>"interest",broker::Kind::PaymentInLieu=>"payment_in_lieu",broker::Kind::Dividend=>"unresolved_dividend"};
                if kind=="unresolved_dividend" {result.unresolved.entry(account.clone()).or_default().push("分红现金尚未完成权益关联".into());}
                let external=match p.kind {broker::Kind::CapitalFlow=>match p.mapping.boundary{nanfeng_core::cash_analysis::FlowKind::External=>Some(true),_=>None},broker::Kind::Transfer=>None,_=>Some(false)};
                (key,kind.into(),serde_json::to_value(p).map_err(|e|e.to_string())?,external)
            } else if let Some(flow)=scoped_flows.iter().find(|flow|flow.owner==owner&&flow.account==*account&&flow.id==event.event.id&&flow.currency==f.currency&&flow.amount==f.amount&&flow.at_ms==f.effective_ms&&flow.fixed_external.is_some()&&flow.proof.as_deref().is_some_and(|p|p.starts_with("fund-settlement:")||p.starts_with("term-deposit:"))&&serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&flow.source).ok().as_ref()==Some(&event)) {
                // The original scope owner verifies the receipt, exact Journal
                // event and frozen settlement prefix, including merged allocation.
                (None,if flow.proof.as_deref().is_some_and(|p|p.starts_with("fund-settlement:")){"fund_settlement"}else{"deposit_settlement"}.into(),serde_json::json!({"scope_cash_proof":flow.proof}),flow.fixed_external)
            } else {
                result.unresolved.entry(account.clone()).or_default().push(format!("现金项目尚未解释归属：{}",event.event.id));
                (None,"unresolved".into(),serde_json::Value::Null,None)
            };
            result.records.push(Cash{account:account.clone(),catalog:key.as_ref().map(|k|k.1.clone()),instrument:key.as_ref().map(|k|k.2.clone()),external,currency:f.currency.clone(),at_ms:f.effective_ms,amount:f.amount,kind,event:event.clone(),evidence});
        }
    }
    result.records.sort_by(|a,b|(a.at_ms,&a.account,&a.event.event.id).cmp(&(b.at_ms,&b.account,&b.event.event.id)));
    Ok(result)
}
