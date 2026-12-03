import {AnalysisDisclosure} from './AnalysisDisclosure';
import type {CalendarOrderEvent} from './accountAnalysis';
const date=(at:number)=>new Date(at).toISOString().slice(0,10);
const roles:Record<string,string>={order:'订单发生',confirmation:'确认',nav:'净值归属',disclosure:'披露',collection:'采集',termination:'终止'};
const lifecycle:Record<string,string>={confirmed:'已确认',pending:'待确认',terminated:'已结束'};
const key=(e:CalendarOrderEvent)=>[e.account,e.group_id,e.order_id].join(':');
export function AccountCalendarOrders({selected,all,masked}:{selected:CalendarOrderEvent[];all:CalendarOrderEvent[];masked:boolean}){
 const included=new Set(selected.map(key)),groups=new Map<string,CalendarOrderEvent[]>();
 for(const event of all){const id=key(event);if(included.has(id))groups.set(id,[...(groups.get(id)??[]),event]);}
 if(!groups.size)return null;
 const dates=(events:CalendarOrderEvent[],field:keyof CalendarOrderEvent)=>[...new Set(events.flatMap(e=>typeof e[field]==='number'?[date(e[field] as number)]:[]))].sort().join('、')||'—';
 return <details className="analysis-secondary analysis-calendar-orders" aria-label="所选期间订单事件">
  <summary><span>订单与日期</span><small>{groups.size} 笔</small></summary>
  <div className="analysis-compact-records">{[...groups].map(([id,events])=>{const event=events[0];return <details className="analysis-order-record" aria-label="订单详情" key={id}>
   <summary><span><strong>{event.kind} · {event.symbol}</strong><small>{event.channel}</small></span><time>{date(event.order_date_ms)}</time></summary>
   <dl className="analysis-record-fields">{[['订单状态',[...new Set(events.map(e=>lifecycle[e.lifecycle]??e.lifecycle))].join('、')],['订单发生日',dates(events,'order_date_ms')],['确认日',dates(events,'confirmation_date_ms')],['净值归属日',dates(events,'nav_date_ms')],['披露日',dates(events,'disclosure_date_ms')],['采集日',dates(events,'collected_ms')]].map(([label,text])=><div key={label}><dt>{label}</dt><dd>{text}</dd></div>)}</dl>
   <details className="analysis-record-source"><summary>原始来源</summary><p>订单编号 {masked?'••••':event.order_id}</p>{events.map(e=><p key={e.id}>{roles[e.date_role]??e.date_role} · {date(e.at_ms)}<small>{masked?'••••':e.evidence_fingerprint}</small></p>)}</details>
  </details>})}</div>
 </details>;
}
