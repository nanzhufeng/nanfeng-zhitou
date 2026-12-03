type SurfaceBridge={setColor:(color:string)=>void;topInsetCss?:()=>number};
declare global{interface Window{NanfengSystemSurface?:SurfaceBridge}}

/** One native inset source; artwork pages draw through the status bar while controls stay safe. */
export function startSystemSurfaceSync(){
 const bridge=window.NanfengSystemSurface;if(!bridge)return()=>{};
 let frame=0,last='';
 const syncInsets=()=>{
  const top=bridge.topInsetCss?.()??0;
  const ready=Number.isFinite(top)&&top>=0;
  document.documentElement.dataset.nativeInsetsReady=ready?'true':'false';
  if(ready){const topValue=`${top}px`;if(document.documentElement.style.getPropertyValue('--native-header-top')!==topValue)document.documentElement.style.setProperty('--native-header-top',topValue);}
 };
 const update=()=>{
  frame=0;
  const layers:number[][]=[];
  const x=Math.min(innerWidth-1,12),y=1;
  let hit=document.elementFromPoint(x,y);
  const modal=[...document.querySelectorAll<HTMLDialogElement>('dialog[open]')].at(-1);
  if(modal){
   const r=modal.getBoundingClientRect();
   if(x<r.left||x>r.right||y<r.top||y>r.bottom){
    // Outside a modal, hit testing returns the dialog itself. Sample the
    // actual header plus its neutral scrim, not the white modal surface.
    const header=[...document.querySelectorAll<HTMLElement>('.investment-topbar')].find(el=>el.getClientRects().length>0);
    if(header){
     hit=header;const match=getComputedStyle(modal,'::backdrop').backgroundColor.match(/^rgba?\(([^)]+)\)$/);
     if(match){const c=match[1].split(',').map(Number);if(c.length===3)c.push(1);if(c.length===4&&c.every(Number.isFinite))layers.push(c);}
    }
   }
  }
  for(let node=hit;node;node=node.parentElement){
   const match=getComputedStyle(node).backgroundColor.match(/^rgba?\(([^)]+)\)$/);
   if(match){const c=match[1].split(',').map(Number);if(c.length===3)c.push(1);if(c.length===4&&c.every(Number.isFinite)){layers.push(c);if(c[3]>=1)break;}}
  }
  let rgb=[255,255,255];for(const c of layers.reverse())rgb=rgb.map((v,i)=>Math.round(c[i]*c[3]+v*(1-c[3])));
  const color='#'+rgb.map(v=>Math.max(0,Math.min(255,v)).toString(16).padStart(2,'0')).join('');
  if(color!==last){last=color;bridge.setColor(color);}
 };
 const schedule=()=>{if(!frame)frame=requestAnimationFrame(update)};
 const refresh=()=>{syncInsets();schedule();};
 const insetsChanged=()=>{syncInsets();cancelAnimationFrame(frame);frame=0;update();};
 const observer=new MutationObserver(schedule);observer.observe(document.documentElement,{subtree:true,childList:true,attributes:true,attributeFilter:['class','style','hidden','data-page','data-skin','data-layout','open']});
 window.addEventListener('nanfeng-viewport-insets',insetsChanged);window.addEventListener('resize',refresh);window.addEventListener('focus',refresh);document.addEventListener('visibilitychange',refresh);syncInsets();update();
 return()=>{observer.disconnect();cancelAnimationFrame(frame);window.removeEventListener('nanfeng-viewport-insets',insetsChanged);window.removeEventListener('resize',refresh);window.removeEventListener('focus',refresh);document.removeEventListener('visibilitychange',refresh)};
}
