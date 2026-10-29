//! Read-only stdin inspection. Emits no account IDs, symbols, amounts or credentials.
use std::{collections::{BTreeMap,BTreeSet},io::{self,Read}};
use serde::Deserialize;
use serde_json::{json,Value};
use nanfeng_core::{broker_flex_statement as flex,decimal::DecimalValue};
#[derive(Deserialize)]struct Input{xml:String,period:String,account:String}
fn rows(raw:&[u8],tag:&[u8])->Result<Vec<BTreeMap<String,String>>,String>{
 use quick_xml::{Reader,events::Event};let mut reader=Reader::from_reader(raw);let mut result=vec![];
 loop{match reader.read_event().map_err(|_|"XML_READ")?{Event::Start(e)|Event::Empty(e) if e.name().as_ref()==tag=>{let mut row=BTreeMap::new();for a in e.attributes(){let a=a.map_err(|_|"XML_ATTRIBUTE")?;row.insert(String::from_utf8(a.key.as_ref().to_vec()).map_err(|_|"XML_KEY")?,a.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0,reader.decoder()).map_err(|_|"XML_VALUE")?.into_owned());}result.push(row)},Event::Eof=>break,_=>{}}}Ok(result)
}
fn eq(row:&BTreeMap<String,String>,key:&str,value:DecimalValue)->bool{row.get(key).and_then(|v|v.parse::<DecimalValue>().ok())==Some(value)}
fn inspect(input:&Input)->Result<Value,String>{
 let raw=input.xml.as_bytes();let parsed=flex::preview_statement(raw,&input.period,&input.account).map_err(|e|format!("STATEMENT_{e:?}"))?;
 let cash=flex::cash_balances(raw,&input.period,&input.account).map_err(|e|format!("CASH_{e:?}"))?;
 let pos=rows(raw,b"OpenPosition")?;let nav=rows(raw,b"ChangeInNAV")?;let balances=rows(raw,b"CashReportCurrency")?;
 let positions_match=parsed.positions.iter().chain(parsed.unsupported_positions.iter()).all(|p|pos.iter().filter(|r|r.get("conid")==Some(&p.conid)&&r.get("currency")==Some(&p.currency)).count()==1&&pos.iter().any(|r|r.get("conid")==Some(&p.conid)&&r.get("currency")==Some(&p.currency)&&eq(r,"position",p.quantity)&&eq(r,"multiplier",p.multiplier)&&eq(r,"markPrice",p.mark_price)&&eq(r,"positionValue",p.position_value)&&p.cost_basis_money.is_none_or(|v|eq(r,"costBasisMoney",v))&&p.unrealized_pnl.is_none_or(|v|eq(r,"fifoPnlUnrealized",v))));
 let nav_match=nav.len()==1&&parsed.nav_snapshots.len()==1&&eq(&nav[0],"startingValue",parsed.nav_snapshots[0].starting.amount)&&eq(&nav[0],"endingValue",parsed.nav_snapshots[0].ending.amount);
 let nonmoney=["accountId","acctAlias","model","currency","fromDate","toDate","startingValue","endingValue","twr"];
 let monetary_fields:Vec<_>=nav[0].iter().filter(|(k,v)|!nonmoney.contains(&k.as_str())&&!v.is_empty()).collect();
 let nav_components_match=monetary_fields.iter().all(|(k,v)|{let canonical=match k.as_str(){"mtm"=>"markToMarket","fxTranslation"=>"forexTranslation","netFxTrading"=>"netForexTrading","feesReceivables"=>"feesReceivable","commissionReceivables"=>"commissionsReceivable",other=>other};v.parse::<DecimalValue>().ok().is_some_and(|amount|parsed.nav_snapshots[0].components.get(canonical)==Some(&amount))});
 let cash_match=cash.len()==balances.len()&&cash.iter().all(|c|balances.iter().any(|r|r.get("currency")==Some(&c.currency)&&eq(r,"endingCash",c.ending)&&c.settled.is_none_or(|v|eq(r,"endingSettledCash",v))));
 let cash_rows=rows(raw,b"CashTransaction")?;let cash_records:Vec<_>=parsed.cash_flows.iter().chain(parsed.dividends.iter()).chain(parsed.fees.iter()).chain(parsed.interest.iter()).collect();
 let cash_dates_match=cash_records.len()==cash_rows.len()&&cash_records.iter().all(|p|cash_rows.iter().any(|r|r.get("dateTime")==Some(&p.date_time_text)&&r.get("reportDate").filter(|s|!s.is_empty())==p.report_date.as_ref()&&r.get("type")==Some(&p.source_type)&&r.get("currency")==Some(&p.money.currency)&&eq(r,"amount",p.money.amount)));
 if !positions_match||!nav_match||!cash_match||!cash_dates_match||!nav_components_match{return Err("SOURCE_FIELDS_MISMATCH".into())}
 let prior_event_cash_records=cash_records.iter().filter(|p|&p.date_time_text[..8]<parsed.nav_snapshots[0].from_date.as_str()).count();
 let currencies:BTreeSet<_>=parsed.positions.iter().map(|p|&p.currency).collect();
 Ok(json!({"ok":true,"nativeParsed":true,"sourceFieldsMatched":true,"cashDatesMatched":cash_dates_match,"navComponentsMatched":nav_components_match,"navMonetaryFieldCount":monetary_fields.len(),"priorEventCashRecords":prior_event_cash_records,"parserVersion":parsed.parser_version,"rawSha256":parsed.raw_sha256,"period":input.period,"positions":parsed.positions.len(),"unsupportedPositions":parsed.unsupported_positions.len(),"positionsWithListingExchange":parsed.positions.iter().filter(|p|p.listing_exchange.is_some()).count(),"trades":parsed.trades.len(),"unsupportedTrades":parsed.unsupported_trades.len(),"cashFlows":parsed.cash_flows.len(),"dividends":parsed.dividends.len(),"fees":parsed.fees.len(),"interest":parsed.interest.len(),"corporateActions":parsed.corporate_actions.len(),"cashCurrencyRows":cash.len(),"currencies":currencies,"completeReconciliationCertified":false,"ledgerWrites":false}))
}
fn main(){let mut text=String::new();if io::stdin().take(2_101_248).read_to_string(&mut text).is_err(){println!("{}",json!({"ok":false,"reason":"INPUT_READ"}));std::process::exit(1)}let result=serde_json::from_str::<Input>(&text).map_err(|_|"INPUT_JSON".to_string()).and_then(|input|inspect(&input));match result{Ok(v)=>println!("{v}"),Err(reason)=>{println!("{}",json!({"ok":false,"reason":reason,"ledgerWrites":false}));std::process::exit(1)}}}
