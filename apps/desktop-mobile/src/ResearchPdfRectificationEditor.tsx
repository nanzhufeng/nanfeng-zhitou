import {useEffect,useMemo,useState} from 'react';
import {ResearchImageRectificationEditor,type RectificationDraft} from './ResearchImageRectificationEditor';
import type {PdfScanExtraction} from './researchPdfScan';
export type PdfRectificationDraft={number:number;rectification:RectificationDraft;rotation_quarters:number;scale_divisor:number};
/** One temporary decoder and URL at a time; abort releases the current page immediately. */
export async function decodePdfScanPreviews(preview:PdfScanExtraction,onPage:(number:number)=>void,signal:AbortSignal):Promise<void>{
 for(const page of preview.pdf_scan.pages.filter(p=>p.kind==='scan_preview')){
  if(signal.aborted)throw new Error('页图预检已取消。');
  const url=URL.createObjectURL(new Blob([Uint8Array.from(page.render_png)],{type:'image/png'})),image=document.createElement('img');
  let abort=()=>{};
  try{await new Promise<void>((resolve,reject)=>{abort=()=>reject(new Error('页图预检已取消。'));signal.addEventListener('abort',abort,{once:true});image.onload=()=>image.naturalWidth===page.render_width&&image.naturalHeight===page.render_height?resolve():reject(new Error(`PDF页 ${page.number} 解码尺寸不一致。`));image.onerror=()=>reject(new Error(`PDF页 ${page.number} 解码失败。`));image.src=url;});if(signal.aborted)throw new Error('页图预检已取消。');onPage(page.number);}
  finally{signal.removeEventListener('abort',abort);image.onload=null;image.onerror=null;image.removeAttribute('src');URL.revokeObjectURL(url);}
 }
}
export function ResearchPdfRectificationEditor({preview,drafts,onChange,onReady}:{preview:PdfScanExtraction;drafts:PdfRectificationDraft[];onChange:(drafts:PdfRectificationDraft[])=>void;onReady:(preview:PdfScanExtraction,page:number,ready:boolean,failed?:boolean)=>void}){
 const [selected,setSelected]=useState(drafts[0]?.number??0),[checked,setChecked]=useState<PdfScanExtraction|null>(null),[error,setError]=useState('');
 useEffect(()=>{const controller=new AbortController();setChecked(null);setError('');setSelected(drafts[0]?.number??0);void decodePdfScanPreviews(preview,page=>{if(!controller.signal.aborted)onReady(preview,page,true)},controller.signal).then(()=>{if(!controller.signal.aborted)setChecked(preview)},e=>{if(!controller.signal.aborted){setError(String(e));preview.pdf_scan.pages.filter(p=>p.kind==='scan_preview').forEach(p=>onReady(preview,p.number,false,true));}});return()=>controller.abort()},[preview]);
 const images=useMemo(()=>preview.pdf_scan.pages.filter(p=>p.kind==='scan_preview').map(p=>({document:p.render_png,name:`PDF页 ${p.number}`,format:'png' as const,width:p.render_width,height:p.render_height,source:`完整渲染 SHA-256 ${p.render_sha256}`})),[preview]);
 const pages=preview.pdf_scan.pages.filter(p=>p.kind==='scan_preview');
 function update(value:PdfRectificationDraft){onChange(drafts.map(d=>d.number===value.number?value:d))}
 return <section aria-label="扫描PDF逐页透视编辑"><p>选择文件只渲染实际页图。所有扫描页须成功解码且尺寸一致后，才能明确识别；每页先透视，再本人旋转、缩小与增强。原PDF和完整渲染保持。</p>
  <label>选择实际扫描页<select aria-label="透视预览页" value={selected} onChange={e=>setSelected(Number(e.target.value))}>{pages.map(p=><option key={p.number} value={p.number}>PDF页 {p.number}</option>)}</select></label>
  {checked!==preview&&!error&&<p>正在顺序解码全部实际扫描页，每页核验后释放临时图像；尚未识别。</p>}{error&&<p role="alert">{error}</p>}
  {checked===preview&&pages.map((page,i)=>{const draft=drafts.find(d=>d.number===page.number);return page.number===selected&&draft&&<section key={page.number} aria-label={`PDF页 ${page.number} 透视编辑`}>
   <p>原PDF CropBox [{page.crop_box_millipoints.join(', ')}] 毫点 · PDF Rotate {page.rotation_quarters*90}°</p>
   <ResearchImageRectificationEditor preview={images[i]} draft={draft.rectification} onChange={rectification=>update({...draft,rectification})} onReady={(_image,ready,failed)=>onReady(preview,page.number,ready,failed)}/>
   <label>本人方向<select aria-label={`PDF页 ${page.number} 透视方向`} value={draft.rotation_quarters} onChange={e=>update({...draft,rotation_quarters:Number(e.target.value)})}>{[0,1,2,3].map(q=><option key={q} value={q}>顺时针{q*90}°</option>)}</select></label>
   <label>本人缩小<select aria-label={`PDF页 ${page.number} 透视缩小`} value={draft.scale_divisor} onChange={e=>update({...draft,scale_divisor:Number(e.target.value)})}><option value={1}>原尺寸</option><option value={2}>旋转后缩小一半</option></select></label>
  </section>})}
  <p>{preview.pdf_scan.pages.filter(p=>p.kind!=='scan_preview').map(p=>`PDF页 ${p.number}：${p.kind==='text_layer'?'保留文字层':'真正空页，不补字'}`).join('；')}</p>
  <small>整份识别共用既有256MiB、CPU5秒和15秒Job，不截取前几页，不逐页续期。全部页完成后，仍须核对全文与三套坐标，再明确保存。</small>
 </section>;
}
