import {useEffect,useState} from 'react';
import type {PdfScanExtraction,PdfPageCrop} from './researchPdfScan';
export function ResearchPdfCropEditor({preview,crops,onChange}:{preview:PdfScanExtraction;crops:PdfPageCrop[];onChange:(crops:PdfPageCrop[])=>void}){
 const [selected,setSelected]=useState(crops[0]?.number??0),[url,setUrl]=useState('');
 const page=preview.pdf_scan.pages.find(p=>p.number===selected),crop=crops.find(c=>c.number===selected);
 useEffect(()=>{if(!page?.render_png.length){setUrl('');return}const next=URL.createObjectURL(new Blob([Uint8Array.from(page.render_png)],{type:'image/png'}));setUrl(next);return()=>URL.revokeObjectURL(next)},[page]);
 function update(value:PdfPageCrop){onChange(crops.map(c=>c.number===value.number?value:c))}
 return <section aria-label="扫描PDF逐页裁切编辑">
  <p>仅渲染预览，尚未识别或生成可保存报告。矩形使用完整渲染图的像素坐标 [左,上,右,下)，右和下不包含；默认全图。每页独立选择裁切、方向和缩小，原PDF保持。</p>
  <label>选择实际扫描页<select aria-label="裁切预览页" value={selected} onChange={e=>setSelected(Number(e.target.value))}>{crops.map(c=><option key={c.number} value={c.number}>PDF页 {c.number}</option>)}</select></label>
  {page&&crop&&<><p>PDF页 {page.number} · 完整渲染图 {page.render_width}×{page.render_height} 像素 · 原PDF CropBox [{page.crop_box_millipoints.join(', ')}] 毫点 · PDF Rotate {page.rotation_quarters*90}°</p>
   {url&&<div style={{position:'relative',width:page.render_width,maxWidth:'100%'}}><img alt={`PDF页 ${page.number} 裁切前完整渲染图`} src={url} style={{display:'block',width:'100%'}}/><svg aria-label={`PDF页 ${page.number} 本人裁切框`} viewBox={`0 0 ${page.render_width} ${page.render_height}`} style={{position:'absolute',inset:0,width:'100%',height:'100%'}}>{crop.crop_bounds.every(Number.isFinite)&&<rect x={crop.crop_bounds[0]} y={crop.crop_bounds[1]} width={Math.max(0,crop.crop_bounds[2]-crop.crop_bounds[0])} height={Math.max(0,crop.crop_bounds[3]-crop.crop_bounds[1])} fill="none" stroke="var(--nf-accent)" strokeWidth="2"/>}</svg></div>}
   {['左','上','右','下'].map((label,i)=><label key={label}>PDF页 {page.number} 裁切{label}<input aria-label={`PDF页 ${page.number} 裁切${label}`} type="number" min="0" max={i%2?page.render_height:page.render_width} step="1" value={Number.isFinite(crop.crop_bounds[i])?crop.crop_bounds[i]:''} onChange={e=>update({...crop,crop_bounds:crop.crop_bounds.map((n,j)=>i===j?(e.target.value===''?NaN:Number(e.target.value)):n) as PdfPageCrop['crop_bounds']})}/></label>)}
   <label>PDF页 {page.number} 本人方向<select aria-label={`PDF页 ${page.number} 裁切方向`} value={crop.rotation_quarters} onChange={e=>update({...crop,rotation_quarters:Number(e.target.value)})}>{[0,1,2,3].map(q=><option key={q} value={q}>顺时针{q*90}°</option>)}</select></label>
   <label>PDF页 {page.number} 缩小<select aria-label={`PDF页 ${page.number} 裁切缩小`} value={crop.scale_divisor} onChange={e=>update({...crop,scale_divisor:Number(e.target.value)})}><option value={1}>原尺寸</option><option value={2}>旋转后缩小一半</option></select></label>
  </>}
  <p>{preview.pdf_scan.pages.filter(p=>p.kind!=='scan_preview').map(p=>`PDF页 ${p.number}：${p.kind==='text_layer'?'保留文字层':'真正空页，不补字'}`).join('；')}</p>
  <p>预览与识别是分次操作，各自受限；整批扫描页识别仍共用一次15秒、CPU5秒、256MiB Job。修改参数会清除候选及保存授权。所有页识别完成后仍须本人核对全文和三套坐标。</p>
 </section>;
}
