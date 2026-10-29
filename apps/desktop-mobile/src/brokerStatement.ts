import type {MonthRaw,MonthView} from './BrokerMonthSettings';
import type {ParsedMonthSource} from './BrokerMonthParsedSource';

export type StatementPosition={stable_id:string;account:string;conid:string;symbol:string;currency:string;report_date:string;asset_category:string;listing_exchange?:string|null;description?:string|null;quantity:string;multiplier:string;cost_basis_money?:string|null;mark_price:string;position_value:string;unrealized_pnl?:string|null};
export type StatementNav={account:string;base_currency:string;from_date:string;to_date:string;starting:{currency:string;amount:string};ending:{currency:string;amount:string}};
export type StatementDisplay=ParsedMonthSource&{cash_balances:{currency:string;ending:string;settled?:string|null}[];cash_available:boolean};
const decimal=(v:unknown):v is string=>typeof v==='string'&&v.length<=90&&/^-?\d+(?:\.\d+)?$/.test(v);
const currency=(v:unknown):v is string=>typeof v==='string'&&/^[A-Z]{3}$/.test(v);
export function statementArchives(view:MonthView):MonthRaw[]{
 if(!/^[a-f0-9]{64}$/.test(view?.source)||!Array.isArray(view.raw)||view.raw.length>100||!Array.isArray(view.jobs)||typeof view.has_more!=='boolean')throw Error('BROKER_VIEW_INVALID');
 const ids=new Set<string>();
 for(const r of view.raw){if(!/^[a-f0-9]{64}$/.test(r.id)||!/^[a-f0-9]{64}$/.test(r.sha256)||!/^\d{4}-(0[1-9]|1[0-2])$/.test(r.period)||typeof r.account!=='string'||!/^[A-Za-z0-9_-]{1,128}$/.test(r.account)||!Number.isSafeInteger(r.version)||r.version<1||!Number.isSafeInteger(r.downloaded_ms)||ids.has(r.id))throw Error('BROKER_RAW_INVALID');ids.add(r.id);}
 return view.raw.filter(r=>r.envelope_accepted&&r.format==='flex_xml').sort((a,b)=>b.period.localeCompare(a.period)||b.version-a.version||b.downloaded_ms-a.downloaded_ms);
}
export function validateStatement(v:StatementDisplay,raw:MonthRaw){
 const s=v?.source;
 if(v?.raw_id!==raw.id||v.raw_sha256!==raw.sha256||s?.raw_sha256!==raw.sha256||s.account!==raw.account||s.period!==raw.period||s.broker!=='ibkr'||!v.parser_version?.startsWith('ibkr-flex-standard-source-')||s.parser_version!==v.parser_version.split('|')[0]||!/^[a-f0-9]{64}$/.test(v.parsed_sha256)||!Array.isArray(s.positions)||s.positions.length>10000||!Array.isArray(s.nav_snapshots)||s.nav_snapshots.length!==1||!Array.isArray(s.unsupported_positions??[])||!Array.isArray(v.cash_balances)||typeof v.cash_available!=='boolean')throw Error('BROKER_STATEMENT_INVALID');
 if(['trades','cash_flows','dividends','fees','interest','corporate_actions'].some(k=>!Array.isArray(s[k as keyof typeof s])))throw Error('BROKER_FAMILIES_INVALID');
 const nav=s.nav_snapshots[0] as StatementNav;
 const first=raw.period.replace('-','')+'01',last=raw.period.replace('-','')+String(new Date(Date.UTC(+raw.period.slice(0,4),+raw.period.slice(5),0)).getUTCDate());
 if(nav.account!==raw.account||nav.from_date!==first||nav.to_date!==last||!currency(nav.base_currency)||nav.starting?.currency!==nav.base_currency||nav.ending?.currency!==nav.base_currency||!decimal(nav.starting.amount)||!decimal(nav.ending.amount))throw Error('BROKER_NAV_INVALID');
 const positions=s.positions as StatementPosition[],ids=new Set<string>();
 for(const p of positions){if(p.account!==raw.account||p.report_date!==last||p.asset_category!=='STK'||!currency(p.currency)||typeof p.symbol!=='string'||!p.symbol||!/^[a-f0-9]{64}$/.test(p.stable_id)||ids.has(p.stable_id)||![p.quantity,p.multiplier,p.mark_price,p.position_value].every(decimal)||p.cost_basis_money!=null&&!decimal(p.cost_basis_money)||p.unrealized_pnl!=null&&!decimal(p.unrealized_pnl))throw Error('BROKER_POSITION_INVALID');ids.add(p.stable_id);}
 const codes=new Set<string>();for(const c of v.cash_balances){if(c.currency!=='BASE_SUMMARY'&&!currency(c.currency)||!decimal(c.ending)||c.settled!=null&&!decimal(c.settled)||codes.has(c.currency))throw Error('BROKER_CASH_INVALID');codes.add(c.currency);}
 for(const p of positions){if(p.listing_exchange!=null&&(typeof p.listing_exchange!=='string'||!/^[A-Z0-9._-]{1,32}$/.test(p.listing_exchange))||p.description!=null&&(typeof p.description!=='string'||p.description.length>512))throw Error('BROKER_LISTING_INVALID');}
 return {nav,positions};
}
export function sumStatementAmounts(values:string[]):string{
 const scale=Math.max(0,...values.map(v=>(v.split('.')[1]??'').length));
 const n=values.reduce((acc,v)=>{const [whole,part='']=v.replace(/^-/,'').split('.');const number=BigInt(whole+part.padEnd(scale,'0'));return acc+(v.startsWith('-')?-number:number);},0n);
 const digits=(n<0n?-n:n).toString().padStart(scale+1,'0');return (n<0n?'-':'')+(scale?digits.slice(0,-scale)+'.'+digits.slice(-scale):digits);
}
