import {shareMoney,sharePercent,type ShareCard} from './accountShareCards';

export const shareCanvasSize={width:480,height:556,scale:2};
const ink='#192627',muted='#586867',edge='#e6edeb',paper='#fff';
const account='#a64b00',index='#215fb3';
const fonts='"PingFang SC","Microsoft YaHei","Noto Sans CJK SC",system-ui,sans-serif';
const stamp=new Intl.DateTimeFormat('sv-SE',{dateStyle:'short',timeStyle:'short'});
const iso=(at:number)=>new Date(at).toISOString().slice(0,10);

function box(ctx:CanvasRenderingContext2D,x:number,y:number,w:number,h:number,r:number,fill:string,stroke?:string) {
  ctx.beginPath();
  ctx.roundRect(x,y,w,h,r);
  ctx.fillStyle=fill;
  ctx.fill();
  if(stroke){ctx.strokeStyle=stroke;ctx.lineWidth=1;ctx.stroke();}
}
function write(ctx:CanvasRenderingContext2D,value:string,x:number,y:number,
  {size=14,weight=500,align='left',color=ink,max}:{size?:number;weight?:number;align?:CanvasTextAlign;color?:string;max?:number}={}) {
  ctx.font=weight+' '+size+'px '+fonts;
  ctx.textAlign=align;
  ctx.textBaseline='middle';
  ctx.fillStyle=color;
  if(max!==undefined&&ctx.measureText(value).width>max){
    const chars=Array.from(value);
    while(chars.length&&ctx.measureText(chars.join('')+'…').width>max)chars.pop();
    value=chars.join('')+'…';
  }
  ctx.fillText(value,x,y);
}

type Tone=(sign?:number)=>string;

function drawRanking(ctx:CanvasRenderingContext2D,card:ShareCard,tone:Tone) {
  if(card.unit)write(ctx,'币种 '+card.unit,428,119,{size:13,align:'right',color:muted});
  box(ctx,30,144,420,340,17,'#f8faf9',edge);
  const max=Math.max(0,...card.ranks.map(r=>Math.abs(Number(r.amount))));
  card.ranks.forEach((row,i)=>{
    const y=172+i*62,color=tone(Math.sign(Number(row.amount)));
    write(ctx,row.name,52,y,{size:15,weight:650,max:220});
    if(row.symbol&&row.symbol!==row.name)write(ctx,row.symbol,52,y+18,{size:11,color:muted,max:220});
    write(ctx,shareMoney(row.amount,true),428,y,{size:16,weight:750,color,align:'right',max:130});
    box(ctx,52,y+31,376,6,3,'#e8eeec');
    box(ctx,52,y+31,376*Math.abs(Number(row.amount))/max,6,3,color);
  });
  if(!card.ranks.length)write(ctx,card.view==='winners'?'暂无可核对的盈利记录':'暂无可核对的亏损记录',240,310,{align:'center',color:muted});
  if(card.note)write(ctx,card.note,240,502,{size:13,align:'center',color:muted});
}
function drawTrend(ctx:CanvasRenderingContext2D,card:ShareCard) {
  const left=110,right=429,top=270,bottom=452;
  box(ctx,30,236,420,254,17,'#fcfdfd',edge);
  const all=card.series.flatMap(s=>s.points.filter(p=>p.value!=null));
  if(!all.length){
    write(ctx,'当前来源没有可绘制的历史序列',240,349,{align:'center',color:muted});
    return;
  }
  const epochs=all.map(p=>p.at),values=all.map(p=>Number(p.value));
  const start=Math.min(...epochs),end=Math.max(...epochs);
  const floor=Math.min(...values,card.view==='assets'?Infinity:0);
  const ceiling=Math.max(...values,card.view==='assets'?-Infinity:0);
  const pad=(ceiling-floor||Math.max(Math.abs(ceiling)*.1,card.view==='rate'?.01:1))*.08;
  const low=floor-pad,high=ceiling+pad;
  const x=(at:number)=>start===end?(left+right)/2:left+(at-start)/(end-start)*(right-left);
  const y=(value:number)=>bottom-(value-low)/(high-low)*(bottom-top);
  const valueLabel=(value:number)=>card.view==='rate'?sharePercent(value):new Intl.NumberFormat('zh-CN',{notation:Math.abs(value)>=1000000?'compact':'standard',maximumFractionDigits:Math.abs(value)<1?2:0}).format(value);
  if(card.series.length>1)card.series.forEach((line,i)=>{
    const x=52+i*172;
    box(ctx,x,248,8,8,4,i?index:account);
    write(ctx,line.name,x+16,252,{size:12,weight:650,color:muted,max:155});
  });
  for(let tick=0;tick<4;tick++){
    const value=high-(high-low)*tick/3;
    const height=y(value);
    ctx.beginPath();ctx.moveTo(left,height);ctx.lineTo(right,height);
    ctx.lineWidth=1;ctx.strokeStyle=edge;ctx.stroke();
    write(ctx,valueLabel(value),96,height,{size:11,align:'right',color:muted,max:60});
  }
  if(low<0&&high>0){
    ctx.beginPath();ctx.moveTo(left,y(0));ctx.lineTo(right,y(0));ctx.strokeStyle='#b8c7c3';ctx.stroke();
  }
  card.series.forEach(({points},i)=>{
    const color=i?index:account;
    ctx.strokeStyle=color;ctx.lineWidth=i?2:2.5;ctx.lineJoin='round';ctx.lineCap='round';
    let segment:{x:number;y:number}[]=[];
    const draw=()=>{
      if(!segment.length)return;
      ctx.beginPath();
      if(segment.length===1){
        ctx.arc(segment[0].x,segment[0].y,3.1,0,2*Math.PI);
        ctx.fillStyle=color;ctx.fill();
      }else{
        segment.forEach((p,i)=>i?ctx.lineTo(p.x,p.y):ctx.moveTo(p.x,p.y));
        ctx.stroke();
      }
      segment=[];
    };
    points.forEach(p=>{
      if(p.value==null)draw();
      else segment.push({x:x(p.at),y:y(Number(p.value))});
    });
    draw();
  });
  const own=card.series[0]?.points.filter(p=>p.value!=null)??[];
  if(own.length>1&&(card.view==='profit'||card.view==='assets')){
    const last=own.at(-1)!;
    const first=card.view==='assets'?own[0]:own.reduce((best,p)=>Number(p.value)>Number(best.value)?p:best);
    const markers=first!==last&&Math.hypot(x(first.at)-x(last.at),y(Number(first.value))-y(Number(last.value)))>52?[first,last]:[last];
    for(const point of markers){
      const px=x(point.at),py=y(Number(point.value));
      const onRight=px>335;
      ctx.beginPath();ctx.arc(px,py,3.1,0,2*Math.PI);ctx.fillStyle=account;ctx.fill();
      write(ctx,shareMoney(point.value!,card.view==='profit'),px+(onRight?-9:9),py+(py<top+17?12:-11),
        {size:11,weight:650,color:ink,align:onRight?'right':'left',max:92});
    }
  }
  if(start===end)write(ctx,iso(start),(left+right)/2,473,{size:11,align:'center',color:muted});
  else {
    write(ctx,iso(start),left,473,{size:11,color:muted});
    write(ctx,iso(end),right,473,{size:11,align:'right',color:muted});
    if(end-start>=86400000*7)write(ctx,iso((start+end)/2),(left+right)/2,473,{size:11,align:'center',color:muted});
  }
}

export function drawAccountShare(canvas:HTMLCanvasElement,card:ShareCard,now:Date,greenUp:boolean) {
  const ctx=canvas.getContext('2d');
  if(!ctx)return false;
  const {width,height,scale}=shareCanvasSize;
  ctx.setTransform(scale,0,0,scale,0,0);
  ctx.clearRect(0,0,width,height);
  ctx.fillStyle=paper;ctx.fillRect(0,0,width,height);
  ctx.fillStyle='#fbf6ee';ctx.fillRect(0,0,width,6);
  const tone:Tone=sign=>!sign?ink:(sign>0)!==greenUp?'#b03e49':'#097662';
  write(ctx,card.title,240,47,{size:24,weight:750,align:'center'});
  if(card.period)write(ctx,card.period,240,84,{size:13,align:'center',color:muted});
  if(card.masked)write(ctx,'金额已隐藏',240,281,{size:20,weight:650,align:'center',color:muted});
  else if(card.view==='winners'||card.view==='losers')drawRanking(ctx,card,tone);
  else {
    if(card.metricLabel)write(ctx,card.metricLabel,240,114,{size:13,align:'center',color:muted});
    const headline=card.metric??'暂无可核对读数';
    const heroSize=card.metric==null?23:41;
    ctx.font='750 '+heroSize+'px '+fonts;
    const amountWidth=Math.min(310,ctx.measureText(headline).width);
    const unit=card.metric!=null?card.unit:null;
    ctx.font='650 16px '+fonts;
    const total=amountWidth+(unit?ctx.measureText(unit).width+12:0);
    write(ctx,headline,240-total/2,151,{size:heroSize,weight:750,color:tone(card.tone),max:310});
    if(unit)write(ctx,unit,240-total/2+amountWidth+12,157,{size:16,weight:650});
    if(card.note)write(ctx,card.note,240,card.comparison?184:195,{size:13,color:muted,align:'center',max:390});
    if(card.comparison){
      const comparison=card.comparison;
      write(ctx,comparison.label+' '+comparison.value,240,209,{size:15,weight:750,color:tone(comparison.tone),align:'center'});
      if(comparison.dates)write(ctx,comparison.dates,240,506,{size:12,color:muted,align:'center'});
    }
    drawTrend(ctx,card);
  }
  ctx.beginPath();ctx.moveTo(30,522);ctx.lineTo(450,522);ctx.strokeStyle=edge;ctx.lineWidth=1;ctx.stroke();
  box(ctx,30,530,20,20,6,'#faecda');
  write(ctx,'枫',40,541,{size:11,weight:800,color:account,align:'center'});
  write(ctx,'南枫智投',61,541,{size:12,weight:650});
  write(ctx,stamp.format(now),450,541,{size:12,color:muted,align:'right'});
  return true;
}
