/** Source previews only: this endpoint does not disclose currency/accounting/share basis. */
export type NasdaqForecastRow={kind:'annual'|'quarterly';period:string;periodMonth:string;consensus:string|null;high:string|null;low:string|null;analysts:number|null;up:number|null;down:number|null};
export type NasdaqForecast={symbol:'MSFT';sourceUrl:string;fetchedMs:number;yearlyAsOf:string|null;quarterlyAsOf:string|null;currency:null;accountingBasis:null;shareBasis:null;publishedMs:null;captureAllowed:false;rows:NasdaqForecastRow[]};
const object=(v:unknown):Record<string,unknown>=>{if(!v||typeof v!=='object'||Array.isArray(v))throw Error('Nasdaq预期来源结构无法核对。');return v as Record<string,unknown>};
const epsFields=new Set(['consensusEPSForecast','highEPSForecast','lowEPSForecast']);
const exactDecimal=(value:string)=>/^-?(?:0|[1-9]\d*)(?:\.\d{1,28})?$/.test(value)&&value.length<=64&&BigInt(value.replace(/[-.]/g,''))<=79228162514264337593543950335n;
function preciseBody(raw:string){
 const changes:{start:number;end:number;text:string}[]=[];
 for(let i=0;i<raw.length;){
  if(raw[i]!=='"'){i++;continue;}const start=i++;while(i<raw.length){if(raw[i]==='\\'){i+=2;continue;}if(raw[i]==='"')break;i++;}const end=++i;
  let cursor=end;while(cursor<raw.length&&/\s/.test(raw[cursor]))cursor++;if(raw[cursor]!==':'||!epsFields.has(JSON.parse(raw.slice(start,end))))continue;
  cursor++;while(cursor<raw.length&&/\s/.test(raw[cursor]))cursor++;if(raw[cursor]==='"')continue;const from=cursor;while(cursor<raw.length&&!/[\s,}\]]/.test(raw[cursor]))cursor++;
  const value=raw.slice(from,cursor);if(value==='null')continue;
  if(!exactDecimal(value))throw Error('Nasdaq预期数值超出无损读取范围。');
  changes.push({start:from,end:cursor,text:JSON.stringify(value)});
 }
 for(const change of changes.reverse())raw=raw.slice(0,change.start)+change.text+raw.slice(change.end);return JSON.parse(raw);
}
const count=(v:unknown)=>{if(v===null)return null;if(typeof v!=='number'||!Number.isSafeInteger(v)||v<0||v>10000)throw Error('Nasdaq分析师或修订数量无法核对。');return v};
const asOf=(v:unknown)=>{if(v===null)return null;if(typeof v!=='string'||!v.trim()||v.length>128)throw Error('Nasdaq来源时间无法核对。');return v};
export function readNasdaqForecast(body:string,symbol:string,fetchedMs:number):NasdaqForecast{
 if(symbol!=='MSFT')throw Error('当前公司尚未核对Nasdaq预期来源。');
 if(!Number.isSafeInteger(fetchedMs)||fetchedMs<=0||fetchedMs>253402300799999||new TextEncoder().encode(body).length>65536)throw Error('Nasdaq回执大小或取得时间无法核对。');
 const root=object(preciseBody(body)),data=object(root.data);if(object(root.status).rCode!==200||data.symbol!=='msft')throw Error('Nasdaq公司或服务状态无法核对。');
 const rows:NasdaqForecastRow[]=[],seen=new Set<string>();
 for(const [section,kind] of [['yearlyForecast','annual'],['quarterlyForecast','quarterly']] as const){
  const value=object(data[section]),headers=object(value.headers);
  if(headers.fiscalEnd!==(kind==='annual'?'Fiscal Year End':'Fiscal Quarter End')||headers.consensusEPSForecast!=='Consensus EPS* Forecast'||!Array.isArray(value.rows)||value.rows.length>50)throw Error('Nasdaq预期字段或期间无法核对。');
  for(const item of value.rows){const row=object(item),period=row.fiscalEnd;
   const match=typeof period==='string'?/^(Mar|Jun|Sep|Dec) (20\d{2})$/.exec(period):null;
   if(!match||kind==='annual'&&match[1]!=='Jun'||seen.has(kind+'/'+period))throw Error('Nasdaq预期期间重复或不适用当前公司。');seen.add(kind+'/'+period);
   const decimal=(v:unknown)=>{if(v!==null&&(typeof v!=='string'||!exactDecimal(v)))throw Error('Nasdaq预期值缺失或无法核对。');return v as string|null};
   rows.push({kind,period:period as string,periodMonth:match[2]+'-'+({Mar:'03',Jun:'06',Sep:'09',Dec:'12'} as Record<string,string>)[match[1]],consensus:decimal(row.consensusEPSForecast),high:decimal(row.highEPSForecast),low:decimal(row.lowEPSForecast),analysts:count(row.noOfEstimates),up:count(row.up),down:count(row.down)});
  }
 }
 return {symbol:'MSFT',sourceUrl:'https://api.nasdaq.com/api/analyst/MSFT/earnings-forecast',fetchedMs,yearlyAsOf:asOf(object(data.yearlyForecast).asOf),quarterlyAsOf:asOf(object(data.quarterlyForecast).asOf),currency:null,accountingBasis:null,shareBasis:null,publishedMs:null,captureAllowed:false,rows};
}
