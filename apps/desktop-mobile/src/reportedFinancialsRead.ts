import {cashCanonical,cashTime,sameCashScope,type CashSnapshot,type CashSeries,type CashPeriod} from './cashQualityRead';
import type {FinancialSupplement} from './companyFinancialSupplement';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
export type FinancialQuery={series:CashSeries;kind:CashPeriod['kind'];period_end:string;as_of_ms:number;known_ms:number};
export type FinancialRead={algorithm:'company-financials-v1';status:'available'|'no_source'|'source_conflict'|'source_unavailable'|'no_supplement';snapshot:CashSnapshot|null;supplement:FinancialSupplement|null;gross_margin?:GrossMargin;operating_margin?:OperatingMargin};
export type GrossMargin={status:'available'|'missing'|'non_positive_revenue'|'conflicting_profit'|'invalid_cost'|'overflow';basis:'disclosed_profit'|'revenue_less_cost'|null;percent:string|null};
export type OperatingMargin={status:'available'|'missing'|'non_positive_revenue'|'overflow';percent:string|null};
const obj=(v:unknown):v is Record<string,any>=>Boolean(v)&&typeof v==='object'&&!Array.isArray(v);
export const financialReadStatusNames={available:'已核对原件披露字段',no_source:'所选期间或时点没有可核对的财报来源。',source_conflict:'同一期间存在冲突来源，请先核对原件。',source_unavailable:'所选来源缺失或已过期，数值保持未知。',no_supplement:'本期间尚无已核对的补充字段，可在财务报表中补充同份原件。'};
export function checkedReportedFinancials(reply:unknown,query:FinancialQuery,data:OrdinaryOverviewData):FinancialRead{
 if(!obj(reply)||!obj(reply.reported_financials)||cashCanonical(reply.reported_financials.query)!==cashCanonical(query)||!data.cash||!data.financial)throw Error('披露财报回执与当前查询或来源不一致。');
 const r=reply.reported_financials.result;
 if(!obj(r)||r.algorithm!=='company-financials-v1'||!Object.hasOwn(financialReadStatusNames,r.status)||!['algorithm','snapshot','status','supplement'].every(k=>Object.hasOwn(r,k))||Object.keys(r).some(k=>!['algorithm','snapshot','status','supplement','gross_margin','operating_margin'].includes(k)))throw Error('披露财报回执格式无法核对。');
 if(r.gross_margin!==undefined){const g=r.gross_margin;if(r.status!=='available'||!obj(g)||Object.keys(g).sort().join(',')!=='basis,percent,status'||!['available','missing','non_positive_revenue','conflicting_profit','invalid_cost','overflow'].includes(g.status)||(g.status==='available'?(!['disclosed_profit','revenue_less_cost'].includes(g.basis)||typeof g.percent!=='string'||!/^[-]?\d+(\.\d+)?$/.test(g.percent)):(g.basis!==null||g.percent!==null)))throw Error('毛利率回执无法核对。');}
 if(r.operating_margin!==undefined){const m=r.operating_margin;if(r.status!=='available'||!obj(m)||Object.keys(m).sort().join(',')!=='percent,status'||!['available','missing','non_positive_revenue','overflow'].includes(m.status)||(m.status==='available'?typeof m.percent!=='string'||!/^[-]?\d+(\.\d+)?$/.test(m.percent):m.percent!==null))throw Error('营业利润率回执无法核对。');}
 if(r.snapshot===null){if(r.status==='no_source'&&data.cash.snapshots.some(p=>cashCanonical(p.series)===cashCanonical(query.series)&&p.period.kind===query.kind&&p.period.end===query.period_end&&p.observed_ms<=query.as_of_ms&&p.recorded_ms<=query.known_ms))throw Error('空来源回执与现存财报不一致。');if(!['no_source','source_conflict'].includes(r.status)||r.supplement!==null)throw Error('披露财报来源状态无法核对。');return r as FinancialRead;}
 const parent=data.cash.snapshots.find(p=>p.id===r.snapshot?.id);
 if(!parent||cashCanonical(parent)!==cashCanonical(r.snapshot)||cashCanonical(parent.series)!==cashCanonical(query.series)||parent.period.kind!==query.kind||parent.period.end!==query.period_end||parent.observed_ms>query.as_of_ms||parent.recorded_ms>query.known_ms)throw Error('披露财报期间、口径或时点不一致。');
 if(r.status==='available'){
  const p=data.financial.supplements.find(p=>p.draft.id===r.supplement?.draft?.id);
  if(parent.quality!=='available'||!p||cashCanonical(p)!==cashCanonical(r.supplement)||p.draft.cash_snapshot_id!==parent.id||!sameCashScope(p.draft.scope,query.series.scope)||!cashTime(p.recorded_ms)||p.recorded_ms>query.known_ms||data.financial.supplements.some(n=>n.draft.previous_id===p.draft.id&&n.recorded_ms<=query.known_ms))throw Error('披露财报补充版本与知识时点无法核对。');
  if(r.gross_margin?.status==='available'&&(parent.revenue===null||Number(parent.revenue)<=0||(r.gross_margin.basis==='disclosed_profit'?p.draft.values.gross_profit===undefined:p.draft.values.cost_of_revenue===undefined)))throw Error('毛利率来源字段无法核对。');
  if(r.operating_margin?.status==='available'&&(parent.revenue===null||Number(parent.revenue)<=0||p.draft.values.operating_income===undefined))throw Error('营业利润率来源字段无法核对。');
 }else if(r.supplement!==null||r.status==='no_source'||r.status==='no_supplement'&&(parent.quality!=='available'||data.financial.supplements.some(p=>p.draft.cash_snapshot_id===parent.id&&p.recorded_ms<=query.known_ms)))throw Error('披露财报来源状态无法核对。');
 return r as FinancialRead;
}
