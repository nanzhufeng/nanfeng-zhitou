import {cashCanonical,cashTime,sameCashScope,type CashSnapshot,type CashSeries,type CashPeriod} from './cashQualityRead';
import type {FinancialSupplement} from './companyFinancialSupplement';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
export type FinancialQuery={series:CashSeries;kind:CashPeriod['kind'];period_end:string;as_of_ms:number;known_ms:number};
export type FinancialRead={algorithm:'company-financials-v1';status:'available'|'no_source'|'source_conflict'|'source_unavailable'|'no_supplement';snapshot:CashSnapshot|null;supplement:FinancialSupplement|null};
const obj=(v:unknown):v is Record<string,any>=>Boolean(v)&&typeof v==='object'&&!Array.isArray(v);
export const financialReadStatusNames={available:'已核对原件披露字段',no_source:'所选期间或时点没有可核对的财报来源。',source_conflict:'同一期间存在冲突来源，请先核对原件。',source_unavailable:'所选来源缺失或已过期，数值保持未知。',no_supplement:'本期间尚无已核对的补充字段，可在财务报表中补充同份原件。'};
export function checkedReportedFinancials(reply:unknown,query:FinancialQuery,data:OrdinaryOverviewData):FinancialRead{
 if(!obj(reply)||!obj(reply.reported_financials)||cashCanonical(reply.reported_financials.query)!==cashCanonical(query)||!data.cash||!data.financial)throw Error('披露财报回执与当前查询或来源不一致。');
 const r=reply.reported_financials.result;
 if(!obj(r)||r.algorithm!=='company-financials-v1'||!Object.hasOwn(financialReadStatusNames,r.status)||Object.keys(r).sort().join(',')!=='algorithm,snapshot,status,supplement')throw Error('披露财报回执格式无法核对。');
 if(r.snapshot===null){if(r.status==='no_source'&&data.cash.snapshots.some(p=>cashCanonical(p.series)===cashCanonical(query.series)&&p.period.kind===query.kind&&p.period.end===query.period_end&&p.observed_ms<=query.as_of_ms&&p.recorded_ms<=query.known_ms))throw Error('空来源回执与现存财报不一致。');if(!['no_source','source_conflict'].includes(r.status)||r.supplement!==null)throw Error('披露财报来源状态无法核对。');return r as FinancialRead;}
 const parent=data.cash.snapshots.find(p=>p.id===r.snapshot?.id);
 if(!parent||cashCanonical(parent)!==cashCanonical(r.snapshot)||cashCanonical(parent.series)!==cashCanonical(query.series)||parent.period.kind!==query.kind||parent.period.end!==query.period_end||parent.observed_ms>query.as_of_ms||parent.recorded_ms>query.known_ms)throw Error('披露财报期间、口径或时点不一致。');
 if(r.status==='available'){
  const p=data.financial.supplements.find(p=>p.draft.id===r.supplement?.draft?.id);
  if(parent.quality!=='available'||!p||cashCanonical(p)!==cashCanonical(r.supplement)||p.draft.cash_snapshot_id!==parent.id||!sameCashScope(p.draft.scope,query.series.scope)||!cashTime(p.recorded_ms)||p.recorded_ms>query.known_ms||data.financial.supplements.some(n=>n.draft.previous_id===p.draft.id&&n.recorded_ms<=query.known_ms))throw Error('披露财报补充版本与知识时点无法核对。');
 }else if(r.supplement!==null||r.status==='no_source'||r.status==='no_supplement'&&(parent.quality!=='available'||data.financial.supplements.some(p=>p.draft.cash_snapshot_id===parent.id&&p.recorded_ms<=query.known_ms)))throw Error('披露财报来源状态无法核对。');
 return r as FinancialRead;
}
