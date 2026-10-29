import {useEffect,useRef,useState} from 'react';
import {validateRectification,type ImageRectification} from './researchImageRectification';
export type RectificationDraft={corners:string[][];width:string;height:string;enhancement:ImageRectification['enhancement']};
export type ImagePreview={document:number[];name:string;format:'png'|'jpeg';width:number;height:number;source:string};
export function defaultRectification(w:number,h:number):RectificationDraft{return {corners:[['0','0'],[String(w),'0'],[String(w),String(h)],['0',String(h)]],width:String(w),height:String(h),enhancement:'original'};}
export function rectificationFromDraft(w:number,h:number,draft:RectificationDraft):ImageRectification{
 const values=[...draft.corners.flat(),draft.width,draft.height];if(values.some(v=>!/^\d+$/.test(v)))throw new Error('请完整填写原图四角和输出尺寸的整数像素值。');
 const s={corners:draft.corners.map(p=>p.map(Number)) as ImageRectification['corners'],width:Number(draft.width),height:Number(draft.height),enhancement:draft.enhancement};validateRectification(w,h,s);return s;
}
export function ResearchImageRectificationEditor({preview,draft,onChange,onReady}:{preview:ImagePreview;draft:RectificationDraft;onChange:(value:RectificationDraft)=>void;onReady:(preview:ImagePreview,ready:boolean,failed?:boolean)=>void}){
 const [entry,setEntry]=useState<{preview:ImagePreview;url:string}|null>(null),[decodeError,setDecodeError]=useState('');
 const active=useRef<typeof entry>(null);
 useEffect(()=>{setDecodeError('');onReady(preview,false);const src=URL.createObjectURL(new Blob([Uint8Array.from(preview.document)],{type:preview.format==='png'?'image/png':'image/jpeg'})),next={preview,url:src};active.current=next;setEntry(next);return()=>{if(active.current===next)active.current=null;URL.revokeObjectURL(src)}},[preview]);
 const url=entry?.preview===preview?entry.url:'';
 let spec:ImageRectification|undefined,error='';try{spec=rectificationFromDraft(preview.width,preview.height,draft)}catch(e){error=String(e)}
 return <section aria-label="单图透视原图预览">
  <p>实际原图尺寸：{preview.width} × {preview.height}。{preview.source}</p>
  <p>按左上、右上、右下、左下填写原图边界像素，形成严格凸四角；默认全图，不自动推断文档边界。输出尺寸由本人指定，先透视，再旋转、缩小、增强和识别。</p>
  {url&&<div style={{position:'relative',width:preview.width,maxWidth:'100%'}}><img key={url} src={url} alt="透视识别前的完整原图" style={{display:'block',width:'100%',height:'auto'}} onLoad={e=>{if(active.current!==entry)return;const valid=e.currentTarget.naturalWidth===preview.width&&e.currentTarget.naturalHeight===preview.height;setDecodeError(valid?'':'原图解码尺寸不一致，请重新选择原件。');onReady(preview,valid,!valid)}} onError={()=>{if(active.current!==entry)return;setDecodeError('原图预览解码失败，请核对原件。');onReady(preview,false,true)}}/><svg aria-label="本人透视四角轮廓" viewBox={`0 0 ${preview.width} ${preview.height}`} style={{position:'absolute',inset:0,width:'100%',height:'100%',pointerEvents:'none'}}>{spec&&<><polygon points={spec.corners.map(p=>p.join(',')).join(' ')} fill="none" stroke="#e66b24" strokeWidth="2" vectorEffect="non-scaling-stroke"/>{spec.corners.map(([x,y],i)=><circle key={i} cx={x} cy={y} r="4" fill="#e66b24"><title>{['左上','右上','右下','左下'][i]} [{x}, {y}]</title></circle>)}</>}</svg></div>}
  {['左上','右上','右下','左下'].map((label,i)=><div key={label}>{['X','Y'].map((axis,j)=><label key={axis}>{label}{axis}<input aria-label={`透视${label}${axis}`} type="number" min="0" max={j===0?preview.width:preview.height} step="1" value={draft.corners[i][j]} onChange={e=>{const value=e.target.value;onChange({...draft,corners:draft.corners.map((p,n)=>n===i?p.map((v,k)=>k===j?value:v):p)})}}/></label>)}</div>)}
  {(['width','height'] as const).map(k=><label key={k}>透视输出{k==='width'?'宽':'高'}<input aria-label={`透视输出${k==='width'?'宽':'高'}`} type="number" min="1" max="2048" step="1" value={draft[k]} onChange={e=>onChange({...draft,[k]:e.target.value})}/></label>)}
  <label>图像增强<select aria-label="透视图像增强" value={draft.enhancement} onChange={e=>onChange({...draft,enhancement:e.target.value as ImageRectification['enhancement']})}><option value="original">原色</option><option value="grayscale">灰度</option><option value="binary128">固定128阈值二值化</option></select></label>
  <small>增强不证明准确率提高；原件保留，全部处理参数和原图词框随识别候选冻结。参数改变会清除候选、核对和保存授权。</small>
  {(error||decodeError)&&<p role="alert">{decodeError||error}</p>}
 </section>;
}
