import {decimal,money,priceSnapshot,sumMoney,type FundNavHistory} from './fundSnapshot';
import type {SavedFundSnapshot} from './fundSnapshotStore';
const ratio=(profit:string|undefined,base:string|undefined)=>profit===undefined||base===undefined||decimal(base)<=0n?undefined:money(decimal(profit)*10000000000n/decimal(base));
export function snapshotMetrics(saved:SavedFundSnapshot[],histories:Record<string,FundNavHistory>){
 const codes=[...new Set(saved.flatMap(s=>s.snapshot.rows.map(r=>r.code)))];
 const dayDate=codes.length&&codes.every(code=>histories[code]?.points.length)?codes.map(code=>histories[code].points.at(-1)!.date).sort()[0]:undefined;
 const rows=saved.flatMap(s=>s.snapshot.rows.map(row=>{const estimate=priceSnapshot(row,s.snapshot,histories[row.code]);
  // A quote is optional: the verified screenshot remains a dated observation.
  const price=estimate.value===undefined?{...estimate,value:row.amount,date:s.snapshot.asOf,held:row.held,cumulative:row.cumulative}:estimate;
  const daily=dayDate?priceSnapshot(row,s.snapshot,histories[row.code],dayDate):null;
  const dailyBase=daily?.value!==undefined&&daily.latest!==undefined?money(decimal(daily.value)-decimal(daily.latest)):undefined;
  const capital=price.value!==undefined&&price.held!==undefined?money(decimal(price.value)-decimal(price.held)):undefined;
  return {saved:s,row,price:{...price,latest:daily?.latest},dailyBase,latestRate:ratio(daily?.latest,dailyBase),heldRate:ratio(price.held,capital),cumulativeRate:ratio(price.cumulative,row.cumulativeCapital),capital};}));
 const sum=(values:(string|undefined)[])=>values.length&&values.every(v=>v!==undefined)?sumMoney(values as string[]):undefined;
 const total=sum(rows.map(r=>r.price.value)),latest=sum(rows.map(r=>r.price.latest));
 // Only the visible current positions; account lifetime profit is outside this view.
 const held=sum(rows.map(r=>r.price.held)),cumulative=sum(rows.map(r=>r.price.cumulative));
 const heldCapital=total!==undefined&&held!==undefined?money(decimal(total)-decimal(held)):undefined;
 const cumCapital=sum(rows.map(r=>r.row.cumulativeCapital));
 return {rows,total,latest,held,cumulative,dayDate,dates:[...new Set(rows.map(r=>r.price.date).filter((d):d is string=>!!d))].sort(),latestRate:ratio(latest,sum(rows.map(r=>r.dailyBase))),heldRate:ratio(held,heldCapital),cumulativeRate:ratio(cumulative,cumCapital)};
}
