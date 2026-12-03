import {decimal,money,priceSnapshot,snapshotProfitRows,sumMoney,type FundNavHistory} from './fundSnapshot';
import type {SavedFundSnapshot} from './fundSnapshotStore';
const ratio=(profit:string|undefined,base:string|undefined)=>profit===undefined||base===undefined||decimal(base)<=0n?undefined:money(decimal(profit)*10000000000n/decimal(base));
export function snapshotMetrics(saved:SavedFundSnapshot[],histories:Record<string,FundNavHistory>){
 const rows=saved.flatMap(s=>snapshotProfitRows(s.snapshot).map(row=>{const estimate=priceSnapshot(row,s.snapshot,histories[row.code]);
  // A quote is optional: the verified screenshot remains a dated observation.
  const price=estimate.value===undefined?{...estimate,value:row.amount,date:s.snapshot.asOf,held:row.held,cumulative:row.cumulative}:estimate;
  const daily=estimate;
  const latestDate=daily.latest===undefined?undefined:daily.latestDate;
  const dailyBase=daily?.value!==undefined&&daily.latest!==undefined?money(decimal(daily.value)-decimal(daily.latest)):undefined;
  const capital=price.value!==undefined&&price.held!==undefined?money(decimal(price.value)-decimal(price.held)):undefined;
  return {saved:s,row,price:{...price,latest:daily.latest},latestDate,dailyBase,latestRate:ratio(daily.latest,dailyBase),heldRate:ratio(price.held,capital),cumulativeRate:ratio(price.cumulative,row.cumulativeCapital),capital};}));
 const latestDates=[...new Set(rows.map(r=>r.latestDate).filter((d):d is string=>!!d))].sort();
 const dayDate=rows.length&&rows.every(r=>r.latestDate)&&latestDates.length===1?latestDates[0]:undefined;
 const sum=(values:(string|undefined)[])=>values.length&&values.every(v=>v!==undefined)?sumMoney(values as string[]):undefined;
 const total=saved.length?sum([...rows.map(r=>r.price.value),...saved.map(s=>s.snapshot.unallocated??'0')]):undefined,latest=sum(rows.map(r=>r.price.latest));
 // Each account owns its summary. Keep realized/lifetime gains in cumulative
 // profit and add only the current positions' value movement once.
 const accounts=saved.map(s=>{
  const positions=rows.filter(r=>r.saved===s),summary=s.snapshot.profitSummary;
  const change=sumMoney(positions.map(r=>money(decimal(r.price.value!)-decimal(r.row.amount))));
  const project=(value:string|undefined)=>value===undefined?undefined:money(decimal(value)+decimal(change));
  return {account:s.account,held:summary?.held===undefined?sum(positions.map(r=>r.price.held)):project(summary.held),cumulative:summary?.cumulative===undefined?sum(positions.map(r=>r.price.cumulative)):project(summary.cumulative),cumulativeCapital:summary?.cumulative===undefined?sum(positions.map(r=>r.row.cumulativeCapital)):summary.cumulativeCapital};
 });
 const held=sum(accounts.map(a=>a.held)),cumulative=sum(accounts.map(a=>a.cumulative));
 const heldCapital=total!==undefined&&held!==undefined?money(decimal(total)-decimal(held)):undefined;
 const cumCapital=sum(accounts.map(a=>a.cumulativeCapital));
 return {rows,accounts,total,latest,held,cumulative,dayDate,latestDates,dates:[...new Set(rows.map(r=>r.price.date).filter((d):d is string=>!!d))].sort(),latestRate:ratio(latest,sum(rows.map(r=>r.dailyBase))),heldRate:ratio(held,heldCapital),cumulativeRate:ratio(cumulative,cumCapital)};
}
