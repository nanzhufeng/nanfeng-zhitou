import {useLayoutEffect,useMemo,useRef,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import {accountShareCard,hasShareContent,shareViewLabel,shareViews,type ShareView} from './accountShareCards';
import {drawAccountShare,shareCanvasSize} from './accountShareCanvas';
import type {ShareAnalysis} from './accountAnalysisShare';
import './account-share.css';

type Props={
  value:ShareAnalysis;
  masked:boolean;
  fund:boolean;
  method:string;
  benchmark?:string;
  initialView:ShareView;
  text:()=>string;
  onBack:()=>void;
};

function sharePng(url:string,name:string) {
  if(isTauri()&&/Android/i.test(navigator.userAgent)){
    return invoke('share_account_analysis_image',{png:url.slice('data:image/png;base64,'.length)});
  }
  if(typeof navigator.canShare==='function'&&typeof navigator.share==='function'){
    const bytes=Uint8Array.from(atob(url.slice('data:image/png;base64,'.length)),c=>c.charCodeAt(0));
    const file=new File([bytes],name,{type:'image/png'});
    if(navigator.canShare({files:[file]}))return navigator.share({files:[file]});
  }
  const link=document.createElement('a');
  link.href=url;
  link.download=name;
  link.click();
  return Promise.resolve();
}

export function AccountShareScreen({value,masked,fund,method,benchmark,initialView,text,onBack}:Props) {
  const [view,setView]=useState(initialView);
  const [currency,setCurrency]=useState<string>();
  const [textMode,setTextMode]=useState(false);
  const [busy,setBusy]=useState(false);
  const [message,setMessage]=useState('');
  const [drawn,setDrawn]=useState(false);
  const canvas=useRef<HTMLCanvasElement>(null);
  const tabs=useRef<HTMLElement>(null);
  const gesture=useRef<{x:number;y:number}|null>(null);
  const timestamp=useRef(new Date());
  const card=useMemo(()=>accountShareCard(value,view,{masked,fund,method,benchmark,currency}),[value,view,masked,fund,method,benchmark,currency]);
  const active=shareViews.indexOf(view);

  useMobileBack(textMode,()=>{setTextMode(false);setMessage('');},51);
  useLayoutEffect(()=>{
    const node=canvas.current;
    setDrawn(!!node&&drawAccountShare(node,card,timestamp.current,node.closest('[data-up]')?.getAttribute('data-up')==='green'));
  },[card,textMode]);
  useLayoutEffect(()=>{
    const nav=tabs.current;
    const tab=nav?.querySelector<HTMLElement>('[aria-pressed=true]');
    if(nav&&tab)nav.scrollLeft+=tab.getBoundingClientRect().left-nav.getBoundingClientRect().left-(nav.clientWidth-tab.offsetWidth)/2;
  },[view,textMode]);

  function choose(next:ShareView) {
    setView(next);
    setMessage('');
  }
  async function share() {
    if(!canvas.current||!drawn||!hasShareContent(card)||busy)return;
    setBusy(true);
    setMessage('');
    try{
      const png=canvas.current.toDataURL('image/png');
      if(!png.startsWith('data:image/png;base64,'))throw Error();
      await sharePng(png,'南枫智投-'+shareViewLabel(view,fund)+'-'+timestamp.current.toISOString().slice(0,10)+'.png');
    }catch(error){
      if(!(error instanceof DOMException&&error.name==='AbortError'))setMessage('图片分享未完成，请重试。');
    }finally{
      setBusy(false);
    }
  }
  async function copyText() {
    try{await navigator.clipboard.writeText(text());setMessage('已复制文字摘要。');}
    catch{setMessage('可选中摘要后手动复制。');}
  }
  const back=()=>{if(textMode){setTextMode(false);setMessage('');}else onBack()};
  return <div className="nf-share-screen" aria-label="分享内容">
    <WorkspaceSectionHeading title={textMode?'文字摘要':'分享'} onBack={back} backLabel={textMode?'返回图片预览':'关闭分享内容'}
      actions={!textMode&&<button type="button" className="nf-share-text-button" aria-label="查看文字摘要" onClick={()=>{setTextMode(true);setMessage('')}}><WorkspaceIcon name="file"/></button>}/>
    {textMode?<div className="nf-share-text">
      <textarea aria-label="账户分析分享文本" readOnly value={text()}/>
      <button type="button" className="nf-share-primary" onClick={()=>void copyText()}>复制文字摘要</button>
    </div>:<>
      <nav className="nf-share-tabs" aria-label="分享图片类型" ref={tabs}>
        {shareViews.map(item=><button key={item} type="button" aria-pressed={view===item} onClick={()=>choose(item)}>{shareViewLabel(item,fund)}</button>)}
      </nav>
      <div className="nf-share-preview">
        {card.currencies.length>1&&<label className="nf-share-currency">排行币种<select aria-label="排行币种" value={card.unit} onChange={event=>setCurrency(event.target.value)}>{card.currencies.map(code=><option key={code}>{code}</option>)}</select></label>}
        <canvas ref={canvas} role="img" aria-label={card.masked?card.title+'，金额已隐藏':[card.title,card.period,card.metric,card.unit].filter(Boolean).join('，')}
          width={shareCanvasSize.width*shareCanvasSize.scale} height={shareCanvasSize.height*shareCanvasSize.scale}
          onPointerDown={event=>{if(event.isPrimary)gesture.current={x:event.clientX,y:event.clientY}}}
          onPointerUp={event=>{
            const start=gesture.current;
            gesture.current=null;
            if(!start)return;
            const dx=event.clientX-start.x;
            if(Math.abs(dx)<42||Math.abs(event.clientY-start.y)>Math.abs(dx)*.6)return;
            const next=shareViews[active+(dx<0?1:-1)];
            if(next)choose(next);
          }}
          onPointerCancel={()=>{gesture.current=null}}>{card.title}</canvas>
      </div>
      <div className="nf-share-bottom">
        <div className="nf-share-progress" aria-hidden="true">{shareViews.map((item,i)=><i key={item} data-active={i===active}/>)}</div>
        <button type="button" className="nf-share-primary" onClick={()=>void share()} disabled={!hasShareContent(card)||!drawn||busy}>{busy?'正在生成…':'分享图片'}</button>
        {card.masked&&<p>请返回显示金额后分享图片。</p>}
      </div>
    </>}
    {message&&<p className="nf-share-message" role="status">{message}</p>}
  </div>;
}
