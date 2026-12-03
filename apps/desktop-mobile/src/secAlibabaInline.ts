/** One reviewed issuer filing; no arbitrary URL, taxonomy or report-size expansion. */
export const alibabaInlineSource={url:'https://data.alibabagroup.com/ir_filings/SEC/BABA/000119312526231755/baba-20260331.htm',sha256:'a1c18b7529fc4a949c2d889c7a313ced957124bb9e8ecb88654c1ac0eb46cad1',bytes:11608812,accession:'0001193125-26-231755',periodEnd:'2026-03-31'} as const;
export const alibabaInlineFields={cost_of_revenue:{tag:'us-gaap:CostOfRevenue',label:'营业成本'},income_tax:{tag:'us-gaap:IncomeTaxExpenseBenefit',label:'所得税费用'},cash_capex:{tag:'baba:PaymentsToAcquireLandUseRightsPropertyAndEquipment',label:'现金资本支出（含土地使用权）'},share_compensation:{tag:'us-gaap:EmployeeBenefitsAndShareBasedCompensation',label:'股权激励费用总额（含现金及非现金结算）'}} as const;
export type AlibabaInline={url:string;sha256:string;body:string};
const limit=16*1024*1024;
export async function secDigest(bytes:Uint8Array){return [...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes as Uint8Array<ArrayBuffer>))].map(v=>v.toString(16).padStart(2,'0')).join('');}
export async function secGzip(bytes:Uint8Array,decode=false){
 const stream=new Blob([bytes as Uint8Array<ArrayBuffer>]).stream().pipeThrough(decode?new DecompressionStream('gzip'):new CompressionStream('gzip'));
 const reader=stream.getReader(),chunks:Uint8Array[]=[];let total=0;
 try{for(;;){const {done,value}=await reader.read();if(done)break;total+=value.length;if(total>(decode?limit:1048576))throw Error('阿里原件超出独立归档上限。');chunks.push(value);}}finally{await reader.cancel();}
 const result=new Uint8Array(total);let offset=0;for(const chunk of chunks){result.set(chunk,offset);offset+=chunk.length;}return result;
}
export async function readAlibabaInlineReceipt(body:string):Promise<AlibabaInline>{
 if(new TextEncoder().encode(body).length>1048576)throw Error('阿里原件传输超过上限。');
 const r=JSON.parse(body);
 if(r.format!=='sec-issuer-inline-gzip-v1'||r.url!==alibabaInlineSource.url||r.sha256!==alibabaInlineSource.sha256||r.original_bytes!==alibabaInlineSource.bytes||typeof r.gzip_base64!=='string'||!/^[A-Za-z0-9+/]+={0,2}$/.test(r.gzip_base64))throw Error('阿里原件身份或指纹不一致。');
 const bytes=await secGzip(Uint8Array.from(atob(r.gzip_base64),c=>c.charCodeAt(0)),true);
 if(bytes.length!==r.original_bytes||await secDigest(bytes)!==r.sha256)throw Error('阿里完整原件校验失败。');
 return {url:r.url,sha256:r.sha256,body:new TextDecoder('utf-8',{fatal:true}).decode(bytes)};
}
export async function checkedAlibabaInline(r:AlibabaInline){
 const bytes=new TextEncoder().encode(r.body);
 if(r.url!==alibabaInlineSource.url||r.sha256!==alibabaInlineSource.sha256||bytes.length!==alibabaInlineSource.bytes||await secDigest(bytes)!==r.sha256)throw Error('阿里归档原件不一致。');
 return r;
}
function attributes(raw:string){const result:Record<string,string>={};for(const m of raw.matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/gs)){const key=m[1].toLowerCase();if(key in result)throw Error('阿里披露属性重复。');result[key]=m[3];}return result;}
function text(block:string,tag:string){const m=[...block.matchAll(new RegExp(`<${tag}(?:\\s[^>]*)?>([^<]*)<\\/${tag}>`,'gi'))];if(m.length!==1)throw Error('阿里披露期间或身份缺失。');return m[0][1].trim();}
function validDate(s:string){if(!/^\d{4}-\d{2}-\d{2}$/.test(s)||!Number.isFinite(Date.parse(s+'T00:00:00Z'))||new Date(s+'T00:00:00Z').toISOString().slice(0,10)!==s)throw Error('阿里披露日期无效。');return s;}
/** Inert bounded scanning of numeric facts only; never execute or render issuer HTML. */
export function alibabaInlineAmounts(raw:string){
 if(new TextEncoder().encode(raw).length>limit)throw Error('阿里原件过大。');
 const contexts=new Map<string,{start:string;end:string}>(),units=new Set<string>();
 for(const m of raw.matchAll(/<xbrli:unit\b([^>]*)>([\s\S]*?)<\/xbrli:unit>/gi)){
  const a=attributes(m[1]);if(/^\s*<xbrli:measure>iso4217:CNY<\/xbrli:measure>\s*$/i.test(m[2]))units.add(a.id);
 }
 for(const m of raw.matchAll(/<xbrli:context\b([^>]*)>([\s\S]*?)<\/xbrli:context>/gi)){
  const a=attributes(m[1]),b=m[2];if(/<(?:xbrli:segment|xbrli:scenario|xbrldi:)/i.test(b)||!/<xbrli:startDate>/i.test(b))continue;
  if(text(b,'xbrli:identifier')!=='0001577552')continue;
  const start=validDate(text(b,'xbrli:startDate')),end=validDate(text(b,'xbrli:endDate')),days=(Date.parse(end)-Date.parse(start))/86400000+1;
  if(days<330||days>400)continue;if(contexts.has(a.id))throw Error('阿里披露期间标识重复。');contexts.set(a.id,{start,end});
 }
 const points=new Map<string,{start:string;end:string;cash_capex?:string;share_compensation?:string;cost_of_revenue?:string;income_tax?:string}>();
 for(const m of raw.matchAll(/<ix:nonFraction\b([^>]*)>([\s\S]*?)<\/ix:nonFraction>/gi)){
  const a=attributes(m[1]),field=Object.entries(alibabaInlineFields).find(([,v])=>v.tag===a.name)?.[0] as keyof typeof alibabaInlineFields|undefined;
  if(!field)continue;const context=contexts.get(a.contextref);if(!context||!units.has(a.unitref))continue;
  if(a.scale!=='6'||a.format!=='ixt:num-dot-decimal'||a['xsi:nil']||a.sign&&a.sign!=='-')throw Error('阿里披露单位或数值格式不支持。');
  const value=m[2].trim();if(!/^(?:\d+|\d{1,3}(?:,\d{3})+)$/.test(value))throw Error('阿里披露数值不能无损读取。');
  const amount=(BigInt(value.replaceAll(',',''))*1000000n*(a.sign==='-'?-1n:1n)).toString();
  const key=context.start+'/'+context.end,row=points.get(key)??{...context};if(row[field]!==undefined&&row[field]!==amount)throw Error('阿里同期间披露冲突。');row[field]=amount;points.set(key,row);
 }
 return [...points.values()];
}
/** The existing 1 MiB stored-document limit remains in force. Only this reviewed
 * complete filing bundle uses lossless gzip; extracted facts are never the original. */
export async function decodeSecArchive(bytes:Uint8Array){
 const compressed=bytes[0]===31&&bytes[1]===139;
 if(!bytes.length||bytes.length>1048576)throw Error('SEC归档大小无效。');
 const text=new TextDecoder('utf-8',{fatal:true}).decode(compressed?await secGzip(bytes,true):bytes),archive=JSON.parse(text);
 if(compressed){if(archive.format!=='sec-annual-concepts-v1'||archive.cik!=='0001577552'||!archive.issuer_inline)throw Error('SEC压缩档案范围无效。');await checkedAlibabaInline(archive.issuer_inline);}
 else if(archive.issuer_inline)throw Error('阿里全文仅接受独立压缩归档。');
 return {archive,text};
}
