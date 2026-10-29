export type WatchlistSort={key:'price'|'change';direction:'ascending'|'descending'}|null;
/** Display ordering only. Never rounds decimals or changes followed declarations. */
function decimal(raw:string|undefined):{value:bigint;scale:number}|null{
 if(!raw)return null;
 const text=raw.trim().replace(/,/g,'').replace(/%$/,'');
 if(!/^[+-]?\d+(?:\.\d+)?$/.test(text)||text.length>256)return null;
 const [whole,fraction='']=text.split('.');
 return {value:BigInt(whole+fraction),scale:fraction.length};
}
export function sortWatchlistRows<T extends {price?:string;change?:string}>(rows:readonly T[],sort:WatchlistSort):T[]{
 if(!sort)return [...rows];
 return rows.map((row,index)=>({row,index,value:decimal(row[sort.key])})).sort((a,b)=>{
  if(!a.value||!b.value)return a.value?-1:b.value?1:a.index-b.index;
  const scale=Math.max(a.value.scale,b.value.scale),left=a.value.value*10n**BigInt(scale-a.value.scale),right=b.value.value*10n**BigInt(scale-b.value.scale);
  const order=left<right?-1:left>right?1:0;
  return (sort.direction==='ascending'?order:-order)||a.index-b.index;
 }).map(item=>item.row);
}
