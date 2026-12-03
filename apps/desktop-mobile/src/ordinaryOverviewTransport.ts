import {invoke} from '@tauri-apps/api/core';

type Request=(command:string,args:{request:unknown;initializeMissing?:boolean;compactDocuments?:boolean})=>Promise<unknown>;
const object=(value:unknown):value is Record<string,any>=>Boolean(value)&&typeof value==='object'&&!Array.isArray(value);
const invalid=()=>new Error('普通资料原件传输无法核对，请重新读取。');
/** Transport only. Consumers still validate the complete original receipt. */
export async function readOrdinaryOverview(args:{request:unknown;initializeMissing?:boolean},request:Request=invoke):Promise<unknown>{
 const wire=await request('ordinary_security_overview',{...args,compactDocuments:true});
 if(!object(wire)||!Object.hasOwn(wire,'ordinary_overview_transport'))return wire;
 if(wire.ordinary_overview_transport!=='documents-base64-v1'||!object(wire.overview)||!Array.isArray(wire.documents))throw invalid();
 const documents:number[][]=[];
 for(const encoded of wire.documents){
  if(typeof encoded!=='string')throw invalid();
  let binary:string;try{binary=atob(encoded)}catch{throw invalid()}
  const bytes=new Array<number>(binary.length);
  // Bounded expansion prevents a large archived document from monopolizing UI.
  for(let start=0;start<binary.length;start+=65536){
   const end=Math.min(start+65536,binary.length);
   for(let i=start;i<end;i++)bytes[i]=binary.charCodeAt(i);
   if(end<binary.length)await new Promise<void>(resolve=>setTimeout(resolve,0));
  }
  documents.push(bytes);
 }
 for(const rows of [wire.overview.research_view?.facts,wire.overview.valuation_view?.research]){
  if(rows===undefined)continue;
  if(!Array.isArray(rows))throw invalid();
  for(const row of rows){
   if(row?.kind!=='original')continue;
   const reference=row.fact?.document,index=reference?.document_index;
   if(!object(reference)||Object.keys(reference).length!==1||!Number.isSafeInteger(index)||index<0||index>=documents.length)throw invalid();
   row.fact.document=documents[index].slice();
  }
 }
 return wire.overview;
}
