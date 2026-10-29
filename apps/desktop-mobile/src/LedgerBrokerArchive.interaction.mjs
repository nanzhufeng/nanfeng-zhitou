import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://synthetic-ledger-month.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');
const {BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

const owner='1'.repeat(32),source='c'.repeat(64);
const account={id:'2'.repeat(32),currency:'USD',label:'Synthetic local account',opening:'1000',opening_ms:1,evidence:'isolated component fixture'};
const raw={id:'a'.repeat(64),sha256:'b'.repeat(64),account:'U_SYN_M3',period:'2026-09',version:2,downloaded_ms:1789000000000,query_id:'123',format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:false,parser_version:'ibkr-flex-standard-source-v1',source_changed:true};
const reference={owner,id:'3'.repeat(32),version:1};
const request={id:'4'.repeat(32),account:raw.account,period:raw.period,query_id:'123',credential:reference,requested_ms:1788990000000};
const view={source,jobs:[{request,revision:2,state:'downloaded',reference:'synthetic-reference',raw_id:raw.id,failure:null}],raw:[raw],has_more:true};
const parsed={raw_id:raw.id,raw_sha256:raw.sha256,parser_version:'ibkr-flex-standard-source-v1|synthetic',parsed_sha256:'e'.repeat(64),source:{broker:'ibkr',account:raw.account,period:raw.period,raw_sha256:raw.sha256,parser_version:'ibkr-flex-standard-source-v1',complete_numeric_schema_verified:false,trades:[],positions:[],cash_flows:[],dividends:[],fees:[],interest:[],corporate_actions:[],nav_snapshots:[]}};
async function click(c,text){const b=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
async function input(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
async function fixture(run,{readonly=false,month,extra}={}){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const calls=[],brokerCalls=[],monthCalls=[];
 const base={readonly,unlocked:true,location:'synthetic-vault',accounts:[account],securities:[],files:[],receipt:null,snapshot:null};
 const transport=async op=>{calls.push(op);if(extra){const r=await extra(op,base);if(r)return r}if(op.action==='read')return{...base,snapshot:{account,securities:[],as_of_ms:1,trade_sources:{},reversible_cash_ids:[],reversible_trade_ids:[],cash_events:[],trades:[],view:{cash:'1000',cash_fact_balance:'1000',positions:[]}}};if(op.action==='summary_scope_view')return{...base,summary_scope_inventory:{cash:[account],groups:[],scopes:[]}};if(op.action==='broker_month_parsed_read'||op.action==='broker_month_parsed_rebuild')return{...base,broker_month_parsed:parsed};return base;};
 let page='portfolio',scope='synthetic-owner-grant',currentOwner=owner;
 const credentials=()=>({scope,owner:currentOwner,request:async command=>{brokerCalls.push(command);return{revision:0,references:[{reference:{...reference,owner:currentOwner},state:'stored'}],configured:true}},month:async command=>{monthCalls.push(command);return month?month(command):{status:'read',view}}});
 const render=()=>root.render(h(BrokerCredentialsContext.Provider,{value:credentials()},h(Ledger,{key:currentOwner,identity:'synthetic-identity',identityOwner:currentOwner,page,transport,onNavigate:next=>{page=next;render()}})));
 const navigate=async next=>{page=next;await act(async()=>render())};
 const switchScope=async next=>{scope=next;await act(async()=>render())};
 const switchOwner=async next=>{currentOwner=next;scope='synthetic-other-owner-grant';await act(async()=>{render();await new Promise(r=>setTimeout(r,0))})};
 try{await act(async()=>{render();await new Promise(r=>setTimeout(r,0))});await run({c,calls,brokerCalls,monthCalls,navigate,switchScope,switchOwner});}finally{await act(async()=>root.unmount());c.remove()}
}

test('normal Ledger asset entry groups monthly Flex with PDF without exposing Token management',async()=>fixture(async({c,calls,brokerCalls,monthCalls})=>{
 const archive=c.querySelector('[aria-label="IBKR数据归档"]');assert.ok(archive,'normal asset Ledger must provide the shared IBKR archive entry');
 assert.ok(archive.querySelector('[aria-label="IBKR手动单月归档"]'));assert.ok(archive.querySelector('[aria-label="IBKR官方PDF手动归档"]'));
 assert.equal(archive.querySelector('[aria-label="IBKR Token"]'),null);
 assert.match(archive.textContent,/券商账户.*本地账户.*不.*自动/);
 await click(archive,'读取连接配置');
 assert.deepEqual(monthCalls,[{action:'status'}]);assert.deepEqual(brokerCalls,[{action:'status',reference:null}]);
 assert.match(archive.textContent,/最近100项任务/);assert.match(archive.textContent,/原件已改版/);assert.match(archive.textContent,new RegExp(raw.sha256));
 assert.equal(calls.some(x=>['file_confirm','broker_month_trade_archive','broker_month_parsed_rebuild'].includes(x.action)),false);
}));

test('normal shared archive continues older monthly history while preserving request inputs',async()=>fixture(async({c,monthCalls})=>{
 await click(c,'读取连接配置');
 await input(c,'单月Query ID','900001');await input(c,'单月券商账户','U_SYN_M3');
 await click(c,'查看更早月档');
 assert.deepEqual(monthCalls.at(-1),{action:'history',cursor:request.id,source});
 assert.equal(c.querySelector('[aria-label="单月Query ID"]').value,'900001');
 assert.equal(c.querySelector('[aria-label="单月券商账户"]').value,'U_SYN_M3');
}));

test('settings/assets retain one normal monthly instance, source, parsed reply and manual inputs without extra requests',async()=>fixture(async({c,navigate,monthCalls,brokerCalls})=>{
 await navigate('settings');const monthly=c.querySelector('[aria-label="IBKR手动单月归档"]');
 assert.equal(c.querySelectorAll('[aria-label="IBKR手动单月归档"]').length,1);const manager=c.querySelector('[aria-label="IBKR Token 安全设置"]');assert.ok(manager);
 await click(monthly,'读取连接配置');await click(monthly,'读取已保存解析');await input(monthly,'单月Query ID','321');
 const before=monthly.querySelector('[aria-label="月档来源与解析版本"]').textContent;
 await navigate('portfolio');assert.equal(c.querySelector('[aria-label="IBKR手动单月归档"]'),monthly);
 assert.equal(monthly.closest('.workspace-domain-panel').hidden,false);
 assert.equal(manager.closest('.workspace-domain-panel').hidden,true,'Token manager stays in hidden settings panel');
 assert.equal(monthly.querySelector('[aria-label="单月Query ID"]').value,'321');assert.equal(monthly.querySelector('[aria-label="月档来源与解析版本"]').textContent,before);
 await navigate('settings');assert.equal(c.querySelector('[aria-label="IBKR手动单月归档"]'),monthly);
 assert.equal(c.querySelectorAll('[aria-label="IBKR手动单月归档"]').length,1);assert.deepEqual(monthCalls,[{action:'status'}]);assert.deepEqual(brokerCalls,[{action:'status',reference:null}]);
}));

test('explicit resume stays on the original request during route changes; only a real scope change cancels and rejects its late reply',async()=>{
 let finish;const generating={...view,jobs:[{...view.jobs[0],state:'generating',raw_id:null}],raw:[]};
 await fixture(async({c,navigate,switchScope,monthCalls})=>{
  const monthly=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(monthly,'读取连接配置');
  const resume=[...monthly.querySelectorAll('button')].find(x=>x.textContent==='续取这个单月');await act(async()=>{resume.click();await new Promise(r=>setTimeout(r,0))});assert.ok(finish);
  assert.deepEqual(monthCalls[1],{action:'resume',request,source,confirmed:true});
  await navigate('settings');await navigate('portfolio');assert.equal(c.querySelector('[aria-label="IBKR手动单月归档"]'),monthly);
  assert.deepEqual(monthCalls.map(x=>x.action),['status','resume']);assert.ok([...monthly.querySelectorAll('button')].some(x=>x.textContent==='取消本次单月请求'));
  await switchScope('synthetic-renewed-grant');assert.deepEqual(monthCalls.map(x=>x.action),['status','resume','cancel']);assert.deepEqual(monthCalls[2],{action:'cancel',request,source,confirmed:true});
  await act(async()=>finish({status:'read',view}));assert.equal(monthly.querySelector('[aria-label="月档来源与解析版本"]'),null);assert.ok(!monthly.textContent.includes(raw.sha256));
 },{month:command=>command.action==='status'?{status:'read',view:generating}:command.action==='resume'?new Promise(resolve=>{finish=resolve}):{status:'cancelled',view:generating}});
});

test('a late status from the prior owner does not populate the new normal Ledger archive',async()=>{
 let finish;
 await fixture(async({c,switchOwner})=>{
  const old=c.querySelector('[aria-label="IBKR手动单月归档"]');const button=[...old.querySelectorAll('button')].find(x=>x.textContent==='读取连接配置');
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,0))});assert.ok(finish);
  await switchOwner('9'.repeat(32));const next=c.querySelector('[aria-label="IBKR手动单月归档"]');assert.notEqual(next,old);
  await act(async()=>finish({status:'read',view}));assert.equal(next.querySelector('[aria-label="月档来源与解析版本"]'),null);assert.ok(!next.textContent.includes(raw.sha256));
 },{month:()=>new Promise(resolve=>{finish=resolve})});
});

test('read-only recovery keeps the existing PDF viewer but gains no monthly download, rebuild, candidate or Token controls',async()=>fixture(async({c,monthCalls,brokerCalls,calls})=>{
 const archive=c.querySelector('[aria-label="IBKR数据归档"]');assert.ok(archive);assert.ok(archive.querySelector('[aria-label="IBKR官方PDF手动归档"]'));
 assert.equal(c.querySelector('[aria-label="IBKR手动单月归档"]'),null);assert.equal(c.querySelector('[aria-label="IBKR Token"]'),null);
 assert.deepEqual(monthCalls,[]);assert.deepEqual(brokerCalls,[]);assert.equal(calls.some(x=>String(x.action).startsWith('broker_month')),false);
 },{readonly:true}));

test('normal asset adapter forwards exact Raw/source to read, rebuild and candidate; source opens in the original FileFlow without auto-confirm',async()=>{
 const file={id:'6'.repeat(32),name:'Synthetic IBKR-2026-09-v2-trades.xml',raw_sha256:raw.sha256,parser:'ibkr-flex-source-trades-v1',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[{}]}};
 await fixture(async({c,calls})=>{
  const monthly=c.querySelector('[aria-label="IBKR手动单月归档"]');await click(monthly,'读取连接配置');await click(monthly,'读取已保存解析');
  assert.deepEqual(calls.find(x=>x.action==='broker_month_parsed_read'),{action:'broker_month_parsed_read',raw_id:raw.id,source});
  await act(async()=>monthly.querySelector('[aria-label="确认仅重建来源解析"]').click());await click(monthly,'从原件重建解析');
  assert.deepEqual(calls.find(x=>x.action==='broker_month_parsed_rebuild'),{action:'broker_month_parsed_rebuild',raw_id:raw.id,source,confirmed:true});
  await input(monthly,'月报UTC偏移分钟','-240');await input(monthly,'月报交收日截止时刻','16:00:00');await input(monthly,'月报佣金符号解释','negative');
  await act(async()=>monthly.querySelector('[aria-label="确认月报成交来源解释"]').click());await click(monthly,'准备这个月的成交来源');
  assert.deepEqual(calls.find(x=>x.action==='broker_month_trade_archive'),{action:'broker_month_trade_archive',raw_id:raw.id,source,policy:{offset_minutes:-240,settlement_clock:'16:00:00',negative_commission:true},confirmed:true});
  await click(monthly,'在原导入流程审阅');const flow=c.querySelector('[aria-label="文件导入与对账"]');assert.ok(flow);assert.equal(flow.closest('.workspace-domain-panel').hidden,false);assert.match(flow.textContent,new RegExp(file.name));
  assert.ok(calls.some(x=>x.action==='file_receipt'&&x.file_id===file.id));assert.equal(calls.some(x=>['file_prepare','file_confirm'].includes(x.action)),false,'opening a candidate cannot bypass the original preview and confirmation');
 },{extra:async(op,base)=>{if(op.action==='broker_month_trade_archive'){base.files=[file];return{...base,file}}if(op.action==='file_receipt')return{...base,file_receipt:null,cash_reports:[]}}});
});
