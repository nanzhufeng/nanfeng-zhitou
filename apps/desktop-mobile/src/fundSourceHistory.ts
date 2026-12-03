// Keep the IDs of every page in the current forward path. Returning to a newer
// page rereads it, so replace its ID list rather than assuming the read is frozen.
export function checkedSourceHistoryIds(rows:{receipt:{id:string}}[],before:string|null,back:boolean,previous:string[][]):string[][]{
 const ids=rows.map(row=>row.receipt.id);
 if(before&&!back){const seen=new Set(previous.flat());if(ids.some(id=>seen.has(id)))throw Error('来源历史分页与已读取页面交叠');}
 return back?[...previous.slice(0,-2),ids]:before?[...previous,ids]:[ids];
}
