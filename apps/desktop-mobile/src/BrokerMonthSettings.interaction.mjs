import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://monthly-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,StrictMode}=await import('react');const {createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});const {BrokerMonthSettings}=await server.ssrLoadModule('/src/BrokerMonthSettings.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

function failureFixture(owner='1'.repeat(32)){
 const reference={owner,id:'a'.repeat(32),version:1};
 const request={id:'b'.repeat(32),account:'U_SYN_M3',period:'2026-09',query_id:'900001',credential:reference,requested_ms:1};
 const job=(state,failure=null)=>({request,revision:2,state,reference:null,raw_id:null,failure});
 const view=(jobs)=>({source:'f'.repeat(64),jobs,raw:[],has_more:false});
 const credentials=async()=>({revision:1,references:[{reference,state:'stored'}],configured:null});
 return{owner,reference,request,job,view,credentials};
}
async function failureMount(props,body){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{await act(async()=>root.render(h(StrictMode,null,h(BrokerMonthSettings,props))));await body(c,root)}
 finally{await act(async()=>root.unmount());c.remove()}
}
const failureExpectations=[
 ['authentication','认证失败'],['ip_restricted','来源IP受限'],['invalid_query','Query ID无效'],
 ['invalid_reference','Reference无效'],['rate_limited','请求受到限流'],['unavailable','服务暂不可用'],
 ['invalid_response','返回内容未通过校验'],['redirect_refused','重定向已拒绝'],['too_large','原件超出受支持大小'],
 ['credential_echo','返回内容疑似包含凭据'],[null,'失败原因尚未核实']
];
for(const [failure,expected] of failureExpectations)test('monthly persisted failure gives safe reason and next step: '+(failure??'null'),async()=>{
 const f=failureFixture(),commands=[];
 const props={scope:'failure-owner',owner:f.owner,readCredentials:f.credentials,request:async command=>{commands.push(command);return{view:f.view([f.job('failed',failure)]),status:'read'}}};
 await failureMount(props,async c=>{
  await click(c,'读取连接配置');
  const guidance=c.querySelector('[aria-label="单月失败原因与处理建议"]')?.textContent??'';
  assert.ok(guidance.includes(expected),'normal monthly task must expose its safe failure reason');
  assert.match(guidance,/读取单月状态/);assert.match(guidance,/不.*自动重发/);
  await click(c,'读取连接配置');assert.deepEqual(commands.map(x=>x.action),['status','status']);
  assert.ok(!guidance.includes('U_SYN_M3'),'guidance must not repeat the account');
 });
});
test('unknown failure payloads use a safe fallback without reflecting arbitrary values',async()=>{
 const f=failureFixture();let failure;
 const props={scope:'unknown-failure-owner',owner:f.owner,readCredentials:f.credentials,request:async()=>({view:f.view([f.job('failed',failure)]),status:'read'})};
 await failureMount(props,async c=>{
  for(const payload of ['SYNTHETIC_SECRET https://untrusted.invalid/?token=SYNTHETIC_SECRET <script>body</script>','__proto__','constructor',42,{body:'SYNTHETIC_SECRET'}]){
   failure=payload;await click(c,'读取连接配置');
   const guidance=c.querySelector('[aria-label="单月失败原因与处理建议"]')?.textContent??'';
   assert.match(guidance,/失败原因尚未核实/);
   for(const marker of ['SYNTHETIC_SECRET','untrusted.invalid','<script>','__proto__','constructor'])assert.equal(c.textContent.includes(marker),false);
  }
 });
});
test('unknown Send stays uncertain and requires explicit new-attempt consent rather than automatic resend',async()=>{
 const f=failureFixture(),commands=[];
 const props={scope:'send-unknown-owner',owner:f.owner,readCredentials:f.credentials,request:async command=>{commands.push(command);return{view:f.view([f.job('request_unknown','authentication')]),status:'read'}}};
 await failureMount(props,async c=>{
  await click(c,'读取连接配置');await input(c,'单月Token引用','a'.repeat(32)+':1');await input(c,'单月Query ID','900001');await input(c,'单月券商账户','U_SYN_M3');await input(c,'单月月份','2026-09');
  await act(async()=>c.querySelector('[aria-label="确认单月请求"]').click());
  assert.ok(c.textContent.includes('Send结果未知，不自动重发'));
  assert.equal(c.querySelector('[aria-label="单月失败原因与处理建议"]'),null,'a stale failure field must not relabel Unknown as Failed');
  const download=[...c.querySelectorAll('button')].find(x=>x.textContent==='下载这个单月');assert.equal(download.disabled,true);
  await click(c,'读取连接配置');assert.deepEqual(commands.map(x=>x.action),['status','status']);
 });
});
test('unknown Get resumes only the same saved Reference task after a deliberate click',async()=>{
 const f=failureFixture(),commands=[];const saved={...f.job('get_unknown','invalid_reference'),reference:'SYN_SAVED_REFERENCE'};
 const props={scope:'get-unknown-owner',owner:f.owner,readCredentials:f.credentials,request:async command=>{commands.push(command);return{view:f.view([saved]),status:'read'}}};
 await failureMount(props,async c=>{
  await click(c,'读取连接配置');assert.deepEqual(commands.map(x=>x.action),['status']);
  assert.ok(c.textContent.includes('Get结果未知，Reference已保留'));assert.equal(c.querySelector('[aria-label="单月失败原因与处理建议"]'),null);
  await click(c,'续取这个单月');assert.deepEqual(commands.map(x=>x.action),['status','resume']);
  assert.deepEqual(commands[1].request,f.request);assert.equal(commands[1].source,'f'.repeat(64));assert.equal(commands[1].confirmed,true);
 });
});
test('failed invalid Reference retains its record without promising a continuation',async()=>{
 const f=failureFixture(),commands=[];const saved={...f.job('failed','invalid_reference'),reference:'SYN_FAILED_REFERENCE'};
 const props={scope:'failed-reference-owner',owner:f.owner,readCredentials:f.credentials,request:async command=>{commands.push(command);return{view:f.view([saved]),status:'read'}}};
 await failureMount(props,async c=>{
  await click(c,'读取连接配置');
  assert.ok(c.textContent.includes('Reference无效'));
  assert.equal(c.textContent.includes('已保存Reference；续取沿同一任务，不重复Send。'),false,'a Failed Reference must not promise a continuation');
  assert.equal([...c.querySelectorAll('button')].some(b=>b.textContent==='继续读取同一报表'),false);
  assert.equal([...c.querySelectorAll('button')].some(x=>x.textContent==='续取这个单月'),false);
  assert.deepEqual(commands.map(x=>x.action),['status']);
 });
});
test('late failure from a replaced identity cannot overwrite current owner guidance',async()=>{
 const old=failureFixture(),next=failureFixture('2'.repeat(32));let release;
 const props={scope:'old-failure-owner',owner:old.owner,readCredentials:old.credentials,request:()=>new Promise(resolve=>{release=()=>resolve({view:old.view([old.job('failed','ip_restricted')]),status:'read'})})};
 const nextProps={scope:'new-failure-owner',owner:next.owner,readCredentials:next.credentials,request:async()=>({view:next.view([next.job('failed','authentication')]),status:'read'})};
 await failureMount(props,async(c,root)=>{
  await click(c,'读取连接配置');assert.ok(release);
  await act(async()=>root.render(h(StrictMode,null,h(BrokerMonthSettings,nextProps))));
  await click(c,'读取连接配置');assert.ok(c.textContent.includes('认证失败'));
  await act(async()=>{release();await new Promise(r=>setTimeout(r,0))});
  assert.ok(c.textContent.includes('认证失败'));assert.equal(c.textContent.includes('来源IP受限'),false);
 });
});
async function input(c,label,value){const f=c.querySelector(`[aria-label="${label}"]`);assert.ok(f,label);await act(async()=>{const proto=f.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(f,value);f.dispatchEvent(new window.Event(f.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
test('monthly user request can cancel independently of pending download and rejects older late status',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const owner='1'.repeat(32),reference={owner,id:'a'.repeat(32),version:1},source='f'.repeat(64);const commands=[];let release,request;
 const makeView=(state,revision)=>({source,jobs:request?[{request,revision,state,reference:null,raw_id:null,failure:null}]:[],raw:[],has_more:false});
 const props={scope:'current-owner-lease',owner,readCredentials:async()=>({revision:1,references:[{reference,state:'stored'}],configured:null}),request:async command=>{commands.push(command);if(command.action==='download'){request=command.request;return new Promise(resolve=>{release=()=>resolve({view:makeView('requesting',1),status:'BROKER_MONTH_SendOutcomeUnknown'})})}return{view:command.action==='cancel'?makeView('cancelled',2):makeView('prepared',0),status:command.action==='cancel'?'cancelled':'read'}}};
 try{
  await act(async()=>root.render(h(BrokerMonthSettings,props)));await click(c,'读取连接配置');await input(c,'单月Token引用','a'.repeat(32)+':1');await input(c,'单月Query ID','900001');await input(c,'单月券商账户','U_SYN_M3');await input(c,'单月月份','2026-09');
  const confirm=c.querySelector('[aria-label="确认单月请求"]');assert.ok(confirm);await act(async()=>confirm.click());await click(c,'下载这个单月');assert.equal(commands.filter(x=>x.action==='download').length,1);assert.equal(request.query_id,'900001');assert.equal(request.account,'U_SYN_M3');assert.equal(request.period,'2026-09');assert.deepEqual(request.credential,reference);assert.equal(commands.find(x=>x.action==='download').source,source);assert.ok(!JSON.stringify(commands).includes('secret'));
  await click(c,'取消本次单月请求');assert.equal(commands.filter(x=>x.action==='cancel').length,1,'cancel must reach native while download promise remains pending');assert.equal(commands.at(-1).request.id,request.id);assert.match(c.textContent,/已取消后续请求/);
  await act(async()=>{release();await new Promise(r=>setTimeout(r,0))});assert.match(c.textContent,/已取消后续请求/);assert.ok(!c.textContent.includes('下载完成'));
 }finally{release?.();await act(async()=>root.unmount());c.remove()}
});
test('real 64-character archive metadata shape displays downloaded and quarantine without full account disclosure',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const owner='1'.repeat(32),account='U_SYN_M3',credential={owner,id:'a'.repeat(32),version:1};
 const jobs=['downloaded','quarantined'].map((state,index)=>({request:{id:(index?'c':'b').repeat(32),account,period:'2026-09',query_id:'900001',credential,requested_ms:1},revision:3,state,reference:'123456789',raw_id:(index?'d':'e').repeat(64),failure:null}));
 const raw=jobs.map((job,index)=>({id:job.raw_id,account,period:'2026-09',version:index+1,sha256:'a'.repeat(64),downloaded_ms:2,query_id:'900001',format:index?'unclassified':'flex_xml',envelope_accepted:!index,complete_numeric_schema_verified:false,parser_version:null}));
 const props={scope:'archive-owner',owner,readCredentials:async()=>({revision:1,references:[{reference:credential,state:'stored'}],configured:null}),request:async()=>({view:{source:'f'.repeat(64),jobs,raw,has_more:false},status:'read'})};
 try{await act(async()=>root.render(h(BrokerMonthSettings,props)));await click(c,'读取连接配置');assert.match(c.textContent,/月报已下载/);assert.match(c.textContent,/报表账户或月份不匹配，已隔离/);assert.match(c.textContent,/已隔离/);assert.equal(c.textContent.includes("对账成功"),false);assert.ok(!c.textContent.includes(account));assert.ok(!c.textContent.includes('单月状态读取未核实'));}
 finally{await act(async()=>root.unmount());c.remove()}
});
test('monthly archived raw requires explicit time and cost interpretation before original source handoff',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),owner='1'.repeat(32),source='f'.repeat(64),credential={owner,id:'a'.repeat(32),version:1},calls=[],opened=[];
 const job={request:{id:'b'.repeat(32),account:'U_SYN_M3',period:'2026-09',query_id:'900001',credential,requested_ms:1},revision:3,state:'downloaded',reference:'123456789',raw_id:'e'.repeat(64),failure:null};
 const raw={id:job.raw_id,account:job.request.account,period:job.request.period,version:1,sha256:'a'.repeat(64),downloaded_ms:2,query_id:'900001',format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:false,parser_version:null};
 const file={id:'9'.repeat(32),name:'IBKR-2026-09-v1-trades.xml',raw_sha256:raw.sha256,parser:'ibkr-flex-source-trades-v1',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[{}]}};
 const props={scope:'original-source',owner,readCredentials:async()=>({revision:1,references:[{reference:credential,state:'stored'}],configured:null}),request:async()=>({view:{source,jobs:[job],raw:[raw],has_more:false},status:'read'}),reviewTrades:async(...args)=>{calls.push(args);return file},onOpenSource:f=>opened.push(f)};
 try{
  await act(async()=>root.render(h(StrictMode,null,h(BrokerMonthSettings,props))));await click(c,'读取连接配置');const offset=c.querySelector('[aria-label="月报UTC偏移分钟"]');assert.ok(offset,'existing archived Raw must expose its declared interpretation');assert.equal(offset.value,'','UTC must not be silently selected');const prepare=[...c.querySelectorAll('button')].find(b=>b.textContent==='准备这个月的成交来源');assert.ok(prepare);assert.equal(prepare.disabled,true);assert.equal(calls.length,0);
  await input(c,'月报UTC偏移分钟','-240');await input(c,'月报交收日截止时刻','16:00:00');await input(c,'月报佣金符号解释','negative');await act(async()=>c.querySelector('[aria-label="确认月报成交来源解释"]').click());await click(c,'准备这个月的成交来源');assert.deepEqual(calls,[[raw.id,source,{offset_minutes:-240,settlement_clock:'16:00:00',negative_commission:true},true]]);assert.equal(opened.length,0,'candidate preparation does not navigate or confirm a trade');assert.match(c.textContent,/成交来源已准备/);assert.match(c.textContent,/仍须本人映射和明确确认/);await click(c,'在原导入流程审阅');assert.deepEqual(opened,[file]);assert.ok(!c.textContent.includes('财务确认成功'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('monthly source preparation clears on scope change and late private reply stays out of the new scope',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),owner='1'.repeat(32),credential={owner,id:'a'.repeat(32),version:1};let resolve;
 const job={request:{id:'b'.repeat(32),account:'U_SYN_M3',period:'2026-09',query_id:'900001',credential,requested_ms:1},revision:3,state:'downloaded',reference:'123456789',raw_id:'e'.repeat(64),failure:null};const raw={id:job.raw_id,account:job.request.account,period:job.request.period,version:1,sha256:'a'.repeat(64),downloaded_ms:2,query_id:'900001',format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:false,parser_version:null};
 const file={id:'9'.repeat(32),name:'OLD-PRIVATE-SOURCE.xml',raw_sha256:raw.sha256,parser:'ibkr-flex-source-trades-v1',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[{}]}};
 const props={scope:'old-source',owner,readCredentials:async()=>({revision:1,references:[{reference:credential,state:'stored'}],configured:null}),request:async()=>({view:{source:'f'.repeat(64),jobs:[job],raw:[raw],has_more:false},status:'read'}),reviewTrades:async()=>new Promise(r=>resolve=r)};
 try{await act(async()=>root.render(h(StrictMode,null,h(BrokerMonthSettings,props))));await click(c,'读取连接配置');await input(c,'月报UTC偏移分钟','-240');await input(c,'月报交收日截止时刻','16:00:00');await input(c,'月报佣金符号解释','negative');await act(async()=>c.querySelector('[aria-label="确认月报成交来源解释"]').click());await click(c,'准备这个月的成交来源');assert.ok(resolve);
  await act(async()=>root.render(h(StrictMode,null,h(BrokerMonthSettings,{...props,scope:'new-source'}))));assert.equal(c.querySelector('[aria-label="月报UTC偏移分钟"]'),null);await act(async()=>resolve(file));assert.ok(!c.textContent.includes(file.name));assert.ok(!c.textContent.includes('成交来源已准备'));assert.equal(c.querySelector('[aria-label="月报UTC偏移分钟"]'),null);
 }finally{resolve?.(file);await act(async()=>root.unmount());c.remove()}
});
