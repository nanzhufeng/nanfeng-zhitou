import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {useEffect,useState} from 'react';
import {ResearchArchiveMetadata} from './ResearchArchiveMetadata';
import type {ImageExtraction} from './researchImage';
import {cropImageRgba,isEmptyImage} from './researchImage';
import {rectifyImageRgba} from './researchImageRectification';
export function ResearchImageBody({fact,result}:{fact:Record<string,unknown>;result:ImageExtraction}){
 const [url,setUrl]=useState('');
 useEffect(()=>{const src=URL.createObjectURL(new Blob([Uint8Array.from(fact.document as number[])],{type:result.format==='png'?'image/png':'image/jpeg'}));setUrl(src);return()=>URL.revokeObjectURL(src)},[fact.document,result.format]);
 const image=result.image_ocr,bytes=new TextEncoder().encode(result.text);
 const processing=image.processing;
 const [processed,setProcessed]=useState(''),[previewError,setPreviewError]=useState('');
 useEffect(()=>{
  setProcessed('');setPreviewError('');if(!url||!processing||(!processing.crop_bounds&&!processing.rectification))return;
  let active=true;const decoded=document.createElement('img');
  decoded.onload=()=>{if(!active)return;try{
   if(decoded.naturalWidth!==image.width||decoded.naturalHeight!==image.height)throw new Error('原图解码尺寸不一致');
   const source=document.createElement('canvas');source.width=image.width;source.height=image.height;const ctx=source.getContext('2d');if(!ctx)throw new Error('图像预览不可用');ctx.drawImage(decoded,0,0);
   const rgba=ctx.getImageData(0,0,image.width,image.height).data,pixels=processing.rectification?rectifyImageRgba(rgba,image.width,image.height,processing):cropImageRgba(rgba,image.width,image.height,processing);
   const output=document.createElement('canvas');output.width=processing.processed_width;output.height=processing.processed_height;const dest=output.getContext('2d');if(!dest)throw new Error('处理图预览不可用');
   dest.putImageData(new ImageData(pixels,output.width,output.height),0,0);if(active)setProcessed(output.toDataURL('image/png'));
  }catch{if(active)setPreviewError('处理图预览失败；请保留原图核对，不据此推定文字或位置正确。')}};
  decoded.onerror=()=>{if(active)setPreviewError('原图预览解码失败；未重新运行OCR。')};decoded.src=url;
  return()=>{active=false;decoded.onload=null;decoded.onerror=null};
 },[url,image.width,image.height,processing]);
 return <section aria-label={`${result.format==='png'?'PNG':'JPEG'}归档OCR正文`}>
  <ResearchArchiveMetadata rows={[['原件校验值（SHA-256）',String(fact.document_sha256)],['识别引擎','Windows 本地文字识别'],['实际语言',image.language],['提取版本',result.parser_version],['识别正文校验值（SHA-256）',result.text_sha256]]}/>
  <p>{processing?`原图 ${image.width} × ${image.height}${processing.rectification?` → 本人透视 ${processing.rectification.width} × ${processing.rectification.height}`:processing.crop_bounds?` → 裁切 [${processing.crop_bounds.join(', ')}]`:''} → 顺时针${processing.rotation_quarters*90}° → ${processing.scale_divisor===2?'最近邻缩小一半':'保持尺寸'}${processing.rectification?` → ${{original:'原色',grayscale:'灰度',binary128:'固定128阈值二值化'}[processing.rectification.enhancement]}`:''} → 识别图 ${processing.processed_width} × ${processing.processed_height}。原图词框由处理框按实际比例向外取整，再逆旋转${processing.rectification?'、经整数透视映射四角向外取整':processing.crop_bounds?'并加裁切偏移':''}得到。`:image.orientation?'方向尚未选择，没有用于归档的识别图或正文。':`原图与识别图同为 ${image.width} × ${image.height}，无旋转或缩放。`}坐标以左上为原点，框为 [左, 上, 右, 下) 像素边界；置信度未知。历史识别快照已核完整性，不重跑当前引擎；本人核对不证明识别完整或资料真实。</p>
  {isEmptyImage(result)&&<p role="status">本地OCR引擎已完成，未识别到文字。正文、UTF-8跨度和OCR词框均为空；不表示原件没有内容。完整原图仍保留，可在归档成交表声明缺失字段并另存本人区域、值及理由。</p>}
  {image.orientation&&<section aria-label="冻结四方向试读"><p>{image.orientation.recommended_rotation===null?'方向未决：平局或可读字符不足，未推荐方向。':`启发式推荐顺时针${image.orientation.recommended_rotation*90}°；仍待本人选择与核对。`}本人选择：{image.orientation.selected_rotation===null?'尚未选择':`${image.orientation.selected_rotation*90}°`}。可读字符只计ASCII字母数字及常用汉字，领先至少12字且至少为次高的两倍；没有准确率或置信度。</p>{image.orientation.trials.map(t=><details key={t.rotation_quarters}><WorkspaceDisclosureSummary>顺时针{t.rotation_quarters*90}° · {t.outcome==='text'?'有可定位文字':t.outcome==='empty'?'引擎完成零字':'文字角度不适合'} · 可读字符{t.readable_characters} · 实际角度{t.angle_millidegrees===null?'未知':`${t.angle_millidegrees/1000}°`}</WorkspaceDisclosureSummary><pre>{t.text||'未提取文字'}</pre></details>)}</section>}
  {url&&<div style={{position:'relative',maxWidth:'100%',width:image.width}}><img alt="已归档研究原图，请对照识别正文" src={url} style={{display:'block',width:'100%',height:'auto'}}/><svg aria-label="原图OCR词框" viewBox={`0 0 ${image.width} ${image.height}`} style={{position:'absolute',inset:0,width:'100%',height:'100%',pointerEvents:'none'}}>{image.words.map((word,i)=><rect key={i} x={word.bounds[0]} y={word.bounds[1]} width={word.bounds[2]-word.bounds[0]} height={word.bounds[3]-word.bounds[1]} fill="none" stroke="#e66b24" strokeWidth="1" vectorEffect="non-scaling-stroke"><title>OCR行{word.line} · {word.text} · 原图 [{word.bounds.join(', ')}]</title></rect>)}</svg></div>}
  {(processing?.crop_bounds||processing?.rectification)&&<>{processing.rectification?<p>本人透视四角：{processing.rectification.corners.map(p=>`[${p.join(', ')}]`).join(' → ')}；原件仍完整保留。</p>:<p>本人裁切范围 [{processing.crop_bounds!.join(', ')}]；范围外内容仍保存在原件内，不在本候选正文中。</p>}{processed&&<div style={{position:'relative',maxWidth:'100%',width:processing.processed_width}}><img alt={processing.rectification?'冻结透视和增强选项的OCR处理图，请对照原图':'冻结裁切选项的OCR处理图，请对照原图'} src={processed} style={{display:'block',width:'100%',imageRendering:'pixelated'}}/><svg aria-label={processing.rectification?'透视处理OCR词框':'裁切处理OCR词框'} viewBox={`0 0 ${processing.processed_width} ${processing.processed_height}`} style={{position:'absolute',inset:0,width:'100%',height:'100%',pointerEvents:'none'}}>{processing.processed_bounds.map((b,i)=><rect key={i} x={b[0]} y={b[1]} width={b[2]-b[0]} height={b[3]-b[1]} fill="none" stroke="#e66b24" strokeWidth="1" vectorEffect="non-scaling-stroke"><title>{image.words[i].text} · 处理 [{b.join(', ')}]</title></rect>)}</svg></div>}{previewError&&<p role="alert">{previewError}</p>}</>}
  {result.paragraphs.map(p=><div key={p.number}><p>OCR行 {p.number} · UTF-8字节 [{p.byte_start}, {p.byte_end})</p><pre>{new TextDecoder().decode(bytes.slice(p.byte_start,p.byte_end))}</pre><p>{image.words.map((word,i)=>word.line===p.number&&<span key={i}>{word.text} · 原图 [{word.bounds.join(', ')}]{processing&&` · 处理 [${processing.processed_bounds[i].join(', ')}]`}； </span>)}</p></div>)}
 </section>;
}
