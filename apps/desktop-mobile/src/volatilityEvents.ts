import {calendarDay,type VolatilityRange} from './volatilityHistory';
export type VolatilityEvent={id:string;date:string;title:string;detail:string;source:string;url:string};
// Curated historical context, checked against the linked primary sources on 2026-10-26.
// Dates are announcement/event calendar dates, not publication dates of later reviews.
export const volatilityEvents:VolatilityEvent[]=[
 {id:'fed-20200315',date:'2020-03-15',title:'美联储紧急降息',detail:'联邦基金利率目标区间下调至 0%–0.25%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20200315a.htm'},
 {id:'fed-20220316',date:'2022-03-16',title:'美联储上调利率',detail:'联邦基金利率目标区间上调至 0.25%–0.50%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220316a.htm'},
 {id:'fed-20220615',date:'2022-06-15',title:'美联储继续加息',detail:'联邦基金利率目标区间上调至 1.50%–1.75%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220615a.htm'},
 {id:'svb-20230310',date:'2023-03-10',title:'硅谷银行关闭',detail:'加州金融保护与创新部门关闭硅谷银行。',source:'美联储调查报告',url:'https://www.federalreserve.gov/publications/2023-April-SVB-Executive-Summary.htm'},
 {id:'boj-20240731',date:'2024-07-31',title:'日本央行上调利率',detail:'日本央行将无担保隔夜拆借利率引导目标调整至约 0.25%，自 8 月 1 日起生效。',source:'日本央行会议纪要',url:'https://www.boj.or.jp/en/mopo/mpmsche_minu/minu_2024/g240731.htm'},
 {id:'fed-20240918',date:'2024-09-18',title:'美联储降息',detail:'联邦基金利率目标区间下调 0.50 个百分点，至 4.75%–5.00%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20240918a.htm'},
];
export function eventGroups(range:VolatilityRange,width:number,events=volatilityEvents){
 const span=range.end-range.start;if(span<=0||width<=0)return [];
 const groups:{x:number;events:VolatilityEvent[]}[]=[];
 for(const event of [...events].sort((a,b)=>a.date.localeCompare(b.date))){
  const day=calendarDay(event.date);if(day<range.start||day>range.end)continue;
  const x=Math.max(22,Math.min(width-22,(day-range.start)/span*width)),last=groups.at(-1);
  if(last&&x-last.x<48){last.events.push(event);}else groups.push({x,events:[event]});
 }
 return groups;
}
