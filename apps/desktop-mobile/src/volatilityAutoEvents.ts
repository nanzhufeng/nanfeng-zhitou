import {usCashEquitySessionEnds} from './accountBenchmarkMarketCalendar';
import {marketStamp} from './publicMarket';
import {calendarDay,dateText,dayMs,type VolatilityRow} from './volatilityHistory';
import type {VolatilityEvent} from './volatilityEvents';

const origin='https://news.rthk.hk',source='香港电台财经新闻';
const articlePath=/^\/rthk\/ch\/component\/k2\/(\d{7}-\d{8})\.htm$/;
const marketName=/美股|道指|道瓊斯|道琼斯|納指|纳指|納斯達克|纳斯达克|標普\s*500|标普\s*500|標準普爾500|标准普尔500/;
const closeWords=/高收|低收|收[市報报盤盘升漲涨挫跌高低]/;
const headlineMove=/跌|升|挫|漲|涨|反彈|反弹/;
const uncertain=/預計|预计|預期|预期|料將|料将|或會|或会|可能|如果|若[美聯联納纳發发]|模擬|模拟|上周|上週|上月|去年|來年|来年/;
type NewsRequest=(operation:{action:'volatilityNewsIndex'|'volatilityNewsArticle';query:string})=>Promise<{body:string;fetchedMs:number}>;
type AutoEvent=VolatilityEvent&{publishedMs:number};

function parseHtml(body:string){
 const template=document.createElement('template');
 template.innerHTML=body;
 return template.content;
}

function candidates(body:string,archiveDate:string){
 const ids=new Set<string>();
 for(const link of parseHtml(body).querySelectorAll('a[href]')){
  const title=link.textContent?.trim()??'';
  if(!marketName.test(title)||!headlineMove.test(title)&&!closeWords.test(title))continue;
  try{
   const url=new URL(link.getAttribute('href')??'',origin);
   if(url.origin!==origin||url.username||url.password||url.hash)continue;
   if(url.search&&url.search!==`?archive_date=${archiveDate}`)continue;
   const id=url.pathname.match(articlePath)?.[1];
   if(id?.endsWith(archiveDate.replaceAll('-','')))ids.add(id);
  }catch{/* Skip malformed archive entries. */}
 }
 return [...ids].slice(0,4);
}

function verifiedEvent(date:string,id:string,body:string,now:number):AutoEvent|undefined{
 const html=parseHtml(body),url=`${origin}/rthk/ch/component/k2/${id}.htm`;
 if(html.querySelector('link[rel="canonical"]')?.getAttribute('href')!==url)return;
 const heading=html.querySelector('h2.itemTitle')?.textContent?.trim()??'';
 if(!marketName.test(heading)||!headlineMove.test(heading)&&!closeWords.test(heading))return;
 const published=html.querySelector('.createddate')?.textContent?.trim().match(/^(\d{4}-\d{2}-\d{2}) HKT (\d{2}):(\d{2})$/);
 if(!published)return;
 const publishedMs=Date.parse(`${published[1]}T${published[2]}:${published[3]}:00+08:00`);
 if(!Number.isFinite(publishedMs)||publishedMs>now||published[1].replaceAll('-','')!==id.slice(-8))return;
 const stamp=marketStamp(publishedMs/1000,true);
 const minute=Number(stamp.slice(8,10))*60+Number(stamp.slice(10,12));
 if(stamp.slice(0,8)!==date.replaceAll('-','')||minute<usCashEquitySessionEnds(date).regularEnd)return;

 const content=html.querySelector('.itemFullText');
 if(!content)return;
 content.querySelectorAll('script,style,iframe').forEach(node=>node.remove());
 content.querySelectorAll('br').forEach(node=>node.replaceWith('\n'));
 const text=(content.textContent??'').trim().slice(0,3500);
 if(!marketName.test(text))return;
 const facts=text.split(/[。！？\n；]/).filter(sentence=>!uncertain.test(sentence));
 if(!facts.some(fact=>marketName.test(fact)&&/收報|收报|收盤|收盘|收市/.test(fact)))return;
 const rateDecision=facts.map(fact=>fact.match(/美[聯联][儲储](?:局|委員會|委员会)?(?:一致|當日|当日)?(?:宣布|宣佈|決定|决定)(?:將|将)?(加息|減息|减息|降息|維持利率不變|维持利率不变)/)?.[1]).find(Boolean);
 if(rateDecision){
  const decision=/加息/.test(rateDecision)?'加息':/持利率/.test(rateDecision)?'维持利率不变':'降息';
  return {id:'market-rthk-'+date,date,title:'美联储宣布'+decision,
   detail:`据香港电台当天的美国股市收市报道，美联储公布议息决定，${decision}。`,
   source,url,publishedMs};
 }

 // Only express facts matched in the original article. Market timing alone
 // never supplies a cause, and commentary or forecasts cannot become events.
 const sectors=[
  {source:/科技股/,name:'科技股'},
  {source:/晶片股|芯片股|半導體股|半导体股/,name:'芯片股'},
  {source:/銀行股|银行股/,name:'银行股'},
  {source:/能源股/,name:'能源股'},
 ] as const;
 for(const sector of sectors){
  const pattern=new RegExp(sector.source.source+'(?:普遍|普|集體|集体)?(重挫|急跌|大跌|下挫|下跌|走弱|轉弱|转弱|上揚|上扬|走強|走强|大漲|大涨|反彈|反弹|上升|上漲|上涨)');
  const move=facts.map(fact=>fact.match(pattern)?.[1]).find(Boolean);
  if(!move)continue;
  const direction=/挫|跌|弱/.test(move)?'下跌':'上涨';
  const subject=sector.name+direction;
  const indexMove=facts.map(fact=>fact.match(/(?:標普|标普|標準普爾|标准普尔)\s*500(?:指數|指数)[^。；\n]{0,85}?收[報报][^。；\n]{0,55}?(?:跌幅|升幅|漲幅|涨幅)(約|约|近|逾)?\s*(\d{1,2}(?:\.\d{1,2})?)%/)).find(Boolean);
  const indexText=indexMove&&Number(indexMove[2])<=25
   ?`标普500指数收${/跌幅/.test(indexMove[0])?'跌':'涨'}${indexMove[1]==='逾'?'超过':indexMove[1]?'约':''}${indexMove[2]}%。`:'';
  const revenue=facts.map(fact=>fact.match(/(?:據報|据报)\s*(OpenAI|Anthropic|Nvidia|AMD)\s*收入增[長长]低[於于][內内]部目[標标]/i)?.[1]).find(Boolean);
  const background=revenue?`报道还转述，${revenue} 的收入增长低于其内部目标。`:'';
  return {id:'market-rthk-'+date,date,title:'美股收盘：'+subject,
   detail:`据香港电台报道，美国股市收盘时，${sector.name}${direction}。${background}${indexText}`,
   source,url,publishedMs};
 }
}

export async function discoverVolatilityEvents(rows:VolatilityRow[],now:number,covered:ReadonlySet<string>,request:NewsRequest){
 const today=calendarDay(new Date(now).toISOString().slice(0,10));
 const dates=rows.filter(row=>row.day>=today-365&&row.day<=today&&!covered.has(row.date)
  &&((row.vix!=null&&row.vix>30)||(row.vxn!=null&&row.vxn>30)))
  .map(row=>row.date).sort().slice(-2).reverse();
 const events:AutoEvent[]=[];
 for(const date of dates){
  const archiveDate=dateText(calendarDay(date)+1);
  try{
   const {body}=await request({action:'volatilityNewsIndex',query:archiveDate});
   for(const id of candidates(body,archiveDate)){
    const report=await request({action:'volatilityNewsArticle',query:id}).catch(()=>undefined);
    const event=report&&verifiedEvent(date,id,report.body,now);
    if(event){events.push(event);break;}
   }
  }catch{/* Retain existing entries and leave an unverified day empty. */}
 }
 return events;
}

const storageKey='nanfeng.volatility-public-events.v1';
const attempts=new Map<string,number>();
let pending:Promise<AutoEvent[]>|undefined;
let archive:AutoEvent[]|undefined;

export function cachedVolatilityAutoEvents(){
 if(archive)return archive;
 try{
  const raw=localStorage.getItem(storageKey);
  const parsed:unknown=raw&&raw.length<=500_000?JSON.parse(raw):[];
  archive=Array.isArray(parsed)?parsed.filter((event):event is AutoEvent=>{
   if(!event||typeof event.date!=='string'||!/^\d{4}-\d{2}-\d{2}$/.test(event.date)||
     event.id!=='market-rthk-'+event.date||event.source!==source||typeof event.url!=='string'||
     typeof event.title!=='string'||event.title.length>140||typeof event.detail!=='string'||event.detail.length>500||
     !Number.isSafeInteger(event.publishedMs))return false;
   const id=event.url.startsWith(origin)?event.url.slice(origin.length).match(articlePath)?.[1]:undefined;
   return !!id&&Number.isFinite(calendarDay(event.date))&&id.endsWith(dateText(calendarDay(event.date)+1).replaceAll('-',''));
  }):[];
 }catch{archive=[]}
 return archive;
}

export function refreshVolatilityAutoEvents(rows:VolatilityRow[],now:number,covered:ReadonlySet<string>,request:NewsRequest){
 if(pending)return pending;
 const excluded=new Set([...covered,...cachedVolatilityAutoEvents().map(event=>event.date)]);
 for(const [date,retryAt] of attempts){
  if(now<retryAt)excluded.add(date);
  else attempts.delete(date);
 }
 const recordAttempt:NewsRequest=operation=>{
  if(operation.action==='volatilityNewsIndex'){
   const date=dateText(calendarDay(operation.query)-1);
   attempts.set(date,now+(calendarDay(new Date(now).toISOString().slice(0,10))-calendarDay(date)<3?30*60_000:dayMs));
  }
  return request(operation);
 };
 pending=discoverVolatilityEvents(rows,now,excluded,recordAttempt).then(found=>{
  if(found.length){
   const byDate=new Map([...cachedVolatilityAutoEvents(),...found].map(event=>[event.date,event]));
   archive=[...byDate.values()].sort((a,b)=>a.date.localeCompare(b.date)).slice(-1024);
   try{localStorage.setItem(storageKey,JSON.stringify(archive));}catch{/* Keep verified events readable in this session. */}
  }
  return cachedVolatilityAutoEvents();
 }).finally(()=>{pending=undefined});
 return pending;
}
