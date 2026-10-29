/** Readable UTC presentation only; source timestamps and editor values stay unchanged. */
export function formatWorkspaceTime(value:number|string|null|undefined,compact=false):string {
 if(value===null||value===undefined||typeof value==='string'&&!/^-?\d+$/.test(value))return '时间待核对';
 const stamp=Number(value);if(!Number.isFinite(stamp)||Math.abs(stamp)>8.64e15)return '时间待核对';
 const iso=new Date(stamp).toISOString();return (compact?iso.slice(0,iso.indexOf('T')+6):iso.slice(0,-1)).replace('T',' ')+' UTC';
}
