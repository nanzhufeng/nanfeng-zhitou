import {calendarDay,type VolatilityRange,type VolatilityRow} from './volatilityHistory.ts';
type MarketCloses=Pick<VolatilityRow,'date'|'vix'|'vxn'>;
export type VolatilityEvent={
 id:string;date:string;title:string;detail:string;source:string;url:string;
 marketDate?:string;marketCloses?:MarketCloses;
};
const cboeTailEvents='https://www.cboe.com/insights/posts/vix-index-attribution-of-notable-tail-events/';
// Curated historical context, checked against the linked records.
// Dates are announcement/event calendar dates, not publication dates of later reviews.
export const volatilityEvents:VolatilityEvent[]=[
 {id:'flash-crash-20100506',date:'2010-05-06',title:'美股盘中闪崩后迅速回升',detail:'美国股指盘中突然重挫，随后迅速收回大部分跌幅。美国证交会与商品期货交易委员会联合调查了股指期货卖单、自动化交易和流动性变化如何在当天相互影响。',source:'美国证交会与商品期货交易委员会联合调查',url:'https://www.sec.gov/about/reports-publications/newsstudies2010marketevents-reportpdf'},
 {id:'us-credit-20110808',date:'2011-08-08',title:'美国主权信用评级下调后美股急跌',detail:'标普将美国主权信用评级从 AAA 降至 AA+。在评级下调后的首个交易日，投资者同时担忧美国债务上限争议和全球增长放缓，标普500指数收跌约 6.7%。',source:'芝加哥期权交易所市场复盘',url:cboeTailEvents},
 {id:'china-market-20150824',date:'2015-08-24',title:'中国股市急跌，全球股市承压',detail:'上证综指单日下跌逾 8%。随着全球增长担忧升温，美国股市也遭抛售，标普500指数收跌约 3.9%。',source:'芝加哥期权交易所市场复盘',url:cboeTailEvents},
 {id:'vix-products-20180205',date:'2018-02-05',title:'美股急跌与波动率产品集中调仓',detail:'美股下跌伴随波动率跳升。国际清算银行的复盘指出，杠杆和反向波动率产品在收盘前都需要买入波动率期货，集中的再平衡交易放大了期货价格变化。',source:'国际清算银行复盘',url:'https://www.bis.org/publications/equity-market-turbulence-5-february-role-exchange-traded-volatility-products'},
 {id:'fed-20200315',date:'2020-03-15',marketDate:'2020-03-16',title:'疫情冲击下美联储紧急降息',detail:'美联储在周日紧急把联邦基金利率目标区间下调至 0%–0.25%，并宣布增持至少 5,000 亿美元国债和 2,000 亿美元机构抵押贷款支持证券，以支持经济和市场运行。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20200315a.htm'},
 {id:'pandemic-20200316',date:'2020-03-16',title:'新冠疫情冲击下美股熔断',detail:'随着疫情扩散，各地采取防疫限制措施，市场对经济活动中断的担忧加剧。标普500指数当天触发熔断，最终收跌约 12%。',source:'芝加哥期权交易所市场复盘',url:cboeTailEvents},
 {id:'selloff-20210127',date:'2021-01-27',title:'疫情下复苏担忧升温，美股急跌',detail:'投资者重新评估疫情对经济恢复的影响，标普500指数下跌约 3.3%。芝加哥期权交易所将当天列为复苏预期转弱时的典型波动事件。',source:'芝加哥期权交易所市场复盘',url:cboeTailEvents},
 {id:'fed-20220126',date:'2022-01-26',marketDate:'2022-01-27',title:'美联储释放即将加息信号',detail:'美联储当日维持近零利率，但指出在通胀明显高于目标、劳动力市场强劲的情况下，很快适合上调利率。随后一个交易日，美股波动仍处高位。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220126a.htm'},
 {id:'us-treasury-20220224',date:'2022-02-24',title:'俄乌战争爆发，美国公布对俄制裁',detail:'美国财政部在俄罗斯入侵乌克兰当天公布针对俄金融机构等对象的制裁。',source:'美国财政部公告',url:'https://home.treasury.gov/news/press-releases/jy0608'},
 {id:'fed-20220316',date:'2022-03-16',title:'美联储上调利率',detail:'联邦基金利率目标区间上调至 0.25%–0.50%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220316a.htm'},
 {id:'fed-20220504',date:'2022-05-04',title:'美联储加息并公布缩表起始日',detail:'利率目标区间上调至 0.75%–1.00%，拟于 6 月 1 日开始缩减资产负债表。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220504a.htm'},
 {id:'fed-20220615',date:'2022-06-15',title:'美联储继续加息',detail:'联邦基金利率目标区间上调至 1.50%–1.75%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220615a.htm'},
 {id:'fed-20220921',date:'2022-09-21',title:'美联储上调利率至 3.00%–3.25%',detail:'声明同时确认继续缩减国债、机构债及机构抵押贷款支持证券持有量。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20220921a.htm'},
 {id:'uk-gilts-20220928',date:'2022-09-28',title:'英国国债市场失序，英国央行紧急买债',detail:'英国长期国债收益率急升，使用杠杆的养老金投资策略面临追加抵押品压力，抛售进一步加剧市场波动。英国央行从 9 月 28 日起临时买入长期国债，购债操作于 10 月 14 日结束。',source:'英国央行国债市场复盘',url:'https://www.bankofengland.co.uk/quarterly-bulletin/2023/2023/financial-stability-buy-sell-tools-a-gilt-market-case-study'},
 {id:'svb-20230310',date:'2023-03-10',title:'硅谷银行遭遇挤兑后被接管',detail:'硅谷银行公布证券出售亏损及融资计划后，储户集中提款。加州监管部门关闭该行，并指定美国联邦存款保险公司接管。美联储后续报告复盘了利率风险管理和监管处置。',source:'美联储调查报告',url:'https://www.federalreserve.gov/publications/2023-April-SVB-Executive-Summary.htm'},
 {id:'boj-20240731',date:'2024-07-31',title:'日本央行上调利率',detail:'日本央行将无担保隔夜拆借利率引导目标调整至约 0.25%，自 8 月 1 日起生效。',source:'日本央行会议纪要',url:'https://www.boj.or.jp/en/mopo/mpmsche_minu/minu_2024/g240731.htm'},
 {id:'carry-20240805',date:'2024-08-05',title:'全球股市急跌，日元套息交易平仓',detail:'日本央行加息后，日元走强，以低息日元融资买入其他资产的交易加速平仓。国际清算银行复盘指出，杠杆交易的平仓放大了跨市场震荡，标普500指数当天收跌约 3%。',source:'国际清算银行复盘',url:'https://www.bis.org/publ/bisbull90.htm'},
 {id:'fed-20240918',date:'2024-09-18',title:'美联储降息',detail:'联邦基金利率目标区间下调 0.50 个百分点，至 4.75%–5.00%。',source:'美联储声明',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20240918a.htm'},
 {id:'tariffs-20250402',date:'2025-04-02',marketDate:'2025-04-04',title:'美国公布新关税，贸易摩擦升级',detail:'美国在 4 月 2 日收盘后公布新一轮关税。随后中国宣布反制措施，投资者担忧贸易摩擦持续，美股在接下来的交易日遭到抛售。',source:'芝加哥期权交易所市场复盘',url:cboeTailEvents},
 {id:'tariffs-20250409',date:'2025-04-09',title:'美国暂缓多项新关税，美股反弹',detail:'美国宣布对许多贸易伙伴暂缓执行较高的新增关税 90 天，但对中国采取不同安排。此前连续下跌的美国股市在宣布后大幅反弹。',source:'路透社市场报道',url:'https://www.investing.com/news/economy-news/stocks-rally-on-trump-tariff-pause-after-market-rout-3977563'},
 {id:'fed-20260729',date:'2026-07-29',title:'美联储维持利率，三名委员主张加息',detail:'委员会以 9 票对 3 票维持联邦基金利率目标区间在 3.50%–3.75%。反对者主张加息 0.25 个百分点。声明指出能源等部分行业的供给冲击推高了通胀。',source:'美联储利率决议原文',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20260729a.htm'},
 {id:'fed-20260916',date:'2026-09-16',title:'美联储加息 0.25 个百分点',detail:'委员会一致同意把联邦基金利率目标区间上调至 3.75%–4.00%，并继续维持银行体系充足的准备金。',source:'美联储利率决议原文',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20260916a.htm'},
 {id:'fed-20261028',date:'2026-10-28',title:'美联储维持利率，两名委员主张加息',detail:'委员会以 10 票对 2 票维持联邦基金利率目标区间在 3.75%–4.00%。声明指出通胀仍偏高，委员会将结合后续数据判断政策力度。',source:'美联储利率决议原文',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20261028a.htm'},
 {id:'tech-20261105',date:'2026-11-05',title:'芯片与数据中心相关股下挫',detail:'路透社记录当日芯片与数据中心相关股票大幅下跌，纳斯达克综合指数领跌美股主要股指。',source:'路透社报道（Kitco 转载）',url:'https://www.kitco.com/news/off-the-wire/2026-11-05/wall-st-slumps-sharp-tech-losses-put-nasdaq-course-correction'},
 {id:'ant-20261119',date:'2026-11-19',title:'人工智能公司 Anthropic 在纳斯达克上市',detail:'Anthropic 的 A 类普通股在纳斯达克开始交易，股票代码为 ANT，发行价为每股 83 美元。公司同时向英伟达、谷歌等企业完成私募配售。',source:'公司上市公告',url:'https://www.anthropic.com/news/ipo-close'},
 {id:'selloff-20261120',date:'2026-11-20',title:'人工智能和芯片股遭抛售，美股大跌',detail:'Anthropic 上市次日与英伟达财报公布后，市场对人工智能投资支出及科技股估值的担忧持续。英伟达收跌 13.8%，Anthropic 收跌 9.1%。纳斯达克综合指数下跌 5.28%，标普500指数下跌 3.70%。',source:'路透社收盘报道（转载）',url:'https://www.marketscreener.com/news/wall-st-ends-sharply-lower-on-ai-selloff-s-p-500-dow-in-correction-ce785ed3dd80f527'},
 {id:'ai-rebound-20261127',date:'2026-11-27',title:'感恩节后半日市，人工智能概念股反弹',detail:'感恩节后美股仅交易半天。此前一周，英伟达首席执行官变动及 Anthropic 一度跌破发行价加剧了科技板块波动。当天资金回流部分前期大跌的人工智能股票，美股主要指数上涨。',source:'路透社收盘报道（转载）',url:'https://www.kitco.com/news/off-the-wire/2026-11-27/wall-street-ends-higher-battered-ai-stocks-gain-volatile-week'},
 {id:'tech-20261207',date:'2026-12-07',title:'大型科技股走弱，美股主要指数下跌',detail:'美联社收盘报道记录英伟达、特斯拉等大型科技股走弱，纳斯达克综合指数收跌约 1.5%。',source:'美联社收盘报道（Newser 转载）',url:'https://www.newser.com/article/d6b55f296c12d0c2611bacf28426635b/how-major-us-stock-indexes-fared-monday-1272026.html'},
 {id:'fed-20261209',date:'2026-12-09',title:'美联储加息至 4.00%–4.25%',detail:'委员会以 12 票对 0 票上调联邦基金利率目标区间 0.25 个百分点。声明指出经济保持较强增长，但通胀仍偏高，委员会将推动通胀回到 2% 目标。',source:'美联储利率决议原文',url:'https://www.federalreserve.gov/newsevents/pressreleases/monetary20261209a.htm'},
];
export function buildVolatilityEvents(rows:VolatilityRow[],context:VolatilityEvent[]=volatilityEvents){
 const byDate=new Map(rows.map(row=>[row.date,row]));
 return context.map(event=>{
  const date=event.marketDate??event.date;
  const row=byDate.get(date);
  return {...event,marketCloses:{date,vix:row?.vix??null,vxn:row?.vxn??null}};
 }).sort((a,b)=>a.date.localeCompare(b.date)||a.id.localeCompare(b.id));
}

const fedStatementUrl=/^https:\/\/www\.federalreserve\.gov\/newsevents\/pressreleases\/monetary(\d{4})(\d{2})(\d{2})a\.htm$/;
function fedStatement(url:string):VolatilityEvent|undefined{
 const match=url.match(fedStatementUrl);if(!match)return;
 const date=match.slice(1).join('-');
 const day=calendarDay(date);
 if(!Number.isFinite(day)||new Date(day*86400000).toISOString().slice(0,10)!==date)return;
 return {id:'fed-'+match.slice(1).join(''),date,title:'美联储公布利率决议',
  detail:'美联储已发布本次决议，中文要点尚未收录。',source:'美联储利率决议原文',url};
}

export function parseFedVolatilityEvents(body:string,fetchedMs:number,parser=new DOMParser()){
 if(/<!DOCTYPE|<!ENTITY/i.test(body))throw Error('美联储事件来源格式无效。');
 const document=parser.parseFromString(body,'application/xml');
 if(document.querySelector('parsererror')||!document.querySelector('rss > channel'))throw Error('美联储事件来源格式无效。');
 const events:VolatilityEvent[]=[];
 for(const item of Array.from(document.querySelectorAll('rss > channel > item')).slice(0,100)){
  if(item.querySelector('title')?.textContent?.trim()!=='Federal Reserve issues FOMC statement')continue;
  const publication=Date.parse(item.querySelector('pubDate')?.textContent??'');
  if(!Number.isFinite(publication)||publication>fetchedMs)continue;
  const event=fedStatement(item.querySelector('link')?.textContent?.trim()??'');
  if(event&&calendarDay(event.date)*86400000<=publication)events.push(event);
 }
 if(!events.length)throw Error('美联储事件暂不可用。');
 return events;
}

/** Cache only links whose origin and statement date can be revalidated. */
export function decodeFedVolatilityEvents(body:string){
 const links:unknown=JSON.parse(body);
 if(!Array.isArray(links)||links.length>192)throw Error('历史事件缓存无效。');
 return links.flatMap(url=>typeof url==='string'?(fedStatement(url)??[]):[]);
}

export function mergeVolatilityContext(live:VolatilityEvent[]=[]){
 const byId=new Map(live.map(event=>[event.id,event]));
 for(const event of volatilityEvents)byId.set(event.id,event);
 return [...byId.values()];
}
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
