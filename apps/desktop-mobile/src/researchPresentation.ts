/** Display labels only. Stored identifiers and source text remain unchanged. */
export function researchBranch(value:unknown){return value==='main'?'主线':typeof value==='string'&&value.trim()?value:'未指定分支';}
export function researchTime(value:unknown){return typeof value==='number'&&Number.isFinite(value)&&value>=0&&value<=253402300799999?new Intl.DateTimeFormat('zh-CN',{dateStyle:'medium',timeStyle:'short'}).format(value):'未提供';}
export function researchSource(value:unknown){
 if(!value||typeof value!=='object')return '来源未提供';
 const ref=value as Record<string,unknown>;
 if(typeof ref.url==='string'){try{return new URL(ref.url).hostname}catch{return '网址来源';}}
 return typeof ref.archive==='string'?'本地档案':'来源未提供';
}
