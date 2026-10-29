import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
assert.ok(process.env.NANFENG_M3_HISTORY_DTO,'provide the actual bounded-history Native DTO');
const dto=JSON.parse(readFileSync(process.env.NANFENG_M3_HISTORY_DTO,'utf8'));
assert.equal(dto.sameMillisecondDistinctTasks,205);assert.equal(dto.oldest.jobs.length,5);
const window=new Window({url:'http://native-history-dto.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');
const {BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
const {BrokerMonthSettings}=await server.ssrLoadModule('/src/BrokerMonthSettings.tsx');
const {JournalDraftSnapshotContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function click(c,text){const b=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false,text);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
async function input(c,label,value){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
async function fixture(run,{month,readonly=false,financeRequest}={}){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[],months=[];
 let page='portfolio',scope='native-history-grant',owner=dto.owner;
 const base={...dto.finance,readonly};
 const transport=async op=>{calls.push(op);if(financeRequest)return financeRequest(op,base);if(op.action==='broker_month_parsed_read'){const parsed=dto.parsed.find(p=>p.raw_id===op.raw_id);assert.ok(parsed);return{...base,broker_month_parsed:parsed}}return base};
 const render=()=>root.render(h(BrokerCredentialsContext.Provider,{value:{scope,owner,request:async()=>({revision:0,references:[{reference:dto.initial.jobs[0].request.credential,state:'stored'}],configured:true}),month:async command=>{months.push(command);if(month)return month(command);return{status:'read',view:command.action==='status'?dto.initial:command.cursor===dto.initial.jobs.at(-1).request.id?dto.middle:dto.oldest}}}},h(Ledger,{key:owner,identity:'Native history fixture',identityOwner:owner,page,transport})));
 const navigate=async next=>{page=next;await act(async()=>render())};
 const change=async(nextOwner)=>{scope='renewed-history-grant';if(nextOwner)owner=nextOwner;await act(async()=>render())};
 try{await act(async()=>{render();await new Promise(r=>setTimeout(r,0))});await run({c,calls,months,navigate,change})}finally{await act(async()=>root.unmount());c.remove()}
}
test('actual Native pages reach oldest immutable Raw/parsed version through one shared normal Ledger instance',async()=>fixture(async({c,calls,months,navigate})=>{
 const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
 assert.equal(node.querySelectorAll('section[aria-label^="单月任务 "]').length,100);
 await input(node,'单月Query ID','900001');await input(node,'单月券商账户','U_SYN_NATIVE_REVIEW');
 await click(node,'查看更早月档');assert.deepEqual(months.at(-1),{action:'history',cursor:dto.initial.jobs.at(-1).request.id,source:dto.initial.source});
 await navigate('settings');assert.equal(c.querySelector('[aria-label="IBKR手动单月归档"]'),node);assert.equal(months.length,2);
 assert.equal(node.querySelector('[aria-label="单月Query ID"]').value,'900001');assert.equal(node.querySelector('[aria-label="单月券商账户"]').value,'U_SYN_NATIVE_REVIEW');
 await navigate('portfolio');await click(node,'查看更早月档');assert.deepEqual(months.at(-1),{action:'history',cursor:dto.middle.jobs.at(-1).request.id,source:dto.middle.source});
 assert.equal(node.querySelectorAll('section[aria-label^="单月任务 "]').length,5);
 for(const raw of dto.oldest.raw)assert.ok(node.textContent.includes(raw.sha256));
 const parsers=[...node.querySelectorAll('[aria-label="单月解析来源"]')];assert.equal(parsers.length,3);
 for(const parser of parsers)await click(parser,'读取已保存解析');
 assert.deepEqual(calls.filter(x=>x.action==='broker_month_parsed_read').map(x=>({raw:x.raw_id,source:x.source})),dto.oldest.raw.map(raw=>({raw:raw.id,source:dto.oldest.source})));
 assert.equal(months.some(x=>['download','resume','cancel'].includes(x.action)),false);
 assert.equal(calls.some(x=>['broker_month_parsed_rebuild','broker_month_trade_archive','file_prepare','file_confirm'].includes(x.action)),false);
 await click(node,'返回最近月档');assert.deepEqual(months.at(-1),{action:'status'});assert.equal(node.querySelectorAll('section[aria-label^="单月任务 "]').length,100);
}));
test('authoritative Ledger draft registry blocks replacing Raw candidates but permits ordinary request input',async()=>fixture(async({c,months})=>{
 const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');await input(node,'单月Query ID','900001');
 const check=node.querySelector('[aria-label="确认月报成交来源解释"]');assert.ok(check);
 await act(async()=>check.click());const older=[...node.querySelectorAll('button')].find(x=>x.textContent==='查看更早月档');assert.equal(older.disabled,true);assert.match(node.textContent,/未决候选或确认草稿/);
 await act(async()=>older.click());assert.equal(months.length,1);assert.equal(check.checked,true);
 await act(async()=>check.click());assert.equal(older.disabled,false);
 const parseCheck=node.querySelector('[aria-label="确认仅重建来源解析"]');await act(async()=>parseCheck.click());assert.equal(older.disabled,true);assert.equal(months.length,1);
 await act(async()=>parseCheck.click());await click(node,'查看更早月档');assert.equal(node.querySelector('[aria-label="单月Query ID"]').value,'900001');
}));
for(const ownerChange of [false,true])test('late history is discarded after '+(ownerChange?'owner lock/switch':'real access scope change')+' without cancellation',async()=>{
 let finish;await fixture(async({c,months,change})=>{
  const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
  const older=[...node.querySelectorAll('button')].find(x=>x.textContent==='查看更早月档');
  await act(async()=>{older.click();await new Promise(r=>setTimeout(r,0))});assert.ok(finish);
  await change(ownerChange?'9'.repeat(32):undefined);await act(async()=>finish({status:'read',view:dto.middle}));
  assert.equal(c.querySelectorAll('section[aria-label^="单月任务 "]').length,0);assert.equal(months.some(x=>x.action==='cancel'),false);
 },{month:command=>command.action==='status'?{status:'read',view:dto.initial}:new Promise(resolve=>{finish=resolve})});
});
test('changed source clears the history page; cold Native source can be freshly read and browsed',async()=>{
 let cold=false;await fixture(async({c,months})=>{
  const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
  await click(node,'查看更早月档');assert.equal(node.querySelectorAll('section[aria-label^="单月任务 "]').length,0);assert.match(node.textContent,/历史页读取未核实/);
  cold=true;await click(node,'读取连接配置');await click(node,'查看更早月档');assert.deepEqual(months.at(-1),{action:'history',cursor:dto.cold_initial.jobs.at(-1).request.id,source:dto.cold_initial.source});
 },{month:command=>({status:'read',view:command.action==='status'?(cold?dto.cold_initial:dto.initial):cold?{...dto.middle,source:dto.cold_initial.source}:dto.cold_oldest})});
});
test('normal read-only Ledger gets no live history permission',async()=>fixture(async({c,months})=>{
 assert.equal(c.querySelector('[aria-label="IBKR手动单月归档"]'),null);assert.equal(months.length,0);
},{readonly:true}));

for(const draft of ['trade-edit','parsed-confirm'])for(const returning of [false,true])test('deferred '+(returning?'recent':'history')+' reply retains newly registered '+draft,async()=>{
 let finish,statusReads=0;
 await fixture(async({c,months})=>{
  const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
  await input(node,'单月Query ID','900001');await input(node,'单月券商账户','U_KEEP_DRAFT');
  if(returning){await click(node,'查看更早月档');await click(node,'查看更早月档')}
  const firstTask=node.querySelector('section[aria-label^="单月任务 "]').getAttribute('aria-label');
  await click(node,returning?'返回最近月档':'查看更早月档');assert.ok(finish);
  const field=node.querySelector(draft==='trade-edit'?'[aria-label="月报UTC偏移分钟"]':'[aria-label="确认仅重建来源解析"]');assert.ok(field);
  if(draft==='trade-edit')await input(node,'月报UTC偏移分钟','480');else await act(async()=>field.click());
  await act(async()=>{finish({status:'read',view:returning?dto.initial:dto.middle});await new Promise(r=>setTimeout(r,0))});
  assert.equal(node.querySelector(draft==='trade-edit'?'[aria-label="月报UTC偏移分钟"]':'[aria-label="确认仅重建来源解析"]')===field,true,'late page must not unmount the current draft form');
  assert.equal(draft==='trade-edit'?field.value:field.checked,draft==='trade-edit'?'480':true);
  assert.equal(node.querySelector('section[aria-label^="单月任务 "]').getAttribute('aria-label'),firstTask);
  assert.equal(node.querySelector('[aria-label="单月Query ID"]').value,'900001');assert.equal(node.querySelector('[aria-label="单月券商账户"]').value,'U_KEEP_DRAFT');
  assert.equal(months.some(x=>['download','resume','cancel'].includes(x.action)),false);
 },{month:command=>{
  if(command.action==='status'){if(++statusReads===1)return{status:'read',view:dto.initial};return new Promise(resolve=>{finish=resolve})}
  if(returning)return{status:'read',view:command.cursor===dto.initial.jobs.at(-1).request.id?dto.middle:dto.oldest};
  return new Promise(resolve=>{finish=resolve});
 }});
});

test('same event batch history read prevents resume and cancel before disabled controls render',async()=>{
 let finish;
 // Provider state is the only mock: a documented generating job with no Raw.
 const initial={...dto.initial,jobs:dto.initial.jobs.map((job,i)=>i?job:{...job,state:'generating',reference:'synthetic-reference',raw_id:null})};
 await fixture(async({c,months})=>{
  const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
  const button=text=>[...node.querySelectorAll('button')].find(x=>x.textContent===text);
  const older=button('查看更早月档'),resume=button('续取这个单月'),cancel=button('取消这个单月');assert.ok(resume&&cancel);
  await act(async()=>{older.click();resume.click();cancel.click();await new Promise(r=>setTimeout(r,0))});
  assert.deepEqual(months.map(x=>x.action),['status','history'],'read-in-flight must guard mutable function entry before React renders');
  assert.equal(resume.disabled,true);assert.equal(cancel.disabled,true);
  await act(async()=>finish({status:'read',view:dto.middle}));
 },{month:command=>command.action==='status'?{status:'read',view:initial}:command.action==='history'?new Promise(resolve=>{finish=resolve}):{status:'read',view:initial}});
});

test('prepared trade source remains an unconfirmed candidate and blocks replacing its Raw page',async()=>{
 const raw=dto.initial.raw[0];
 const file={id:'7'.repeat(32),name:'synthetic unconfirmed month source',raw_sha256:raw.sha256,parser:'ibkr-flex-source-trades-v1',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
 await fixture(async({c,calls,months})=>{
  const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
  await input(node,'月报UTC偏移分钟','480');await input(node,'月报交收日截止时刻','16:00:00');
  await act(async()=>{const e=node.querySelector('[aria-label="月报佣金符号解释"]');e.value='negative';e.dispatchEvent(new window.Event('change',{bubbles:true}))});
  await act(async()=>node.querySelector('[aria-label="确认月报成交来源解释"]').click());
  await click(node,'准备这个月的成交来源');assert.ok(node.textContent.includes(file.name));
  const older=[...node.querySelectorAll('button')].find(x=>x.textContent==='查看更早月档');assert.equal(older.disabled,true,'preparing a source is not confirming it into the ledger');
  await act(async()=>older.click());assert.equal(months.length,1);assert.ok(node.textContent.includes(file.name));
  assert.equal(calls.some(x=>x.action==='file_confirm'),false);
  await input(node,'月报UTC偏移分钟','');await input(node,'月报交收日截止时刻','');
  await act(async()=>{const e=node.querySelector('[aria-label="月报佣金符号解释"]');e.value='';e.dispatchEvent(new window.Event('change',{bubbles:true}))});
  assert.equal(older.disabled,false,'explicitly clearing the local source inputs releases paging without financial writes');
  await click(node,'查看更早月档');assert.equal(months.at(-1).action,'history');assert.equal(calls.some(x=>x.action==='file_confirm'),false);
 },{financeRequest:(op,base)=>op.action==='broker_month_trade_archive'?{...base,file}:base});
});

for(const action of ['resume','cancel'])test('same event batch '+action+' prevents a history read and still permits independent provider cancellation',async()=>{
 let finish;
 const initial={...dto.initial,jobs:dto.initial.jobs.map((job,i)=>i?job:{...job,state:'generating',reference:'synthetic-reference',raw_id:null})};
 await fixture(async({c,months})=>{
  const node=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(node,'读取连接配置');
  const button=text=>[...node.querySelectorAll('button')].find(x=>x.textContent===text);
  await act(async()=>{button(action==='resume'?'续取这个单月':'取消这个单月').click();button('查看更早月档').click();await new Promise(r=>setTimeout(r,0))});
  assert.deepEqual(months.map(x=>x.action),['status',action]);
  if(action==='resume'){await click(node,'取消这个单月');assert.deepEqual(months.map(x=>x.action),['status','resume','cancel'])}
  await act(async()=>finish({status:'read',view:initial}));
 },{month:command=>command.action===action?new Promise(resolve=>{finish=resolve}):{status:'read',view:initial}});
});

test('first normal status and Token references remain readable with an unrelated pending draft and no prior Raw page',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let finish;
 try{
  await act(async()=>root.render(h(JournalDraftSnapshotContext.Provider,{value:{'existing-unconfirmed-source':{dirty:true,uncertain:false}}},h(BrokerMonthSettings,{scope:'first-read',owner:dto.owner,readCredentials:async()=>({revision:0,references:[{reference:dto.initial.jobs[0].request.credential,state:'stored'}],configured:true}),request:()=>new Promise(resolve=>{finish=resolve})}))));
  await click(c,'读取连接配置');await act(async()=>finish({status:'read',view:dto.initial}));
  assert.equal(c.querySelectorAll('section[aria-label^="单月任务 "]').length,100);
  assert.equal(c.querySelector('[aria-label="单月Token引用"]').options.length,2);
 }finally{await act(async()=>root.unmount());c.remove()}
});
