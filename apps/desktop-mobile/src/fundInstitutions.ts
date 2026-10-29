export type FundInstitution={version:1;id:string;owner:string;label:string;kind:'direct_sales'|'sales_channel';recorded_ms:number};
const directNames:Record<string,string>={southern:'南方直销',ccb:'建信直销',huaan:'华安直销',invesco_great_wall:'景顺长城直销',gf:'广发直销'};
export function fundInstitutionRecord(platform:string,owner:string|undefined,rows:readonly FundInstitution[]|undefined):FundInstitution|null{
 if(!owner||!/^institution_[0-9a-f]{32}$/.test(platform))return null;
 const matches=(rows??[]).filter(row=>row?.id===platform.slice(12));
 if(matches.length!==1)return null;
 const row=matches[0];
 return row.version===1&&row.owner===owner&&typeof row.label==='string'&&row.label.trim()===row.label&&row.label.length>0&&new TextEncoder().encode(row.label).length<=120&&!/[\u0000-\u001f\u007f]/.test(row.label)&&!row.label.includes('://')&&!row.label.includes('@')&&['direct_sales','sales_channel'].includes(row.kind)&&Number.isSafeInteger(row.recorded_ms)&&row.recorded_ms>0?row:null;
}
export function fundChannelName(platform:string,owner:string|undefined,rows:readonly FundInstitution[]|undefined):string{
 return Object.prototype.hasOwnProperty.call(directNames,platform)?directNames[platform]:fundInstitutionRecord(platform,owner,rows)?.label??'购买渠道待核对';
}
export function fundInstitutionOptions(view:{institutions?:FundInstitution[];accounts:{account:{owner?:string;platform:string}}[]} | null):Record<string,string>{
 const result:Record<string,string>={};
 for(const row of view?.institutions??[]){const platform=`institution_${row.id}`,accounts=view?.accounts.filter(a=>a.account.platform===platform)??[];if(!accounts.length||!accounts.every(a=>fundInstitutionRecord(platform,a.account.owner,view?.institutions)))continue;result[platform]=row.label;}
 for(const name of new Set(Object.values(result))){const keys=Object.keys(result).filter(k=>result[k]===name);if(keys.length>1)keys.forEach((key,index)=>result[key]=`${name} · 渠道${index+1}`);}
 return result;
}
export function newFundInstitutionPlatform():string{
 if(!globalThis.crypto?.randomUUID)throw Error('当前环境无法建立安全的购买渠道标识，请稍后重试。');
 return `institution_${globalThis.crypto.randomUUID().replaceAll('-','')}`;
}
