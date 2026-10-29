const prefix='nanfeng.ordinary-watch-selection.v1:';
const validId=(value:unknown):value is string=>typeof value==='string'&&/^[0-9a-f]{32}$/.test(value);
const key=(scope?:string)=>scope&&scope.length<=512?prefix+scope:null;
export function readOrdinaryWatchSelection(scope?:string):string{
 const storageKey=key(scope);if(!storageKey)return '';
 try{const raw=window.localStorage.getItem(storageKey);if(!raw||raw.length>128)return '';const value=JSON.parse(raw);
  return value&&typeof value==='object'&&!Array.isArray(value)&&Object.keys(value).sort().join(',')==='jobId,version'&&value.version===1&&validId(value.jobId)?value.jobId:'';
 }catch{return '';}
}
export function writeOrdinaryWatchSelection(scope:string|undefined,jobId:string){
 const storageKey=key(scope);if(!storageKey||!validId(jobId))return;
 try{window.localStorage.setItem(storageKey,JSON.stringify({version:1,jobId}));}catch{/* Location failure must not block ordinary reads or authorize an action. */}
}
export function clearOrdinaryWatchSelection(scope?:string){const storageKey=key(scope);if(!storageKey)return;try{window.localStorage.removeItem(storageKey);}catch{/* Explicit display reset remains usable without storage. */}}
