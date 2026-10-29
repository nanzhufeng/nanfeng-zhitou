import {useState} from 'react';
export function validUnsupportedTrade(value:unknown,account:string):boolean{
 if(!value||typeof value!=='object')return false;
 const row=value as Record<string,unknown>,fields=row.raw_fields;
 if(!fields||typeof fields!=='object'||Array.isArray(fields))return false;
 const raw=fields as Record<string,unknown>;
 return typeof row.stable_id==='string'&&/^[0-9a-f]{64}$/.test(row.stable_id)
  &&row.account===account&&raw.accountId===account&&typeof row.asset_category==='string'&&row.asset_category!=='STK'
  &&['trade_id','conid','symbol','currency','date_time_text','settlement_date_text'].every(k=>typeof row[k]==='string'&&Boolean(row[k]))
  &&Object.values(raw).every(v=>typeof v==='string')
  &&raw.tradeID===row.trade_id&&raw.conid===row.conid&&raw.symbol===row.symbol&&raw.currency===row.currency
  &&raw.assetCategory===row.asset_category&&raw.dateTime===row.date_time_text&&raw.settleDateTarget===row.settlement_date_text;
}
/** Original source fields only. No stock/fund projection or write control. */
export function BrokerUnsupportedTrades({rows}:{rows:unknown[]}){
 const [page,setPage]=useState(0);
 if(!rows.length)return null;
 const pages=Math.ceil(rows.length/20),current=Math.min(page,pages-1);
 const selected=rows.slice(current*20,(current+1)*20);
 return <section aria-label="不支持交易来源缺口">
  <strong>部分解析：暂不支持的交易 {rows.length} 行</strong>
  <p>这些交易仅保留已校验结构的原字段；数量、价格及资产金融单位未核实，不按股票或基金解释，不入账、不自动映射。整月仍为部分审阅，相关 NAV 为 未知／待补。</p>
  {pages>1&&<label>来源页<select aria-label="不支持交易来源页" value={current} onChange={e=>setPage(Number(e.target.value))}>{Array.from({length:pages},(_,i)=><option key={i} value={i}>{i+1} / {pages}</option>)}</select></label>}
  <ul>{selected.map((item:any,i:number)=><li key={item.stable_id??i}>类别 {item.asset_category} · {item.symbol} · {item.currency} · 来源交易 {item.trade_id} · 原时点 {item.date_time_text}；金融语义待核</li>)}</ul>
  <details><summary>查看本页不支持交易的原始字段</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify(selected,null,2)}</pre></details>
 </section>;
}
