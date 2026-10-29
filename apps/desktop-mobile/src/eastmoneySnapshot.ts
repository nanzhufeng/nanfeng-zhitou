import {decimal,money} from './fundSnapshot';
export type EastmoneyPosition={symbol:string;name:string;currency:'CNY'|'HKD';quantity:string;market_value:string;buy_price:string;profit:string;profit_rate:string;daily:string;daily_rate:string;weight:string;performance_ms:number;price?:string};
export type EastmoneySnapshot={version:1;broker:'eastmoney';captured_ms:number;source_hashes:string[];total_wan:string;securities_wan:string;available_cny:string;profit_cny:string;daily_cny:string;withdrawal_cny?:string;withdrawal_reported?:boolean;positions:EastmoneyPosition[]};
export type EastmoneyRecord={id:string;snapshot:EastmoneySnapshot};
export function validateEastmoney(value:unknown):EastmoneySnapshot{
 const s=value as EastmoneySnapshot;
 const number=(v:unknown,signed=false)=>typeof v==='string'&&v.length<=28&&(signed?/^-?\d+(?:\.\d+)?$/:/^\d+(?:\.\d+)?$/).test(v);
 if(!s||s.version!==1||s.broker!=='eastmoney'||!Number.isSafeInteger(s.captured_ms)||s.captured_ms<=0||s.captured_ms>Date.now()+60000||!Array.isArray(s.source_hashes)||!s.source_hashes.length||s.source_hashes.length>8||s.source_hashes.some(h=>typeof h!=='string'||!/^\w{64}$/.test(h)||!/^[a-f0-9]+$/i.test(h))||!Array.isArray(s.positions)||s.positions.length>100)throw Error('请选择有效的东方财富资产资料');
 if([s.total_wan,s.securities_wan,s.available_cny].some(v=>!number(v))||[s.profit_cny,s.daily_cny].some(v=>!number(v,true)))throw Error('账户金额格式不正确');
 if(s.withdrawal_reported!==undefined&&typeof s.withdrawal_reported!=='boolean')throw Error('转出状态格式不正确');
 if(s.withdrawal_cny!==undefined&&!number(s.withdrawal_cny))throw Error('转出金额格式不正确');
 if(!s.positions.length&&Number(s.securities_wan)!==0)throw Error('证券市值不为零，缺少持仓资料');
 const seen=new Set();for(const p of s.positions){if(!p||typeof p.name!=='string'||!p.name.trim()||p.price!==undefined&&!number(p.price)||p.name.length>80||!(p.currency==='CNY'?/^\d{6}\.(SH|SZ)$/:p.currency==='HKD'?/^\d{5}\.HK$/:/$a/).test(p.symbol)||seen.has(p.symbol)||[p.quantity,p.market_value,p.buy_price,p.weight].some(v=>!number(v))||[p.profit,p.profit_rate,p.daily,p.daily_rate].some(v=>!number(v,true))||!Number.isSafeInteger(p.performance_ms)||p.performance_ms<=0||p.performance_ms>s.captured_ms)throw Error('持仓资料不完整或存在重复证券');seen.add(p.symbol)}return s;
}
export const eastmoneyMoney=(v:string)=>money(decimal(v));
export const eastmoneySigned=(v:string)=>(decimal(v)>0n?'+':'')+eastmoneyMoney(v);

export function sameEastmoney(a:EastmoneySnapshot,b:EastmoneySnapshot){const stable=(v:unknown):unknown=>Array.isArray(v)?v.map(stable):v&&typeof v==='object'?Object.fromEntries(Object.entries(v).sort(([a],[b])=>a.localeCompare(b)).map(([k,x])=>[k,stable(x)])):v;return JSON.stringify(stable(a))===JSON.stringify(stable(b))}
