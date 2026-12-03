import type {OrdersView} from './FundOrderPanel';
function record(v:unknown):v is Record<string,unknown>{return typeof v==='object'&&v!==null&&!Array.isArray(v)}
const text=(v:unknown)=>typeof v==='string'&&!!v.trim();
// An incomplete read or an invalid explicit cancellation must not replace the
// last valid history while its exact preview is still being reconciled.
export function checkedFundOrderHistory(value:unknown):OrdersView{
 if(!record(value)||!Number.isSafeInteger(value.at_ms)||!Array.isArray(value.rows)||!Array.isArray(value.facts))throw Error('基金订单视图未完整返回');
 const cancellations=new Set<string>();
 for(const fact of value.facts){
  if(!record(fact))throw Error('基金订单历史记录无效');
  if(fact.kind!=='cancelled')continue;
  if(!text(fact.id)||!text(fact.target_id)||!['candidate','confirmation','termination'].includes(String(fact.preview_kind))||!Number.isSafeInteger(fact.recorded_ms)||Number(fact.recorded_ms)<0||cancellations.has(String(fact.id)))throw Error('基金取消回执缺失、无效或重复');
  cancellations.add(String(fact.id));
 }
 return value as OrdersView;
}
