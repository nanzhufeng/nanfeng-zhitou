import {validatePrincipalHistory,type PrincipalHistory} from './principalHistory';
import {sumStatementAmounts} from './brokerStatement';
export type IbkrPosition={symbol:string;name:string;quantity:string;market_value:string;price:string;average_cost:string;profit:string;profit_percent:string};
export type IbkrAccountSummary={source_hash:string;source_date:string|null;source_time:string;net_asset:string;cash_balance?:string;day_profit?:string;day_percent?:string;floating_profit?:string;securities_value?:string;available_funds?:string;liquidation_risk_value?:string;financing?:string;buying_power?:string;leverage?:string;risk_status?:string;remaining_t0?:string};
export type IbkrScreenshot={version:1;broker:'ibkr';account:string;currency:'USD';captured_ms:number;source_date:string|null;source_time:string;source_hashes:string[];securities_value:string;holding_profit:string;principal:{amount:string;opening:string;net_inflows:string;history?:PrincipalHistory};positions:IbkrPosition[];account_summary?:IbkrAccountSummary;performance?:{source_hash:string;source_time:string;securities_value:string;holding_profit:string;positions:{symbol:string;profit:string;profit_percent:string;day_profit:string;day_percent:string;reported_weight_percent:string}[]}};
export type IbkrRecord={id:string;snapshot:IbkrScreenshot};
/** Keep only the existing, confirmed principal when an asset update does not report it. */
export function prepareIbkrImport(value:unknown,account:string,previous?:IbkrScreenshot):IbkrScreenshot{
 const patch=value as {format?:string;account?:string;account_summary?:IbkrAccountSummary};
 if(patch?.format==='ibkr-account-summary-v1'){
  if(!previous||!patch.account_summary||(patch.account!==''&&patch.account!==account))throw Error('请先读取当前账户持仓，再更新账户摘要。');
  validateIbkrScreenshot(previous,account);
  if(!patch.account_summary.source_date)throw Error('账户摘要缺少日期，请核对截图日期。');
  if(previous.source_date&&patch.account_summary.source_date<previous.source_date||previous.account_summary?.source_date&&patch.account_summary.source_date<previous.account_summary.source_date)throw Error('账户摘要早于已确认资料，未覆盖。');
  const hashes=[...new Set([...previous.source_hashes,patch.account_summary.source_hash])];
  return validateIbkrScreenshot({...previous,principal:{...previous.principal,...(previous.principal.history?{history:{...previous.principal.history,through_date:previous.principal.history.through_date??previous.account_summary?.source_date??previous.source_date??undefined}}:{})},account,captured_ms:Math.max(Date.now(),previous.captured_ms+1),source_hashes:hashes,account_summary:{...patch.account_summary}},account);
 }
 const input=value as Partial<IbkrScreenshot>;
 if(!input||typeof input!=='object'||(input.account!==''&&input.account!==account))throw Error('盈透资料账户不匹配。');
 const next={...input,account};
 if(input.principal===undefined){
  if(!previous)throw Error('当前账户本金尚未读取，请先重新读取资产再导入。');
  validateIbkrScreenshot(previous,account);
  next.principal={...previous.principal,...(previous.principal.history?{history:{...previous.principal.history,through_date:previous.principal.history.through_date??previous.account_summary?.source_date??previous.source_date??undefined}}:{})};
  next.source_hashes=[...new Set([...(input.source_hashes??[]),...previous.source_hashes])];
 }
 return validateIbkrScreenshot(next,account);
}
export function sameIbkr(a:IbkrScreenshot,b:IbkrScreenshot){const canonical=(v:unknown):string=>Array.isArray(v)?'['+v.map(canonical).join(',')+']':v!==null&&typeof v==='object'?'{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+canonical((v as Record<string,unknown>)[k])).join(',')+'}':JSON.stringify(v);return canonical(a)===canonical(b)}
const number=(v:unknown,signed=false):v is string=>typeof v==='string'&&v.length<=28&&(signed?/^-?\d+(?:\.\d+)?$/:/^\d+(?:\.\d+)?$/).test(v);
export function validateIbkrScreenshot(value:unknown,account?:string):IbkrScreenshot{
 const s=value as IbkrScreenshot;const fail=()=>{throw Error('盈透资料格式或账户不匹配，请核对文件。')};
 if(!s||s.version!==1||s.broker!=='ibkr'||s.currency!=='USD'||typeof s.account!=='string'||!/^[A-Za-z0-9_-]{1,128}$/.test(s.account)||(account!==undefined&&s.account!==account)||!Number.isSafeInteger(s.captured_ms)||s.captured_ms<=0||!/^([01]\d|2[0-3]):[0-5]\d$/.test(s.source_time)||!(s.source_date===null||/^\d{4}-\d{2}-\d{2}$/.test(s.source_date))||!Array.isArray(s.source_hashes)||!s.source_hashes.length||s.source_hashes.length>8||s.source_hashes.some(h=>typeof h!=='string'||!/^[a-f\d]{64}$/i.test(h))||!Array.isArray(s.positions)||s.positions.length>100)fail();
 if(!number(s.securities_value)||!number(s.holding_profit,true)||!s.principal||!number(s.principal.amount)||!number(s.principal.opening,true)||!number(s.principal.net_inflows,true))fail();
 if(s.principal.history)validatePrincipalHistory(s.principal.history,s.account_summary?.source_date??s.source_date??'',s.principal.amount);
 if(!/^-?0(?:\.0+)?$/.test(sumStatementAmounts([s.principal.opening,s.principal.net_inflows,'-'+s.principal.amount])))throw Error('本金与期初净资产加净流入不一致。');
 if(!s.positions.length&&(!s.account_summary||Number(s.securities_value)!==0||Number(s.account_summary.securities_value??NaN)!==0))fail();
 const seen=new Set<string>();for(const p of s.positions){if(!p||typeof p.symbol!=='string'||!/^[A-Z0-9.-]{1,20}$/.test(p.symbol)||seen.has(p.symbol)||typeof p.name!=='string'||!p.name.trim()||p.name.length>240||[p.quantity,p.market_value,p.price,p.average_cost].some(v=>!number(v))||[p.profit,p.profit_percent].some(v=>!number(v,true)))fail();seen.add(p.symbol)}
 if(s.performance){const p=s.performance;if(!s.source_hashes.includes(p.source_hash)||p.source_time!==s.source_time||!number(p.securities_value)||!number(p.holding_profit,true)||!Array.isArray(p.positions)||p.positions.length!==s.positions.length)fail();const symbols=new Set<string>();for(const row of p.positions){if(!row||!seen.has(row.symbol)||symbols.has(row.symbol)||[row.profit,row.profit_percent,row.day_profit,row.day_percent].some(v=>!number(v,true))||!number(row.reported_weight_percent))fail();symbols.add(row.symbol)}}
 if(s.account_summary){const a=s.account_summary;if(!s.source_hashes.includes(a.source_hash)||!(a.source_date===null||/^\d{4}-\d{2}-\d{2}$/.test(a.source_date))||(a.source_date!==null&&(!Number.isFinite(Date.parse(a.source_date))||new Date(a.source_date).toISOString().slice(0,10)!==a.source_date))||!/^([01]\d|2[0-3]):[0-5]\d$/.test(a.source_time)||!number(a.net_asset,true)||[a.cash_balance,a.day_profit,a.day_percent,a.floating_profit,a.available_funds,a.liquidation_risk_value].some(v=>v!==undefined&&!number(v,true))||[a.securities_value,a.financing,a.buying_power,a.leverage].some(v=>v!==undefined&&!number(v))||[a.risk_status,a.remaining_t0].some(v=>v!==undefined&&(typeof v!=='string'||!v.trim()||v.length>40)))fail();}
 return s;
}
