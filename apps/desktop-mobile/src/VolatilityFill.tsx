import {memo,useLayoutEffect,useRef} from 'react';

const profiles={
 vix:{start:.08,end:.0075,depth:1},
 vxn:{start:.13,end:0,depth:.38},
};
type Series=keyof typeof profiles;
type FillProps={
 paths:Record<Series,string[]>;
 shown:Record<Series,boolean>;
 colors:Record<Series,string>;
 width:number;
 height:number;
};

function curveHeights(paths:string[],width:number){
 const tops=new Float32Array(width).fill(Infinity);
 for(const path of paths){
  let previous:{x:number;y:number}|undefined;
  for(const point of path.matchAll(/[ML]([\d.-]+),([\d.-]+)/g)){
   const x=Number(point[1]),y=Number(point[2]);
   if(previous&&x>previous.x){
    const start=Math.max(0,Math.ceil(previous.x-.5)),end=Math.min(width,Math.ceil(x-.5));
    const slope=(y-previous.y)/(x-previous.x);
    for(let column=start;column<end;column++)tops[column]=previous.y+slope*(column+.5-previous.x);
   }
   previous={x,y};
  }
 }
 return tops;
}

function fillAlpha(y:number,top:number,fadeHeight:number,{start,end}:typeof profiles.vix){
 if(fadeHeight<=0||y+1<=top||y+.5>top+fadeHeight)return 0;
 const depth=Math.max(0,y+.5-top)/fadeHeight;
 return (start+(end-start)*depth)*Math.min(1,y+1-top);
}

export const VolatilityFill=memo(function VolatilityFill({paths,shown,colors,width,height}:FillProps){
 const canvas=useRef<HTMLCanvasElement>(null);
 useLayoutEffect(()=>{
  const context=canvas.current?.getContext('2d');
  if(!context)return;
  const image=context.createImageData(width,height);
  const vix=curveHeights(shown.vix?paths.vix:[],width);
  const vxn=curveHeights(shown.vxn?paths.vxn:[],width);
  const rgb=(color:string)=>[1,3,5].map(index=>parseInt(color.slice(index,index+2),16));
  const red=rgb(colors.vix),blue=rgb(colors.vxn);
  for(let x=0;x<width;x++){
   const firstRow=Math.max(0,Math.floor(Math.min(vix[x],vxn[x])));
   if(firstRow>=height)continue;
   const blueDepth=(height-vxn[x])*profiles.vxn.depth;
   const lastRow=vix[x]<height?height:Math.min(height,Math.ceil(vxn[x]+blueDepth));
   for(let y=firstRow;y<lastRow;y++){
    const b=fillAlpha(y,vxn[x],blueDepth,profiles.vxn);
    // VXN is painted over VIX, with no color contribution across missing segments.
    const r=fillAlpha(y,vix[x],height-vix[x],profiles.vix)*(1-b);
    const alpha=r+b;
    if(alpha===0)continue;
    const index=(y*width+x)*4;
    image.data[index]=(red[0]*r+blue[0]*b)/alpha;
    image.data[index+1]=(red[1]*r+blue[1]*b)/alpha;
    image.data[index+2]=(red[2]*r+blue[2]*b)/alpha;
    image.data[index+3]=alpha*255;
   }
  }
  context.putImageData(image,0,0);
 },[paths,shown,colors,width,height]);
 return <foreignObject width={width} height={height} pointerEvents="none">
  <canvas ref={canvas} className="vol-area" width={width} height={height} style={{display:'block'}}/>
 </foreignObject>;
});
