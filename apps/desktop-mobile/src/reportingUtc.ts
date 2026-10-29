import {parseEvidenceUtc} from "./researchEvidenceUtc";

/** The picker is labelled UTC; never let the browser's local timezone reinterpret it. */
export function utcInputValue(value:string):string {
 const ms=Number(value);
 if(value===""||!Number.isSafeInteger(ms)||ms<0||!Number.isFinite(new Date(ms).valueOf()))return "";
 const iso=new Date(ms).toISOString();
 return iso.slice(0,ms%1000?23:ms%60000?19:16);
}

export function utcInputMillis(value:string):string {
 if(!value)return "";
 try{return String(parseEvidenceUtc(value))}catch{return ""}
}

/** A source-local wall time plus an explicit UTC offset; never use the host timezone. */
export function sourceCutoffMillis(value:string,offsetMinutes:number):number|null{
 if(!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2})?$/.test(value)||!Number.isInteger(offsetMinutes)||offsetMinutes< -840||offsetMinutes>840)return null;
 const wall=value.length===16?`${value}:00`:value;
 const utcWall=Date.parse(`${wall}Z`);
 if(!Number.isSafeInteger(utcWall)||new Date(utcWall).toISOString().slice(0,19)!==wall)return null;
 const result=utcWall-offsetMinutes*60_000;
 return Number.isSafeInteger(result)?result:null;
}
