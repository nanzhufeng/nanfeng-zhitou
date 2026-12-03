/** Only platform IDs are persisted. Financial records remain in their original stores. */
export const assetPlatforms=['ibkr','funds','eastmoney'] as const;
export type AssetPlatform=typeof assetPlatforms[number];
export const platformNames:Record<AssetPlatform,string>={ibkr:'盈透',funds:'基金',eastmoney:'东方财富'};
type StoragePort=Pick<Storage,'getItem'|'setItem'|'removeItem'>;
const key=(owner:string)=>'nanfeng.asset-platform-range.v1:'+JSON.stringify(owner);
export function readPlatformRange(storage:StoragePort,owner:string):{visible:AssetPlatform[];error?:string}{
 try{const raw=storage.getItem(key(owner));if(raw===null)return {visible:[...assetPlatforms]};const value:unknown=JSON.parse(raw);if(!Array.isArray(value)||value.some(v=>!assetPlatforms.includes(v))||new Set(value).size!==value.length)throw Error();return {visible:assetPlatforms.filter(p=>value.includes(p))};}
 catch{return {visible:[...assetPlatforms],error:'平台显示配置读取失败，请重试。'};}
}
export function savePlatformRange(storage:StoragePort,owner:string,visible:readonly AssetPlatform[]):{ok:boolean;error?:string}{
 let prior:string|null=null,read=false;
 try{prior=storage.getItem(key(owner));read=true;const next=JSON.stringify(assetPlatforms.filter(p=>visible.includes(p)));storage.setItem(key(owner),next);if(storage.getItem(key(owner))!==next)throw Error();return {ok:true};}
 catch{if(read)try{if(prior===null)storage.removeItem(key(owner));else storage.setItem(key(owner),prior);}catch{/* Caller keeps the displayed range and reports failure. */}return {ok:false,error:'平台显示配置未能保存，当前范围保持不变。请稍后重试。'};}
}
export function visiblePlatformSelection(current:AssetPlatform,visible:readonly AssetPlatform[]):AssetPlatform|null{
 if(visible.includes(current))return current;
 const index=assetPlatforms.indexOf(current);for(let step=1;step<=assetPlatforms.length;step++){const next=assetPlatforms[(index+step)%assetPlatforms.length];if(visible.includes(next))return next;}return null;
}
