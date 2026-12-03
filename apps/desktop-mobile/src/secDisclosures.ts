/** Official public XBRL input adapter. Saved financial truth remains with the ordinary Store. */
export type SecAnnualPoint={start:string;end:string;fiscalLabel:string;value:string;filed:string;accession:string;form:string;publishedMs?:number};
export type SecAnnualDisclosure={cik:string;ticker:string;name:string;exchange:string;taxonomy:string;tag:string;unit:string;annual:SecAnnualPoint[]};
type SecExpected={tag:string;unit:string;issuer?:{cik:string;annualForm:'10-K'|'20-F'}};
type SecRequest=[submissions:string,concept:string,ticker:string,expected:SecExpected,nowMs:number];
const object=(v:unknown):Record<string,unknown>=>{if(!v||typeof v!=='object'||Array.isArray(v))throw Error('SEC披露结构无法核对。');return v as Record<string,unknown>};
const parse=(raw:string)=>{if(!raw||raw.length>1_048_576)throw Error('SEC单项披露为空或超过读取上限。');return object(JSON.parse(raw))};
// Validate raw fact-number tokens before numeric decoding can erase a fraction.
// Scan JSON strings as strings, so description text cannot masquerade as a key.
function decimalLiteral(raw:string){
 if(!/^-?(?:0|[1-9]\d*)(?:\.\d+)?$/.test(raw)||raw.length>96)throw Error('SEC小数或指数值超出无损精度通道。');
 const [whole,fraction='']=raw.replace(/^-/,'').split('.');
 if(fraction.length>28||BigInt(whole+fraction)>79228162514264337593543950335n)throw Error('SEC小数超出财务精度范围。');
 const tail=fraction.replace(/0+$/,'');const value=whole+(tail?'.'+tail:'');return raw.startsWith('-')&&BigInt(whole+fraction)!==0n?'-'+value:value;
}
function reportedConcept(raw:string,decimal=false){
 const result=parse(raw),replacements:{from:number;to:number;value:string}[]=[];
 for(let i=0;i<raw.length;){
  if(raw[i]!==String.fromCharCode(34)){i++;continue;}
  const start=i++;while(i<raw.length){if(raw[i]==='\\'){i+=2;continue;}if(raw[i]===String.fromCharCode(34))break;i++;}
  const end=++i;let cursor=end;while(/\s/.test(raw[cursor]??'')&&cursor<raw.length)cursor++;
  if(raw[cursor]!==':')continue;
  const key=JSON.parse(raw.slice(start,end));if(key!=='val')continue;
  cursor++;while(cursor<raw.length&&/\s/.test(raw[cursor]))cursor++;const from=cursor;
  while(cursor<raw.length&&!/[\s,}\]]/.test(raw[cursor]))cursor++;
  const literal=raw.slice(from,cursor);
  if(decimal)replacements.push({from,to:cursor,value:JSON.stringify(decimalLiteral(literal))});
  else if(!/^-?(?:0|[1-9]\d*)$/.test(literal))throw Error('SEC小数或指数值需要无损精度通道，未按整数读取。');
 }
 if(!decimal)return result;
 let precise=raw;for(const p of replacements.reverse())precise=precise.slice(0,p.from)+p.value+precise.slice(p.to);return parse(precise);
}
function cik(value:unknown){const text=typeof value==='string'?value:typeof value==='number'&&Number.isSafeInteger(value)?String(value):'';if(!/^[0-9]{1,10}$/.test(text)||Number(text)===0)throw Error('SEC公司身份无效。');return text.padStart(10,'0')}
function date(value:unknown){if(typeof value!=='string'||!/^\d{4}-\d{2}-\d{2}$/.test(value))throw Error('SEC披露日期无法核对。');const ms=Date.parse(value+'T00:00:00Z');if(!Number.isFinite(ms)||new Date(ms).toISOString().slice(0,10)!==value)throw Error('SEC披露日期无效。');return {text:value,ms}}

/** Annual reported facts only: no quarterly subtraction, per-share inference, FX conversion or forecasts. */
function readReportedDisclosure(submissions:string,concept:string,ticker:string,expected:SecExpected,nowMs:number,decimal=false,instant=false,quarter=false):SecAnnualDisclosure{
 if(!Number.isSafeInteger(nowMs)||nowMs<=0||nowMs>253402300799999)throw Error('采集时间无效。');
 if(!/^[A-Z][A-Z0-9.-]{0,23}$/.test(ticker)||!/^[A-Za-z][A-Za-z0-9]{0,127}$/.test(expected.tag)||!/^(?:[A-Z]{3}|shares|[A-Z]{3}\/shares)$/.test(expected.unit))throw Error('SEC披露请求口径无效。');
 const company=parse(submissions),facts=reportedConcept(concept,decimal),identity=cik(company.cik);
 if(expected.issuer&&(identity!==cik(expected.issuer.cik)||!['10-K','20-F'].includes(expected.issuer.annualForm)))throw Error('SEC公司身份或年度申报类型不一致。');
 if(identity!==cik(facts.cik)||facts.taxonomy!=='us-gaap'||facts.tag!==expected.tag)throw Error('SEC公司、会计分类或披露字段不一致。');
 const tickers=company.tickers,exchanges=company.exchanges;
 if(!Array.isArray(tickers)||!Array.isArray(exchanges)||tickers.length!==exchanges.length||tickers.length>100)throw Error('SEC上市身份未核对。');
 const listing=tickers.indexOf(ticker);if(listing<0||typeof exchanges[listing]!=='string'||!exchanges[listing])throw Error('SEC公司与所选上市代码不一致。');
 if(typeof company.name!=='string'||!company.name.trim())throw Error('SEC公司名称缺失。');
 const values=object(facts.units)[expected.unit];if(!Array.isArray(values)||values.length>20000)throw Error('SEC披露未提供所需单位，未换算或补零。');
 const recent=company.filings?object(object(company.filings).recent):{},accessions=Array.isArray(recent.accessionNumber)?recent.accessionNumber:[],acceptance=Array.isArray(recent.acceptanceDateTime)?recent.acceptanceDateTime:[];
 const today=new Date(nowMs).toISOString().slice(0,10),periods=new Map<string,SecAnnualPoint>();
 for(const value of values){
  const row=object(value),form=quarter?'10-Q':expected.issuer?.annualForm??'10-K';if(typeof row.form!=='string'||row.form!==form&&row.form!==form+'/A')continue;
  const start=date(instant?row.end:row.start),end=date(row.end),filed=date(row.filed),days=(end.ms-start.ms)/86400000+1;
  if(!instant&&(quarter?(days<70||days>110):(days<330||days>400))||end.text>today||filed.text>today)continue;
  if(filed.text<end.text||typeof row.accn!=='string'||!/^\d{10}-\d{2}-\d{6}$/.test(row.accn))throw Error('SEC申报时间或原申报标识无法核对。');
  // This first adapter accepts exact integer cash amounts/shares. Decimal concepts
  // need a lossless decimal input path; a rounded JS number must never enter storage.
  if(decimal?typeof row.val!=='string':typeof row.val!=='number'||!Number.isSafeInteger(row.val))throw Error('SEC披露数值超出精确范围，未采用舍入值。');
  const position=accessions.indexOf(row.accn),stamp=position<0?NaN:Date.parse(String(acceptance[position]??''));
  const publishedMs=Number.isSafeInteger(stamp)&&stamp>=end.ms&&stamp<=nowMs?stamp:undefined;
  const point:SecAnnualPoint={start:start.text,end:end.text,fiscalLabel:`期末${end.text}`,value:String(row.val),filed:filed.text,accession:row.accn,form:row.form,...(publishedMs===undefined?{}:{publishedMs})};
  const key=start.text+'/'+end.text,old=periods.get(key);
  if(old&&old.filed>point.filed)continue;
  if(old&&old.filed===point.filed){
   if(old.value!==point.value){if(old.publishedMs===undefined||point.publishedMs===undefined||old.publishedMs===point.publishedMs)throw Error('SEC同日披露数值冲突，请核对原申报。');if(old.publishedMs>point.publishedMs)continue;}
   else if((old.publishedMs??0)>=(point.publishedMs??0))continue;
  }
  periods.set(key,point);
 }
 const annual=[...periods.values()].sort((a,b)=>a.end.localeCompare(b.end)||a.start.localeCompare(b.start));
 if(new Set(annual.map(p=>p.end)).size!==annual.length)throw Error('SEC同一期末存在多个年度区间，未自动合并。');
 return {cik:identity,ticker,name:company.name,exchange:exchanges[listing] as string,taxonomy:'us-gaap',tag:expected.tag,unit:expected.unit,annual};
}
export function readSecAnnualDisclosure(...args:SecRequest){return readReportedDisclosure(...args);}
/** EPS uses raw JSON decimal tokens, never a JavaScript floating-point value. */
export function readSecDecimalAnnualDisclosure(...args:Parameters<typeof readSecAnnualDisclosure>){return readReportedDisclosure(...args,true);}
/** Balance-sheet facts are endpoints. They acquire no synthetic reporting start. */
export function readSecInstantDisclosure(...args:Parameters<typeof readSecAnnualDisclosure>){const {annual,...metadata}=readReportedDisclosure(...args,false,true);return {...metadata,points:annual.map(({start:_,fiscalLabel:__,...point})=>point)};}

/** Direct 10-Q intervals only; never derive a quarter from cumulative values. */
export function readSecQuarterDisclosure(submissions:string,concept:string,ticker:string,expected:SecExpected,nowMs:number,decimal=false,instant=false){return readReportedDisclosure(submissions,concept,ticker,expected,nowMs,decimal,instant,true);}
