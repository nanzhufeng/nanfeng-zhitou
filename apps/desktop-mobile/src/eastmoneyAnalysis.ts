import type {BrokerAnalysis,SecurityProfit} from './accountAnalysis';
import {validateEastmoney,type EastmoneyRecord} from './eastmoneySnapshot';

export type EastmoneyAnalysis=Omit<BrokerAnalysis,'version'|'snapshot'>&{
 version:'eastmoney-snapshot-analysis-v1';snapshot:null;observation:EastmoneyRecord;
};
const date=(ms:number)=>new Date(ms+480*60000).toISOString().slice(0,10);
/** Binds already-confirmed source fields only; never creates ledger events or interval returns. */
export function eastmoneyAnalysis(record:EastmoneyRecord):EastmoneyAnalysis{
 const s=validateEastmoney(record.snapshot);
 const rows:SecurityProfit[]=s.positions.map(p=>({
  conid:p.symbol,symbol:p.symbol,name:p.name,currency:p.currency,category:'SECURITY',
  closed:/^0(?:\.0+)?$/.test(p.quantity),profit:p.profit,profit_date:date(p.performance_ms),
  profit_basis:'reported_holding',reported_rate_percent:p.profit_rate,
  realized:null,unrealized_change:null,dividends:null,fees:null,taxes:null,rate:null,
  value:p.market_value,quantity:p.quantity,issues:[],records:[{kind:'broker_observation',source:{
   report_date:date(p.performance_ms),collected_date:date(s.captured_ms),quantity:p.quantity,
   money:p.profit,description:'来源盈亏；不替代完整期间收益',
  }}],
 }));
 return {version:'eastmoney-snapshot-analysis-v1',account:'eastmoney',selected_raw_id:record.id,
  periods:[],rows,from_date:null,to_date:date(s.captured_ms),issues:[],snapshot:null,observation:record};
}
