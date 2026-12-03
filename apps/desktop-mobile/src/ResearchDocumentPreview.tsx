import {ResearchAlibabaQuarter} from './ResearchAlibabaQuarter';
import {alibabaQuarterSource} from './alibabaQuarterDisclosure';
import {decodeSecArchive,secDigest} from './secAlibabaInline';
import {readSecArchivePresentation,readDecodedSecArchivePresentation,researchOriginalTitle} from './secArchivePresentation';
import {ResearchSecArchive} from './ResearchSecArchive';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {useEffect,useMemo,useState} from 'react';
import {ResearchTextBody} from './ResearchTextBody';
import {ResearchArchiveMetadata} from './ResearchArchiveMetadata';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {readResearchDocument} from './researchDocumentRead';
import {readResearchArchive,type ArchiveExtraction} from './researchArchiveRead';
import {ResearchImageBody} from './ResearchImageBody';
import {ResearchPdfScanBody} from './ResearchPdfScanBody';
import {researchSource,researchTime} from './researchPresentation';

function CompressedSecBody({fact,reading}:{fact:Record<string,unknown>;reading:boolean}){
 const [state,setState]=useState<{fact:Record<string,unknown>;text?:string;archive?:ReturnType<typeof readSecArchivePresentation>;error?:string}|null>(null);
 useEffect(()=>{let active=true;void(async()=>{const bytes=Uint8Array.from(fact.document as number[]);if(await secDigest(bytes)!==fact.document_sha256)throw Error('归档校验值不一致。');const {text}=await decodeSecArchive(bytes),archive=readDecodedSecArchivePresentation(fact,text);if(!archive)throw Error('SEC归档来源无法核对。');if(active)setState({fact,text,archive});})().catch(error=>{if(active)setState({fact,error:String(error)})});return()=>{active=false}},[fact]);
 if(state?.fact!==fact)return null;
 if(state.error)return <p role="alert">{state.error}</p>;
 return <ResearchSecArchive fact={fact} archive={state.archive!} text={state.text!} reading={reading}/>;
}

function ArchiveBody({fact}:{fact:Record<string,unknown>}){
 const [result,setResult]=useState<ArchiveExtraction|null>(null),[error,setError]=useState('');
 useEffect(()=>{let current=true;setResult(null);setError('');void readResearchArchive(fact).then(value=>{if(current)setResult(value)},reason=>{if(current)setError(String(reason))});return()=>{current=false}},[fact]);
 if(error)return <p role="status">{error}</p>;
 if(!result)return <p role="status">正在核对原件与提取正文…</p>;
 if('pdf_scan' in result)return <ResearchPdfScanBody document={fact.document as number[]} result={result}/>;
 if(result.format==='png'||result.format==='jpeg')return <ResearchImageBody fact={fact} result={result}/>;
 const bytes=new TextEncoder().encode(result.text);
 const pdf=result.format==='pdf',positions=pdf?result.pages:result.paragraphs;
 return <section aria-label={`${pdf?'PDF':'DOCX'}归档正文 ${label(fact.id)}`}><ResearchArchiveMetadata rows={[['原件校验值（SHA-256）',label(fact.document_sha256)],['提取版本',result.parser_version],['提取正文校验值（SHA-256）',result.text_sha256]]}/><p>{pdf?'已按归档原件重新提取并核对；页号来自实际PDF文档，只显示文字层，不证明图像全文、排版阅读顺序或资料真实性。扫描/OCR未评估。':'已按归档原件重新提取并核对。以下为主文档段落；不提供Word页码，页眉页脚、脚注、图片及排版不在此正文范围。'}位置为提取正文UTF-8字节，不是原件二进制偏移。</p>{positions.map(p=><div key={p.number}><p>{pdf?'PDF页':'段落'} {p.number} · 字节 [{p.byte_start}, {p.byte_end})</p>{pdf&&p.byte_start===p.byte_end?<p>本页文字层为空；扫描/OCR未评估。</p>:<pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{new TextDecoder().decode(bytes.slice(p.byte_start,p.byte_end))}</pre>}</div>)}</section>;
}

const label=(value:unknown)=>typeof value==='string'?value:'未提供';
const date=researchTime;
function source(value:unknown){if(!value||typeof value!=='object')return '未提供';const ref=value as Record<string,unknown>;return typeof ref.url==='string'?ref.url:typeof ref.archive==='string'?`本地档案：${ref.archive}`:'未提供';}
export function ResearchDocumentBody({kind,fact,reading=false,ordinal,showHeading=true,detailsAfterBody=false}:{kind:string;fact:Record<string,unknown>;reading?:boolean;ordinal?:number;showHeading?:boolean;detailsAfterBody?:boolean}){
 const Metadata=reading?'details':'div';
 const result=useMemo(()=>readResearchDocument(fact.document,kind==='evidence'?(fact.locator??null):undefined),[fact.document,kind,fact.locator]);
 const secArchive=useMemo(()=>kind==='original'?readSecArchivePresentation(fact):null,[kind,fact]);
 const classes:Record<string,string>={public_fact:'公共事实',author_opinion:'作者观点',model_inference:'模型推断'};
 const metadata:[string,string][]=[['记录号',label(fact.id)],['资料类型',kind==='original'?'原报告':classes[label(fact.kind)]??'未识别证据类型']];
 if(kind==='evidence')metadata.push(['标题',label(fact.title)],['作者',label(fact.author)],['关联原报告',label(fact.original_report_id)]);
 metadata.push(['来源',source(kind==='original'?fact.canonical_source:fact.source)],[fact.document_sha256===alibabaQuarterSource.sha256?'可用时间边界（香港次日零时）':'发布时间',date(fact.published_ms)],['采集时间',date(fact.collected_ms)]);
 if(kind==='evidence')metadata.push(['适用开始',date(fact.applicable_from_ms)],['适用结束',fact.applicable_to_ms===null?'未指定结束':date(fact.applicable_to_ms)]);
 metadata.push(['正文校验值（SHA-256）',label(fact.document_sha256)]);

 const metadataBlock=<Metadata className="research-document-metadata">{reading&&<WorkspaceDisclosureSummary>来源与原件详情</WorkspaceDisclosureSummary>}<WorkspaceRecordFields rows={metadata}/>
  {kind==='evidence'&&typeof fact.supersedes==='string'&&<p>纠错关联：{fact.supersedes}。本记录为新版本，旧证据与旧研究引用保留。</p>}
  {kind==='evidence'&&Boolean(fact.archive_text_reference)&&(()=>{const ref=fact.archive_text_reference as {original_sha256:string;parser_version:string;format:string;positions:{number:number;byte_start:number;byte_end:number}[]};const image=ref.format==='png'||ref.format==='jpeg';return <section aria-label="派生文字层来源"><WorkspaceRecordFields rows={[['原件校验值（SHA-256）',ref.original_sha256],['提取版本',ref.parser_version],['来源定位',ref.positions.map(p=>`${ref.format==='pdf'?'PDF页':image?'OCR行':'DOCX段落'} ${p.number} [${p.byte_start}, ${p.byte_end})`).join('、')]]}/><p>选区UTF-8位置属于派生正文，不是原二进制偏移；{image?'OCR为已归档本人核对快照，像素词框见原件，不证明准确性或完整性。':'扫描PDF/OCR未评估。'}</p></section>;})()}
  <p>保留归档原文，不访问外部网址；原始文件可在编辑页核对。</p>
  </Metadata>;
 return <section className={reading?'research-document-body':undefined} aria-label={`研究正文内容 ${label(fact.id)}`}>
  {reading&&showHeading&&<header className="research-document-heading"><h3>{kind==='original'?researchOriginalTitle(fact,ordinal):label(fact.title)}</h3><p>{researchSource(kind==='original'?fact.canonical_source:fact.source)} · {date(fact.published_ms)}</p></header>}
  {!detailsAfterBody&&metadataBlock}
  {kind==='original'&&fact.document_sha256===alibabaQuarterSource.sha256?<ResearchAlibabaQuarter fact={fact}/>:kind==='original'&&Array.isArray(fact.document)&&fact.document[0]===31&&fact.document[1]===139?<CompressedSecBody fact={fact} reading={reading}/>:kind==='original'&&fact.archive_extraction?<ArchiveBody fact={fact}/>:result.available?<>
   {result.selection&&<p>定位：{result.selection.label} · 字节 [{result.selection.start}, {result.selection.end})，黄色部分为原定位片段。</p>}
   {secArchive?<ResearchSecArchive fact={fact} archive={secArchive} text={result.text} reading={reading}/>:<ResearchTextBody text={result.text} selection={result.selection} reading={reading}/>}
  </>:<p role="status">{result.reason}</p>}
  {detailsAfterBody&&metadataBlock}
  {!reading&&<small>归档内容与定位供核对，原始字节见下方详情。</small>}
 </section>;
}
export function ResearchDocumentPreview({kind,fact}:{kind:string;fact:Record<string,unknown>}){
 const [open,setOpen]=useState(false);
 if(kind!=='original'&&kind!=='evidence')return null;
 return <details aria-label={`研究正文 ${label(fact.id)}`} onToggle={event=>setOpen(event.currentTarget.open)}><WorkspaceDisclosureSummary>正文与字节定位</WorkspaceDisclosureSummary>{open&&<ResearchDocumentBody kind={kind} fact={fact}/>}</details>;
}
