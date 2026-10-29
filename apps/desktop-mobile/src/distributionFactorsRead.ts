import {add,neg,mul,equal,exact,same,validateReinvestmentSource,type Exact,type MixedFactors,type MixedEndpoint} from './mixedFactorsRead';
type Identity={owner:string;account:string;catalog:string;fund:string};
export type DistributionRights={distribution_ref:string;currency:string;amount:string;effective_ms:string;fee:string;tax:string;fee_effective_ms?:string;tax_effective_ms?:string;source:string};
export type DistributionCostEvent={event_id:string;kind:string;amount:string;effective_ms:string;reverses?:string};
export type DistributionPublication={identity:Identity;rights:DistributionRights;supersedes_original_id?:string;cost_events?:DistributionCostEvent[];published_ms:string;known_ms:string;seq:string;receipt_id:string;original_id:string;original_sha256:string;statement_id:string};
export type DistributionInput={identity:Identity;opening_end:number;closing_end:number;originals:{publication:DistributionPublication;document:number[]}[];consumptions:{consumption:{identity:Identity;distribution_ref:string;currency:string;net:string;confirmation_ms:number;known_ms:number;order_id:string};shares:string;nav:string;confirmation_id:string;source:string}[];events:{distribution_ref:string;original_id:string;event_id?:string;original_sha256?:string;reverses?:string;kind:string;amount:string;at_ms:number;conversion:MixedEndpoint['conversion']}[]};
const zero=()=>exact('0');
export function integerTime(v:unknown):number {if(typeof v==='string'&&!/^(0|[1-9]\d*)$/.test(v))throw Error('权益整数文本无效');const n=typeof v==='string'?Number(v):v;if(typeof n!=='number'||!Number.isSafeInteger(n)||n<0||n>8640000000000000)throw Error('权益时间或序号超界');return n;}
function economic(r:DistributionRights){return [r.distribution_ref,r.currency,r.amount,r.effective_ms,r.fee,r.tax,r.fee_effective_ms??null,r.tax_effective_ms??null];}
function costTotals(events:DistributionCostEvent[],at:number){let fee=zero(),tax=zero();for(const e of events)if(integerTime(e.effective_ms)<=at){const amount=e.reverses?neg(exact(e.amount)):exact(e.amount);if(e.kind==='fee')fee=add(fee,amount);else tax=add(tax,amount);}if(fee.n<0n||tax.n<0n)throw Error('实际成本余额无效');return {fee,tax};}
function validateCosts(previous:DistributionCostEvent[],p:DistributionPublication){
 const events=p.cost_events!;if(!Array.isArray(events)||!same(events.slice(0,previous.length),previous))throw Error('实际成本历史改变');
 const seen=new Map<string,DistributionCostEvent>(),reversed=new Set<string>();
 for(const e of events){if(!same(Object.keys(e).sort(),['event_id','kind','amount','effective_ms',...(e.reverses!==undefined?['reverses']:[])].sort())||typeof e.event_id!=='string'||!e.event_id.trim()||e.event_id.length>200||seen.has(e.event_id)||!['fee','tax'].includes(e.kind)||exact(e.amount).n<=0n||typeof e.effective_ms!=='string'||integerTime(e.effective_ms)<integerTime(p.rights.effective_ms)||integerTime(e.effective_ms)>integerTime(p.published_ms))throw Error('实际成本事件无效');
  if(e.reverses!==undefined){const target=seen.get(e.reverses);if(!target||target.reverses!==undefined||target.kind!==e.kind||!equal(exact(target.amount),exact(e.amount))||integerTime(target.effective_ms)>integerTime(e.effective_ms)||reversed.has(e.reverses))throw Error('实际成本冲销无效');reversed.add(e.reverses);}seen.set(e.event_id,e);
 }
 for(const at of [...events.map(e=>integerTime(e.effective_ms)),integerTime(p.published_ms)]){const t=costTotals(events,at);if(add(add(exact(p.rights.amount),neg(t.fee)),neg(t.tax)).n<=0n)throw Error('权益净额无效');}
 const t=costTotals(events,integerTime(p.published_ms));for(const kind of ['fee','tax'] as const){const last=t[kind].n===0n?undefined:String(Math.max(...events.filter(e=>e.kind===kind).map(e=>integerTime(e.effective_ms))));if(!equal(t[kind],exact(p.rights[kind]))||last!==p.rights[kind==='fee'?'fee_effective_ms':'tax_effective_ms'])throw Error('成本摘要不符完整事件');}
}
function legacySeeds(chain:DistributionPublication[],latest:DistributionPublication):DistributionCostEvent[]{return (['fee','tax'] as const).flatMap(kind=>{const r=latest.rights,time=r[kind==='fee'?'fee_effective_ms':'tax_effective_ms'];if(time===undefined)return [];const first=[...chain].sort((a,b)=>integerTime(a.seq)-integerTime(b.seq)).find(p=>equal(exact(p.rights[kind]),exact(r[kind]))&&p.rights[kind==='fee'?'fee_effective_ms':'tax_effective_ms']===time);if(!first)throw Error('旧成本来源缺失');return [{event_id:`${first.original_id}:${kind}`,kind,amount:r[kind],effective_ms:time}];}).sort((a,b)=>integerTime(a.effective_ms)-integerTime(b.effective_ms));}
function resolve(chain:DistributionPublication[]):DistributionPublication{
 const sorted=[...chain].sort((a,b)=>integerTime(a.seq)-integerTime(b.seq)),seen=new Map<string,DistributionPublication>();let latest:DistributionPublication|undefined;
 for(const p of sorted){if(seen.has(p.original_id))throw Error('权益原件重复');
  if(p.supersedes_original_id){const parent=seen.get(p.supersedes_original_id);if(!parent||!latest||!same(economic(parent.rights),economic(latest.rights))||integerTime(parent.seq)>=integerTime(p.seq)||integerTime(parent.known_ms)>integerTime(p.known_ms)||integerTime(parent.published_ms)>integerTime(p.published_ms))throw Error('权益父原件无效');
   const a=parent.rights,b=p.rights;if(!same([a.distribution_ref,a.currency,a.amount,a.effective_ms],[b.distribution_ref,b.currency,b.amount,b.effective_ms]))throw Error('权益毛额改变');
   if(p.cost_events!==undefined){if(!same(parent.cost_events??null,latest.cost_events??null))throw Error('权益父原件成本历史无效');validateCosts(latest.cost_events??legacySeeds([...seen.values()],latest),p);}else{if(latest.cost_events!==undefined)throw Error('成本事件历史被移除');for(const [amount,time] of [['fee','fee_effective_ms'],['tax','tax_effective_ms']] as const){if(exact(a[amount]).n!==0n&&(!equal(exact(a[amount]),exact(b[amount]))||a[time]!==b[time]))throw Error('已发生费用税款改变');}}
   latest=p;
  }else if(latest){if(![...seen.values()].some(v=>same(economic(v.rights),economic(p.rights))))throw Error('权益独立来源冲突');}else {if(p.cost_events!==undefined)validateCosts([],p);latest=p;}
  seen.set(p.original_id,p);
 }
 if(!latest)throw Error('独立权益来源缺失');return latest;
}
export async function validateDistribution(item:MixedFactors['items'][number],report:MixedFactors,openingCursor:unknown,closingCursor:unknown){
 const fail=()=>{throw Error('独立权益原件、实际消费或端点来源不一致');},d=item.distribution!,v7=report.version==='frozen-fund-cash-factors-v7'||report.version==='frozen-general-fund-component-factors-v4-independent-entitlements';
 const identity={owner:report.coverage!.owner,account:item.account,catalog:item.catalog,fund:item.fund};
 const prefix=(v:unknown)=>v as {funds?:{distribution_entitlements?:number}};
 if(!d||!same(d.identity,identity)||d.opening_end!==prefix(openingCursor).funds?.distribution_entitlements||d.closing_end!==prefix(closingCursor).funds?.distribution_entitlements||!Array.isArray(d.originals)||!Array.isArray(d.consumptions)||!Array.isArray(d.events))fail();
 integerTime(d.opening_end);integerTime(d.closing_end);
 const groups=new Map<string,DistributionPublication[]>(),ids=new Set<string>(),seqs=new Set<number>();
 for(const proof of d.originals){const p=proof.publication,r=p.rights,seq=integerTime(p.seq),published=integerTime(p.published_ms),known=integerTime(p.known_ms),effective=integerTime(r.effective_ms);
  if(typeof p.seq!=='string'||typeof p.published_ms!=='string'||typeof p.known_ms!=='string'||typeof r.effective_ms!=='string'||seq<=0||seq>d.closing_end||known<published||known>report.known_ms||published>report.known_ms||effective>published||!same(p.identity,d.identity)||r.currency!==item.native_currency||!r.distribution_ref.trim()||!r.source.trim()||r.source.length>2000||!p.receipt_id||!p.statement_id||!p.original_id||ids.has(p.original_id)||seqs.has(seq))fail();
  ids.add(p.original_id);seqs.add(seq);
  if(exact(r.amount).n<=0n||exact(r.fee).n<0n||exact(r.tax).n<0n||add(add(exact(r.amount),neg(exact(r.fee))),neg(exact(r.tax))).n<=0n)fail();
  for(const [amount,time] of [[r.fee,r.fee_effective_ms],[r.tax,r.tax_effective_ms]] as const){if(exact(amount).n===0n?time!==undefined:typeof time!=='string'||integerTime(time)<effective||integerTime(time)>published)fail();}
  if(!Array.isArray(proof.document)||!proof.document.length||proof.document.some(n=>!Number.isInteger(n)||n<0||n>255))fail();
  const raw=new Uint8Array(proof.document),wire=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(raw));
  const sha=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',raw)),n=>n.toString(16).padStart(2,'0')).join('');
  if(p.cost_events!==undefined&&(!v7||!p.supersedes_original_id))fail();
  const expected={version:p.cost_events!==undefined?3:p.supersedes_original_id?2:1,account_reference:d.identity.account,catalog:d.identity.catalog,fund:d.identity.fund,rights:r,...(p.supersedes_original_id?{supersedes_original_id:p.supersedes_original_id}:{}),...(p.cost_events!==undefined?{cost_events:p.cost_events}:{})};
  if(sha!==p.original_sha256||!same(wire,expected))fail();
  const chain=groups.get(r.distribution_ref)??[];chain.push(p);groups.set(r.distribution_ref,chain);
 }
 const latest=new Map([...groups].map(([ref,chain])=>[ref,resolve(chain)]));
 const usedOrders=new Set<string>(),usedConfirmations=new Set<string>();let consumed=zero(),shares=zero();
 for(const proof of d.consumptions){const c=proof.consumption,p=latest.get(c.distribution_ref),r=p?.rights;if(!r)fail();
  const at=integerTime(c.confirmation_ms),known=integerTime(c.known_ms);
  if(!same(c.identity,d.identity)||c.currency!==item.native_currency||known>report.known_ms||at>report.to_ms||usedOrders.has(c.order_id)||usedConfirmations.has(proof.confirmation_id)||!c.order_id||!proof.confirmation_id||exact(proof.shares).n<=0n||exact(proof.nav).n<=0n||!equal(mul(exact(proof.shares),exact(proof.nav)),exact(c.net))||!equal(exact(c.net),add(add(exact(r!.amount),neg(exact(r!.fee))),neg(exact(r!.tax)))))fail();
  usedOrders.add(c.order_id);usedConfirmations.add(proof.confirmation_id);
  if(p!.cost_events?.some(e=>integerTime(e.effective_ms)>at))fail();
  const source=JSON.parse(proof.source),actual=source.confirmed.preview.file.wire.distribution_rights;
  if(source.confirmed.recorded_ms!==known||integerTime(actual.effective_ms)!==integerTime(r!.effective_ms)||['fee_effective_ms','tax_effective_ms'].some(k=>{const a=actual[k],b=r![k as keyof DistributionRights];return a==null?b!==undefined:b===undefined||integerTime(a)!==integerTime(b)}))fail();
  await validateReinvestmentSource({order_id:c.order_id,confirmation_id:proof.confirmation_id,distribution_ref:c.distribution_ref,fund_component_id:item.id,at_ms:integerTime(r!.effective_ms),reinvestment_at_ms:at,share_delta:proof.shares,confirmation_nav:proof.nav,native:r!.amount,fee:r!.fee,tax:r!.tax,confirmation_source:proof.source,conversion:item.closing.conversion},item,report.coverage!,closingCursor,fail,true);
  if(at>report.from_ms){consumed=add(consumed,exact(c.net));shares=add(shares,exact(proof.shares));}
 }
 function pending(at:number,end:number):Exact{let total=zero();for(const [ref,chain] of groups){const visible=chain.filter(p=>integerTime(p.seq)<=end&&integerTime(p.rights.effective_ms)<=at);if(!visible.length)continue;const r=resolve(visible).rights;const matches=d.consumptions.filter(p=>p.consumption.distribution_ref===ref&&p.consumption.confirmation_ms<=at);if(matches.length>1)fail();if(matches.length)continue;
  let amount=exact(r.amount);const p=resolve(visible);if(p.cost_events!==undefined){const t=costTotals(p.cost_events,at);amount=add(add(amount,neg(t.fee)),neg(t.tax));}else for(const [value,time] of [[r.fee,r.fee_effective_ms],[r.tax,r.tax_effective_ms]] as const)if(time!==undefined&&integerTime(time)<=at)amount=add(amount,neg(exact(value)));total=add(total,amount);
 }return total;}
 const opening=pending(report.from_ms,d.opening_end),closing=pending(report.to_ms,d.closing_end);
 const expected=new Map<string,{amount:string;at:number;id:string;sha?:string;reverses?:string;kind?:string}>();let gross=zero(),fees=zero(),taxes=zero();
 if(v7){for(const [ref,p] of latest){const chain=[...groups.get(ref)!].sort((a,b)=>integerTime(a.seq)-integerTime(b.seq)),r=p.rights,first=chain.find(p=>equal(exact(p.rights.amount),exact(r.amount))&&p.rights.effective_ms===r.effective_ms)!;
  const planned=[{event:{event_id:`${first.original_id}:gross`,kind:'gross',amount:r.amount,effective_ms:r.effective_ms,reverses:undefined},source:first},...(p.cost_events??legacySeeds(chain,p)).map(event=>{const seed=chain.find(p=>p.cost_events===undefined&&event.reverses===undefined&&event.event_id===`${p.original_id}:${event.kind}`&&p.rights[event.kind as 'fee'|'tax']===event.amount&&p.rights[event.kind==='fee'?'fee_effective_ms':'tax_effective_ms']===event.effective_ms);const source=seed??chain.find(p=>p.cost_events?.some(e=>same(e,event)));if(!source)fail();return {event,source:source!};})];
  for(const {event,source} of planned){const at=integerTime(event.effective_ms);if(at<=report.from_ms||at>report.to_ms)continue;const key=JSON.stringify([ref,event.event_id]);if(expected.has(key))fail();expected.set(key,{amount:event.amount,at,id:source.original_id,sha:source.original_sha256,reverses:event.reverses,kind:event.kind});const amount=event.reverses?neg(exact(event.amount)):exact(event.amount);if(event.kind==='gross')gross=add(gross,amount);else if(event.kind==='fee')fees=add(fees,amount);else taxes=add(taxes,amount);}
 }}else{
 for(const [ref,p] of latest){const r=p.rights;for(const [kind,amount,time] of [['gross',r.amount,r.effective_ms],['fee',r.fee,r.fee_effective_ms],['tax',r.tax,r.tax_effective_ms]] as const){if(time===undefined)continue;const at=integerTime(time);if(at<=report.from_ms||at>report.to_ms)continue;
  const first=[...groups.get(ref)!].sort((a,b)=>integerTime(a.seq)-integerTime(b.seq)).find(p=>kind==='gross'?equal(exact(p.rights.amount),exact(amount)):equal(exact(p.rights[kind]),exact(amount))&&integerTime(p.rights[kind==='fee'?'fee_effective_ms':'tax_effective_ms'])===at);if(!first)fail();expected.set(JSON.stringify([ref,kind]),{amount,at,id:first!.original_id});if(kind==='gross')gross=add(gross,exact(amount));else if(kind==='fee')fees=add(fees,exact(amount));else taxes=add(taxes,exact(amount));
 }}}
 const seen=new Set<string>();let dividend=zero(),fee=zero(),tax=zero(),carry=zero();const rb=exact(item.native_currency===report.currency?'1':item.closing.conversion.rate);
 for(const event of d.events){const key=JSON.stringify([event.distribution_ref,v7?event.event_id:event.kind]),e=expected.get(key),cv=event.conversion,rate=exact(item.native_currency===report.currency?'1':cv.rate);
  if(v7?(!event.event_id||event.kind!==e?.kind||event.original_sha256!==e?.sha||event.reverses!==e?.reverses):[event.event_id,event.original_sha256,event.reverses].some(v=>v!==undefined))fail();
  if(!e||seen.has(key)||event.original_id!==e.id||event.at_ms!==e.at||!equal(exact(event.amount),exact(e.amount))||rate.n<=0n||cv.issue||cv.request.owner!==d.identity.owner||cv.request.base!==item.native_currency||cv.request.quote!==report.currency||cv.request.at_ms!==e.at||cv.request.known_ms!==report.known_ms||cv.request.amount!==event.amount||cv.native_amount!==event.amount||!equal(exact(cv.amount),mul(exact(event.amount),rate)))fail();
  if(item.native_currency===report.currency?(cv.status!=='native_currency'||cv.rate!==null||cv.observation_ids.length||cv.context_ids.length):(cv.status!=='direct'||cv.observation_ids.length!==1||cv.context_ids.length!==1||!cv.observation_ids[0]||!cv.context_ids[0]))fail();
  seen.add(key);const converted=event.reverses?neg(exact(cv.amount)):exact(cv.amount),shift=mul(event.reverses?neg(exact(event.amount)):exact(event.amount),add(rb,neg(rate)));if(event.kind==='gross'){dividend=add(dividend,converted);carry=add(carry,shift);}else if(event.kind==='fee'){fee=add(fee,neg(converted));carry=add(carry,neg(shift));}else if(event.kind==='tax'){tax=add(tax,neg(converted));carry=add(carry,neg(shift));}else fail();
 }
 if(seen.size!==expected.size||!equal(add(add(add(add(opening,gross),neg(fees)),neg(taxes)),neg(consumed)),closing))fail();
 return {opening,closing,consumed,shares,dividend,fee,tax,carry};
}
