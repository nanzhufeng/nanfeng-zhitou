type SurfaceBridge={setColor:(color:string)=>void};
declare global{interface Window{NanfengSystemSurface?:SurfaceBridge}}

/** Match native inset pixels to the rendered page; never move content/insets. */
export function startSystemSurfaceSync(){
 const bridge=window.NanfengSystemSurface;if(!bridge)return()=>{};
 let frame=0,last='';
 const update=()=>{
  frame=0;const layers:number[][]=[];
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
 const observer=new MutationObserver(schedule);observer.observe(document.documentElement,{subtree:true,childList:true,attributes:true,attributeFilter:['class','style','hidden','data-page','open']});
 window.addEventListener('resize',schedule);window.addEventListener('focus',schedule);document.addEventListener('visibilitychange',schedule);schedule();
 return()=>{observer.disconnect();cancelAnimationFrame(frame);window.removeEventListener('resize',schedule);window.removeEventListener('focus',schedule);document.removeEventListener('visibilitychange',schedule)};
}
