import {cashCanonical,cashDecimal,cashTime,sameCashScope,type CashSnapshot,type CashView} from './cashQualityRead';
import {canonicalEarningsDecimal} from './earningsRevisionRead';
export const financialFieldNames={total_assets:'资产总计',total_liabilities:'负债合计',total_equity:'权益合计',current_assets:'流动资产',current_liabilities:'流动负债',cash_equivalents:'现金及现金等价物',total_debt:'债务总额',cost_of_revenue:'营业成本',gross_profit:'毛利润',operating_income:'营业利润',income_tax:'所得税',investing_cash_flow:'投资活动现金流',financing_cash_flow:'筹资活动现金流',basic_eps:'基本每股盈利',diluted_eps:'稀释每股盈利'} as const;
export type FinancialField=keyof typeof financialFieldNames;
type Scope=CashSnapshot['series']['scope'];
export type EpsBasis={accounting:'reported'|'adjusted';unit:'currency_per_share'|'hundredths_currency_per_share'};
export function financialFieldLabel(field:FinancialField,currency:string,eps:EpsBasis|null){return (eps?.accounting==='adjusted'&&['basic_eps','diluted_eps'].includes(field)?'公司调整后':'')+financialFieldNames[field]+(eps&&['basic_eps','diluted_eps'].includes(field)?` · ${eps.unit==='currency_per_share'?'':'百分之一'}${currency}/股`:'');}
export type FinancialSupplementDraft={id:string;scope:Scope;cash_snapshot_id:string;previous_id:string|null;values:Partial<Record<FinancialField,string>>;eps:EpsBasis|null};
export type FinancialSupplement={draft:FinancialSupplementDraft;recorded_ms:number};
export type FinancialSupplementView={version:1;scope:Scope;checked_ms:number;supplements:FinancialSupplement[]};
const obj=(v:unknown):v is Record<string,any>=>Boolean(v)&&typeof v==='object'&&!Array.isArray(v);
const id=(v:unknown):v is string=>typeof v==='string'&&/^[a-f0-9]{32}$/.test(v);
const keys=(v:Record<string,unknown>,names:string[])=>Object.keys(v).sort().join(',')===[...names].sort().join(',');
export function checkedFinancialSupplementView(v:unknown,cash:CashView|null):FinancialSupplementView|null{
 if(!cash||!obj(v)||v.version!==1||!sameCashScope(v.scope,cash.scope)||!cashTime(v.checked_ms)||v.checked_ms<cash.checked_ms||!Array.isArray(v.supplements)||v.supplements.length>10000)return null;
 const seen=new Map<string,FinancialSupplement>();
 for(const p of v.supplements){
  if(!obj(p)||!keys(p,['draft','recorded_ms'])||!obj(p.draft)||!cashTime(p.recorded_ms)||p.recorded_ms>v.checked_ms)return null;
  const d=p.draft,parent=cash.snapshots.find(p=>p.id===d.cash_snapshot_id);
  if(!keys(d,['id','scope','cash_snapshot_id','previous_id','values','eps'])||!id(d.id)||seen.has(d.id)||!sameCashScope(d.scope,cash.scope)||!parent||p.recorded_ms<parent.recorded_ms||d.previous_id!==null&&(!id(d.previous_id)||d.previous_id===d.id)||!obj(d.values)||!Object.keys(d.values).length)return null;
  if(Object.entries(d.values).some(([k,value])=>!Object.hasOwn(financialFieldNames,k)||!cashDecimal(value)))return null;
  const eps=Object.hasOwn(d.values,'basic_eps')||Object.hasOwn(d.values,'diluted_eps');
  if(eps? !obj(d.eps)||!keys(d.eps,['accounting','unit'])||!['reported','adjusted'].includes(d.eps.accounting)||!['currency_per_share','hundredths_currency_per_share'].includes(d.eps.unit):d.eps!==null)return null;
  seen.set(d.id,p as FinancialSupplement);
 }
 const groups=new Map<string,FinancialSupplement[]>();
 for(const p of seen.values()){const group=groups.get(p.draft.cash_snapshot_id)??[];group.push(p);groups.set(p.draft.cash_snapshot_id,group);}
 for(const group of groups.values()){
  const children=new Map<string|null,FinancialSupplement>();
  for(const p of group){if(children.has(p.draft.previous_id))return null;const previous=p.draft.previous_id===null?null:seen.get(p.draft.previous_id);if(p.draft.previous_id!==null&&(!previous||previous.draft.cash_snapshot_id!==p.draft.cash_snapshot_id||previous.recorded_ms>p.recorded_ms))return null;children.set(p.draft.previous_id,p);}
  let next:string|null=null,count=0;
  while(children.has(next)){if(++count>group.length)return null;next=children.get(next)!.draft.id;}
  if(count!==group.length)return null;
 }
 return v as FinancialSupplementView;
}
export function financialTip(view:FinancialSupplementView,parent:string){const rows=view.supplements.filter(p=>p.draft.cash_snapshot_id===parent);return rows.find(p=>!rows.some(n=>n.draft.previous_id===p.draft.id))??null;}
export async function financialSupplementId(body:Omit<FinancialSupplementDraft,'id'>){const raw=new TextEncoder().encode(JSON.stringify(['ordinary-financial-supplement-v1',JSON.parse(cashCanonical(body))])),hash=await crypto.subtle.digest('SHA-256',raw);return [...new Uint8Array(hash)].map(b=>b.toString(16).padStart(2,'0')).join('').slice(0,32);}
export async function buildFinancialSupplement(parent:CashSnapshot,view:FinancialSupplementView,fields:Partial<Record<FinancialField,string>>,eps:EpsBasis):Promise<FinancialSupplementDraft>{
 const values:Partial<Record<FinancialField,string>>={};
 for(const key of Object.keys(financialFieldNames) as FinancialField[]){const text=fields[key]?.trim();if(!text)continue;const decimal=canonicalEarningsDecimal(text);if(!cashDecimal(decimal))throw Error(`请核对${financialFieldNames[key]}的原始数值。`);values[key]=decimal;}
 if(!Object.keys(values).length)throw Error('请至少填写一项原件披露数值。');
 const body={scope:parent.series.scope,cash_snapshot_id:parent.id,previous_id:financialTip(view,parent.id)?.draft.id??null,values,eps:Object.hasOwn(values,'basic_eps')||Object.hasOwn(values,'diluted_eps')?eps:null};
 return {id:await financialSupplementId(body),...body};
}
