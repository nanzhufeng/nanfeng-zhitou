import {useEffect,useRef,type RefObject} from 'react';
import type {CurrencyReport} from './CurrencySummaryPanel';

// Reading location only. Frozen source identity stays independent of query clocks.
export function useAssetReadingAnchor(content:RefObject<HTMLElement|null>,owner:string|undefined,section:string,period:string,current?:CurrencyReport|null){
 const interaction=useRef({view:'',touched:false});
 const scope=current?JSON.stringify({currency:current.query.currency,policy:current.query.valuation_policy??null,fund:current.query.fund_scope??null,offset:current.query.market_offset,marketAge:current.query.market_max_age,fxAge:current.query.fx_max_age,accounts:current.rows.map(r=>[r.account,r.currency]).sort((a,b)=>a[0].localeCompare(b[0]))}):null;
 useEffect(()=>{
  const node=content.current,scroller=node?.closest<HTMLElement>('.asset-visual-page');
  if(!node||!scroller)return;
  const browser=node.ownerDocument.defaultView as (Window & typeof globalThis)|null;if(!browser)return;
  const view=JSON.stringify([owner??null,section,period]);
  if(interaction.current.view!==view)interaction.current={view,touched:false};
  let active=true,applied=false,restoring=false,frame=0,scopeFingerprint:string|null=null;
  const key=owner?`nanfeng.asset-analysis-reading.v1:${owner}`:null;
  type Anchor={version:1;page:'asset-analysis';section:string;period:string;scope_fingerprint:string;kind:string;source_id:string;source_fingerprint:string};
  let saved:Anchor|null=null;
  const fields='kind,page,period,scope_fingerprint,section,source_fingerprint,source_id,version';
  const validSource=(id:string|undefined,fingerprint:string|undefined)=>Boolean(id&&/^[a-zA-Z0-9_-]{1,96}$/.test(id)&&fingerprint&&/^[0-9a-f]{64}$/.test(fingerprint));
  const anchors=()=>Array.from(node.querySelectorAll<HTMLElement>('[data-reading-source]'));
  function restore(){
   if(!active||!saved||applied||interaction.current.touched||!scopeFingerprint)return;
   const target=anchors().find(e=>e.dataset.readingSource===saved!.source_id&&e.dataset.readingFingerprint===saved!.source_fingerprint&&e.dataset.readingKind===saved!.kind);
   if(!target)return; // Missing, filtered or not-yet-read history never triggers pagination.
   applied=true;restoring=true;
   const clip=scroller!.getBoundingClientRect(),toolbar=scroller!.querySelector<HTMLElement>('.asset-analysis-toolbar')?.getBoundingClientRect();
   scroller!.scrollTop+=target.getBoundingClientRect().top-Math.max(clip.top+48,toolbar?.bottom??clip.top)-12;
   frame=browser!.requestAnimationFrame(()=>{frame=browser!.requestAnimationFrame(()=>{restoring=false;});});
  }
  function markUser(){interaction.current.touched=true;}
  function keyUser(event:KeyboardEvent){if(['ArrowDown','ArrowUp','PageDown','PageUp','Home','End',' '].includes(event.key))markUser();}
  function save(){
   if(!active||!key||!scopeFingerprint||restoring||!interaction.current.touched)return;
   const clip=scroller!.getBoundingClientRect();
   // Use the content reading line, not a one-pixel tail from the previous record.
   const toolbar=scroller!.querySelector<HTMLElement>('.asset-analysis-toolbar')?.getBoundingClientRect();
   const readingTop=Math.max(clip.top+48,toolbar?.bottom??clip.top)+12;
   const target=anchors().find(e=>{const r=e.getBoundingClientRect();return r.bottom>readingTop+1&&r.top<clip.bottom;});
   if(!target||!validSource(target.dataset.readingSource,target.dataset.readingFingerprint))return;
   const value:Anchor={version:1,page:'asset-analysis',section,period,scope_fingerprint:scopeFingerprint,kind:target.dataset.readingKind!,source_id:target.dataset.readingSource!,source_fingerprint:target.dataset.readingFingerprint!};
   try{window.localStorage.setItem(key,JSON.stringify(value));}catch{/* A location failure cannot block reading or authorize finance. */}
  }
  function scroll(){if(restoring||!interaction.current.touched)return;if(frame)browser!.cancelAnimationFrame(frame);frame=browser!.requestAnimationFrame(save);}
  scroller.addEventListener('wheel',markUser,{passive:true});scroller.addEventListener('touchstart',markUser,{passive:true});scroller.addEventListener('pointerdown',markUser,{passive:true});scroller.addEventListener('keydown',keyUser);scroller.addEventListener('scroll',scroll,{passive:true});
  const observer=new browser.MutationObserver(restore);observer.observe(node,{childList:true,subtree:true});
  if(key&&scope&&scope.length<=65536){
   void Promise.resolve().then(()=>browser.crypto?.subtle?.digest('SHA-256',new TextEncoder().encode(scope))).then(hash=>{
    if(!active||!hash)return;scopeFingerprint=Array.from(new Uint8Array(hash),b=>b.toString(16).padStart(2,'0')).join('');
    try{
     const raw=window.localStorage.getItem(key);if(raw&&raw.length<=768){const value=JSON.parse(raw);
      if(value&&typeof value==='object'&&!Array.isArray(value)&&Object.keys(value).sort().join(',')===fields&&value.version===1&&value.page==='asset-analysis'&&value.section===section&&value.period===period&&value.scope_fingerprint===scopeFingerprint&&['asset','return'].includes(value.kind)&&validSource(value.source_id,value.source_fingerprint))saved=value;
     }
    }catch{/* Invalid or unavailable location data keeps the current reading edge. */}
    if(!interaction.current.touched)restore();
   }).catch(()=>{/* Unavailable hashing disables location persistence, not reading. */});
  }
  return()=>{active=false;observer.disconnect();if(frame)browser.cancelAnimationFrame(frame);scroller.removeEventListener('wheel',markUser);scroller.removeEventListener('touchstart',markUser);scroller.removeEventListener('pointerdown',markUser);scroller.removeEventListener('keydown',keyUser);scroller.removeEventListener('scroll',scroll);};
 },[content,owner,section,period,scope]);
}
