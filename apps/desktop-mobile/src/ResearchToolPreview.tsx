type Kind='assets'|'fundamentals'|'earnings'|'dca'|'valuation'|'holdings';
/** Decorative category illustrations: no live values, dates, weights or computed results. */
export function ResearchToolPreview({kind}:{kind:Kind}){
 const grid=<g stroke="currentColor" strokeOpacity=".13" strokeDasharray="3 5">{[22,48,74,100].map(y=><path key={y} d={`M4 ${y}H306`}/>)}</g>;
 return <span className={`research-tool-preview preview-${kind}`} aria-hidden="true">
  <svg viewBox={kind==='earnings'?'0 0 324 166':'0 0 310 112'} preserveAspectRatio="none" focusable="false">
   {kind==='assets'&&<>{grid}<path d="M5 101C30 90 33 92 50 83S81 86 98 72S133 82 148 55S180 60 197 43S238 47 258 27S289 24 305 12" stroke="#747bd0"/><path d="M5 79C25 76 35 88 57 76S90 64 107 68S140 65 160 61S185 64 207 57S237 67 253 59S285 43 305 49" stroke="#e6a53b"/><path d="M5 50C30 52 40 40 57 51S87 50 108 59S134 58 153 69S181 70 197 76S228 83 252 92S286 94 305 97" stroke="#30ada0"/></>}
   {kind==='fundamentals'&&<>{grid}<g fill="#aadfd1">{[28,36,45,53,61,70,79,86,96].map((h,i)=><rect key={i} x={12+i*33} y={105-h} width="17" height={h} rx="3"/>)}</g><path d="M13 96L46 92L79 84L112 81L145 70L178 68L211 52L244 47L277 34L304 25" stroke="#138d80"/><g fill="white" stroke="#138d80" strokeWidth="0.9"><circle cx="79" cy="84" r="3"/><circle cx="178" cy="68" r="3"/><circle cx="277" cy="34" r="3"/></g></>}
   {kind==='earnings'&&<EarningsFlow/>}
   {kind==='dca'&&<>{grid}<path d="M6 103C20 108 32 99 44 100S73 80 88 85S114 69 129 75S157 57 175 63S206 40 222 37S246 39 260 23S290 13 304 5V107H6Z" fill="#dceefb" stroke="none"/><path d="M6 103C20 108 32 99 44 100S73 80 88 85S114 69 129 75S157 57 175 63S206 40 222 37S246 39 260 23S290 13 304 5" stroke="#438fbb"/><path d="M6 102L304 48" stroke="#abc0d0" strokeDasharray="5 5"/></>}
   {kind==='valuation'&&<><g stroke="none"><rect x="5" y="35" width="300" height="31" rx="9" fill="#efc978"/><path d="M14 35H65V66H14Q5 66 5 57V44Q5 35 14 35Z" fill="#7bbf9e"/><path d="M245 35H296Q305 35 305 44V57Q305 66 296 66H245Z" fill="#eaa2a6"/></g><path d="M186 23V78" stroke="#4d6175" strokeWidth="0.9"/><path d="M180 25L186 17L192 25Z" fill="#4d6175" stroke="none"/><g stroke="#d9dde3" strokeWidth="0.45"><path d="M5 95H305"/><path d="M5 91V99M65 91V99M245 91V99M305 91V99"/></g></>}
   {kind==='holdings'&&<><g stroke="none"><rect x="4" y="4" width="116" height="104" rx="7" fill="#529f97"/><rect x="125" y="4" width="99" height="60" rx="7" fill="#5a95bb"/><rect x="229" y="4" width="77" height="60" rx="7" fill="#b58bbd"/><rect x="125" y="69" width="57" height="39" rx="6" fill="#b989b1"/><rect x="187" y="69" width="68" height="39" rx="6" fill="#dc9790"/><rect x="260" y="69" width="46" height="39" rx="6" fill="#82a4b1"/></g><g fill="white" stroke="none" textAnchor="middle" dominantBaseline="middle" fontSize="12" fontWeight="700"><text x="62" y="56" fontSize="18">NVDA</text><text x="174" y="34">MSFT</text><text x="268" y="34">AAPL</text><text x="154" y="89" fontSize="9">GOOGL</text><text x="221" y="89" fontSize="10">AMZN</text><text x="283" y="89" fontSize="9">META</text></g></>}
  </svg>
 </span>;
}

function EarningsFlow(){
 // Category artwork follows the supplied report topology. No displayed financial values.
 const u=.9,w=8;
 const nodes=[
  {x:4,y:4,v:48.7,c:'#1c98c9'}, {x:4,y:79,v:40.3,c:'#299fce'},
  {x:65,y:37,v:89,c:'#1d97c6'}, {x:65,y:145,v:7.2,c:'#eec45c'},
  {x:126,y:42,v:96.2,c:'#85877e'}, {x:187,y:48,v:72.1,c:'#28a838'},
  {x:187,y:137,v:24.1,c:'#d71920'}, {x:247,y:31,v:63.7,c:'#28a838'},
  {x:247,y:119,v:8.4,c:'#d71920'}, {x:247,y:4,v:7.8,c:'#28a838'},
  {x:308,y:21,v:59.7,c:'#28a838'}, {x:308,y:102,v:11.8,c:'#d71920'},
  {x:308,y:133,v:7.1,c:'#d71920'}, {x:308,y:152,v:1.3,c:'#d71920'},
 ];
 const links=[
  [0,2,48.7,0,0,'#56afd1'],[1,2,40.3,0,48.7,'#56afd1'],
  [2,4,89,0,0,'#56afd1'],[3,4,7.2,0,89,'#edce75'],
  [4,5,72.1,0,0,'#a3d49a'],[4,6,24.1,72.1,0,'#df818b'],
  [5,7,63.7,0,0,'#a3d49a'],[5,8,8.4,63.7,0,'#df818b'],
  [7,10,51.9,0,7.8,'#a3d49a'],[7,11,11.8,51.9,0,'#df818b'],
  [9,10,7.8,0,0,'#a3d49a'],[8,12,7.1,0,0,'#df818b'],[8,13,1.3,7.1,0,'#df818b'],
 ] as const;
 return <g stroke="none">{links.map(([from,to,value,sourceOffset,targetOffset,color],i)=>{
  const source=nodes[from],target=nodes[to],x1=source.x+w,x2=target.x,mid=(x1+x2)/2,y1=source.y+sourceOffset*u,y2=target.y+targetOffset*u,h=value*u;
  return <path key={i} fill={color} fillOpacity=".88" d={`M${x1} ${y1}C${mid} ${y1} ${mid} ${y2} ${x2} ${y2}V${y2+h}C${mid} ${y2+h} ${mid} ${y1+h} ${x1} ${y1+h}Z`}/>;
 })}{nodes.map((n,i)=><rect key={i} x={n.x} y={n.y} width={w} height={n.v*u} fill={n.c}/>)}</g>;
}
