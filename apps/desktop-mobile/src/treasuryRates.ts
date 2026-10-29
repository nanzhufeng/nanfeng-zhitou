export type TreasuryRate={value:number;date:string;previousDate:string|null;changeBp:number|null};
export type TreasuryRates=Partial<Record<'ust2y'|'ust10y',TreasuryRate>>;
export const treasurySource='美国财政部 · 日度票面收益率';
export function parseTreasuryRates(body:string,today=new Date().toISOString().slice(0,10)):TreasuryRates{
 const rows=body.replace(/^\uFEFF/,'').trim().split(/\r?\n/).map(line=>line.split(',').map(cell=>cell.trim().replace(/^"([^"\r\n]*)"$/,'$1')));
 const head=rows.shift()??[];if(head[0]!=='Date'||['2 Yr','10 Yr'].some(name=>head.filter(v=>v===name).length!==1))throw Error('财政部数据格式无法核对。');
 const result:TreasuryRates={};
 for(const [id,column]of [['ust2y','2 Yr'],['ust10y','10 Yr']] as const){
  const index=head.indexOf(column),values=new Map<string,number>();
  for(const row of rows){
   if(row.length!==head.length)continue;const m=/^(\d{2})\/(\d{2})\/(\d{4})$/.exec(row[0]);if(!m)continue;
   const date=`${m[3]}-${m[1]}-${m[2]}`;const stamp=new Date(`${date}T00:00:00Z`);if(!Number.isFinite(stamp.getTime())||stamp.toISOString().slice(0,10)!==date||date>today)continue;
   const raw=row[index];if(!/^\d+(?:\.\d+)?$/.test(raw))continue;const value=Number(raw);if(value>50)continue;values.set(date,value);
  }
  const sorted=[...values].sort(([a],[b])=>b.localeCompare(a));if(!sorted.length)continue;
  const [date,value]=sorted[0],previous=sorted[1];result[id]={value,date,previousDate:previous?.[0]??null,changeBp:previous?Math.round((value-previous[1])*10000)/100:null};
 }
 return result;
}

export function parseFredTreasuryRates(body:string,today=new Date().toISOString().slice(0,10)):TreasuryRates{
 const rows=body.replace(/^\uFEFF/,'').trim().split(/\r?\n/);if(rows.shift()!=='observation_date,DGS2,DGS10')throw Error('联储数据格式无法核对。');
 return parseTreasuryRates('Date,"2 Yr","10 Yr"\n'+rows.map(line=>{const m=/^(\d{4})-(\d{2})-(\d{2}),([^,]*),([^,]*)$/.exec(line);return m?`${m[2]}/${m[3]}/${m[1]},${m[4]},${m[5]}`:''}).join('\n'),today);
}
export type TreasuryProvider='treasury'|'fred';
export const treasuryProviderLabel=(provider:TreasuryProvider)=>provider==='fred'?'美联储H.15 · FRED':'美国财政部';
export const treasuryProviderScope=(provider:TreasuryProvider)=>provider==='fred'?'美联储H.15固定期限国债市场收益率；百分比，未经季节调整，1 bp = 0.01个百分点；日度公布值，非实时成交。':'美国国债票面收益率曲线；百分比，1 bp = 0.01个百分点；不是实时成交收益率。';
