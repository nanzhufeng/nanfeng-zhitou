import type {OriginalScope} from './researchOriginalDraft';
import {readResearchDocument} from './researchDocumentRead';
import {readResearchArchive,type ArchiveExtraction} from './researchArchiveRead';
export type EvidenceOriginal={id:string;scope:OriginalScope;canonical_source:{url:string}|{archive:string};published_ms:number;collected_ms:number;document:number[];document_sha256:string;archive_extraction?:ArchiveExtraction};
export async function readEvidenceOriginal(original:EvidenceOriginal){
 if(original.archive_extraction){
  const x=await readResearchArchive(original as unknown as Record<string,unknown>);
  return {text:x.text,positions:x.format==='pdf'?x.pages:x.paragraphs,unit:x.format==='pdf'?'PDF页':x.format==='png'||x.format==='jpeg'?'OCR行':'DOCX段落',reference:{original_sha256:original.document_sha256,parser_version:x.parser_version,format:x.format}};
 }
 const read=readResearchDocument(original.document);if(!read.available)throw new Error(read.reason);
 return {text:read.text,positions:[],unit:'原文',reference:null};
}
export type EvidenceInput={title:string;author:string;kind:'public_fact'|'author_opinion'|'model_inference';start:number;end:number;locatorLabel:string;applicableFromMs:number;applicableToMs:number|null;model:string;promptVersion:string};
export type EvidencePrior={id:string;scope:OriginalScope;collected_ms:number};
export async function prepareEvidenceDraft(input:EvidenceInput,original:EvidenceOriginal,scope:OriginalScope,id:string,now:number,previous:EvidencePrior|null=null):Promise<Record<string,unknown>>{
 input={...input};original=structuredClone(original);scope={...scope};previous=structuredClone(previous);
 const validTime=(v:number)=>Number.isSafeInteger(v)&&v>=0&&v<=253402300799999;
 if(previous&&(!/^[0-9a-f]{32}$/.test(previous.id)||previous.id===id||previous.scope.owner!==scope.owner||previous.scope.catalog!==scope.catalog||previous.scope.entity!==scope.entity||!validTime(previous.collected_ms)||previous.collected_ms>now))throw new Error('被纠错证据的范围、标识或采集时点无效。');
 if(![id,original.id,scope.owner,scope.catalog,scope.entity].every(v=>/^[0-9a-f]{32}$/.test(v))||original.scope.owner!==scope.owner||original.scope.catalog!==scope.catalog||original.scope.entity!==scope.entity)throw new Error('原报告不属于当前研究身份和证券范围。');
 if(![now,original.published_ms,original.collected_ms,input.applicableFromMs].every(validTime)||original.published_ms>original.collected_ms||original.collected_ms>now||input.applicableToMs!==null&&(!validTime(input.applicableToMs)||input.applicableToMs<input.applicableFromMs))throw new Error('来源或证据适用时点无效。');
 const read=await readEvidenceOriginal(original);
 const encoder=new TextEncoder(),decode=(bytes:Uint8Array)=>new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes);
 const digest=await crypto.subtle.digest('SHA-256',Uint8Array.from(original.document));
 const hash=Array.from(new Uint8Array(digest),b=>b.toString(16).padStart(2,'0')).join('');
 if(hash!==original.document_sha256)throw new Error('原报告正文与记录摘要不一致。');
 if(!Number.isSafeInteger(input.start)||!Number.isSafeInteger(input.end)||input.start<0||input.end<=input.start||input.end>read.text.length)throw new Error('请在原文中明确选取非空证据片段。');
 const before=read.text.slice(0,input.start),selected=read.text.slice(input.start,input.end);
 if(!selected.trim())throw new Error('选区没有文字；空页的扫描/OCR未评估。');
 if(decode(encoder.encode(before))!==before||decode(encoder.encode(selected))!==selected)throw new Error('选区切断了字符，不能生成原文字节定位。');
 function field(value:string,max:number){const v=value.trim();if(!v||v.includes('\0')||encoder.encode(v).length>max)throw new Error('标题、作者、定位说明或模型标识为空或超限。');return v;}
 if(!['public_fact','author_opinion','model_inference'].includes(input.kind))throw new Error('证据类型无效。');
 const model=input.kind==='model_inference'?{model:field(input.model,128),prompt_version:field(input.promptVersion,128)}:null;
 const document=read.reference?Array.from(encoder.encode(read.text)):[...original.document];
 const bodyHash=read.reference?Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',Uint8Array.from(document))),b=>b.toString(16).padStart(2,'0')).join(''):hash;
 const start=encoder.encode(before).length,end=encoder.encode(before+selected).length;
 const reference=read.reference?{...read.reference,positions:read.positions.filter(p=>p.byte_start<p.byte_end&&p.byte_start<end&&p.byte_end>start)}:null;
 return {kind:'evidence',fact:{id,scope:{...scope},original_report_id:original.id,source:structuredClone(original.canonical_source),title:field(input.title,512),author:field(input.author,256),published_ms:original.published_ms,collected_ms:now,applicable_from_ms:input.applicableFromMs,applicable_to_ms:input.applicableToMs,locator:{label:field(input.locatorLabel,512),byte_start:start,byte_end:end},...(reference?{archive_text_reference:reference}:{}),document,document_sha256:bodyHash,kind:input.kind,extraction:'manual',model,supersedes:previous?.id??null}};
}
