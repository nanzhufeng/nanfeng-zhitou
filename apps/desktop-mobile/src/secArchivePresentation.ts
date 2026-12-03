import {alibabaQuarterSource} from './alibabaQuarterDisclosure';
import {alibabaInlineSource,alibabaInlineFields} from './secAlibabaInline';
import {readResearchDocument} from './researchDocumentRead';
import {secIssuerProfile,type SecIssuerProfile} from './secIssuerProfiles';

export type SecArchivePresentation={title:string;company:string;ticker:string;cik:string;period:string;form:string;accession:string;filed:string;submissionsUrl:string;listingBinding?:SecIssuerProfile['listingBinding'];issuerInline?:{url:string;sha256:string;fields:typeof alibabaInlineFields};concepts:{tag:string;label:string;url:string;units:string[]}[]};
const cached=new WeakMap<object,SecArchivePresentation|null>();
const object=(value:unknown):value is Record<string,any>=>!!value&&typeof value==='object'&&!Array.isArray(value);
const date=(value:unknown):value is string=>typeof value==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(value)&&Number.isFinite(Date.parse(value+'T00:00:00Z'))&&new Date(value+'T00:00:00Z').toISOString().slice(0,10)===value;
/** A display of the archived API manifest, never a financial calculation or a report body. */
export function readSecArchivePresentation(fact:Record<string,unknown>):SecArchivePresentation|null{return readDecodedSecArchivePresentation(fact);}
export function readDecodedSecArchivePresentation(fact:Record<string,unknown>,decodedText?:string):SecArchivePresentation|null{
 if(decodedText===undefined&&cached.has(fact))return cached.get(fact)!;
 let result:SecArchivePresentation|null=null;
 try{
  const text=decodedText===undefined?readResearchDocument(fact.document):{available:true,text:decodedText};if(!text.available)throw Error();
  const a=JSON.parse(text.text);
  if(!object(a)||!['sec-annual-concepts-v1','sec-quarter-concepts-v1'].includes(a.format)||!/^\d{10}$/.test(a.cik)||!Number(a.cik)||!/^\d{10}-\d{2}-\d{6}$/.test(a.latest_accession)||!['10-K','10-Q','20-F'].includes(a.latest_form)||!date(a.latest_filed)||!object(a.latest_period)||!date(a.latest_period.start)||!date(a.latest_period.end)||a.latest_period.start>a.latest_period.end||!object(a.submissions)||a.submissions.url!==`https://data.sec.gov/submissions/CIK${a.cik}.json`||typeof a.submissions.body!=='string'||!Array.isArray(a.concepts)||!a.concepts.length||a.concepts.length>12)throw Error();
  const company=JSON.parse(a.submissions.body);
  if(!object(company)||String(company.cik).padStart(10,'0')!==a.cik||typeof company.name!=='string'||!company.name.trim()||company.name.length>256||typeof a.ticker!=='string'||!Array.isArray(company.tickers)||!company.tickers.includes(a.ticker))throw Error();
  const recent=company.filings?.recent,index=recent?.accessionNumber?.indexOf(a.latest_accession);
  if(!Number.isInteger(index)||index<0||recent.form[index]!==a.latest_form||recent.filingDate[index]!==a.latest_filed||recent.reportDate[index]!==a.latest_period.end)throw Error();
  const concepts:SecArchivePresentation['concepts']=[];
  for(const item of a.concepts){
   if(!object(item)||typeof item.body!=='string')throw Error();
   const c=JSON.parse(item.body);
   if(!object(c)||String(c.cik).padStart(10,'0')!==a.cik||c.taxonomy!=='us-gaap'||typeof c.tag!=='string'||!/^[A-Za-z][A-Za-z0-9]{0,127}$/.test(c.tag)||item.url!==`https://data.sec.gov/api/xbrl/companyconcept/CIK${a.cik}/us-gaap/${c.tag}.json`||typeof c.label!=='string'||c.label.length>512||!object(c.units)||concepts.some(p=>p.tag===c.tag))throw Error();
   const units=Object.keys(c.units);if(!units.length||units.some(unit=>!/^(?:[A-Z]{3}|shares|[A-Z]{3}\/shares)$/.test(unit)||!Array.isArray(c.units[unit])))throw Error();
   concepts.push({tag:c.tag,label:c.label,url:item.url,units});
  }
  if(a.issuer_inline&&(a.cik!=='0001577552'||a.issuer_inline.url!==alibabaInlineSource.url||a.issuer_inline.sha256!==alibabaInlineSource.sha256||typeof a.issuer_inline.body!=='string'))throw Error();
  const quarter=a.format==='sec-quarter-concepts-v1';
  if(quarter&&a.latest_form!=='10-Q'||!quarter&&!['10-K','20-F'].includes(a.latest_form))throw Error();
  let listingBinding:SecIssuerProfile['listingBinding'];
  if(a.listing_binding!==undefined){
   const b=a.listing_binding;if(!object(b))throw Error();
   const profile=secIssuerProfile({symbol:b.symbol,venue:b.venue,currency:b.trading_currency,kind:'stock'});
   const expected=profile?.listingBinding;
   if(!expected||profile?.cik!==a.cik||profile.ticker!==a.ticker||Object.entries(expected).some(([key,value])=>b[key]!==value))throw Error();
   listingBinding={...expected};
  }
  result={title:`${a.ticker} · SEC${quarter?'季度':'年度'}披露档案`,company:company.name,ticker:a.ticker,cik:a.cik,period:`${a.latest_period.start} — ${a.latest_period.end}`,form:a.latest_form,accession:a.latest_accession,filed:a.latest_filed,submissionsUrl:a.submissions.url,listingBinding,concepts,...(a.issuer_inline?{issuerInline:{url:a.issuer_inline.url,sha256:a.issuer_inline.sha256,fields:alibabaInlineFields}}:{})};
 }catch{/* Unknown or inconsistent archives keep the existing byte reader. */}
 cached.set(fact,result);return result;
}

export function researchOriginalTitle(fact:Record<string,unknown>,ordinal?:number){
 if(fact.document_sha256===alibabaQuarterSource.sha256)return '阿里2026年6月季度报告';
 if(typeof fact.title==='string'&&fact.title.trim())return fact.title;
 const archive=readSecArchivePresentation(fact);if(archive)return archive.title;
 const source=fact.canonical_source;
 if(object(source)&&typeof source.archive==='string'&&source.archive.trim())return source.archive;
 return `原文${ordinal?` ${ordinal}`:''}`;
}
