import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync,writeFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','navigator','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node','File'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {BrokerPdfArchive,previousPdfMonth}=await server.ssrLoadModule('/src/BrokerPdfArchive.tsx');
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const native=JSON.parse(readFileSync(process.env.NANFENG_PDF_NATIVE_FIXTURE,'utf8'));
assert.equal(native.syntheticOnly,true);assert.equal(native.actualAppOrServerIdentityGranted,false);
const copy=v=>structuredClone(v),emptyView={...copy(native.view),archives:[],pdf_matched_archived:false,completeness:'neither'};
async function fixture(component,work){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.textContent)===label);assert.ok(b,'normal button exists');assert.equal(b.disabled,false,'normal button enabled');b.click();await new Promise(r=>setTimeout(r,0))});
 const input=(label,value)=>act(async()=>{const e=host.querySelector('[aria-label="'+label+'"]');assert.ok(e);const descriptor=Object.getOwnPropertyDescriptor(e instanceof window.HTMLSelectElement?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value');descriptor.set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}));e.dispatchEvent(new window.Event('change',{bubbles:true}));});
 try{await act(async()=>{root.render(component);await new Promise(r=>setTimeout(r,0))});await work({host,root,click,input});}finally{await act(async()=>root.unmount());host.remove();}
}
test('PDF month defaults use the rendered component with fixed clocks and literal local-month expectations',async()=>{
 const RealDate=globalThis.Date,originalTimezone=process.env.TZ;
 const cases=[['Asia/Shanghai','2026-03-01T00:30:00+08:00','2026-02'],['UTC','2026-02-28T16:30:00Z','2026-01'],['Asia/Shanghai','2026-01-01T00:30:00+08:00','2025-12']];
 try{
  for(const [timezone,instant,expected] of cases){
   process.env.TZ=timezone;assert.equal(new Intl.DateTimeFormat().resolvedOptions().timeZone,timezone);
   globalThis.Date=class extends RealDate{constructor(...args){super(...(args.length?args:[instant]))}static now(){return RealDate.now()}};
   await fixture(h(BrokerPdfArchive,{scope:'month-'+instant,accounts:[],request:async()=>{throw Error('clock-only fixture must not request finance')}}),async({host})=>{
    const field=host.querySelector('[aria-label="PDF月份"]');assert.equal(field.value,expected);assert.equal(field.max,expected);
   });
  }
 }finally{globalThis.Date=RealDate;if(originalTimezone===undefined)delete process.env.TZ;else process.env.TZ=originalTimezone;}
});

test('PDF scope replacement clears private account inputs and rejects a late archive response',async()=>{
 let finish;const request=op=>{assert.equal(op.action,'broker_pdf_view');return new Promise(resolve=>{finish=resolve})};
 await fixture(h(BrokerPdfArchive,{scope:'old-private-scope',accounts:native.initial.accounts,request}),async({host,root,input,click})=>{
  await input('PDF本地账户',native.archive1.account);await input('PDF券商账户','U1234567');await input('PDF月份','2026-09');await click('读取本月PDF与双源档案');assert.equal(typeof finish,'function');
  await act(async()=>root.render(h(BrokerPdfArchive,{scope:'new-private-scope',accounts:[],request:async()=>{throw Error('new scope must not reuse the prior request')}})));
  await act(async()=>finish({broker_pdf_view:copy(native.view)}));
  assert.equal(host.querySelector('[aria-label="PDF券商账户"]').value,'');assert.equal(host.querySelector('[aria-label="PDF本地账户"]').value,'');
  assert.equal(host.querySelector('[aria-label="PDF月度档案"]'),null);assert.equal(host.querySelector('[role="dialog"]'),null);assert.ok(!host.textContent.includes(native.archive1.name));
 });
});

test('original PDF controls consume complete Native records: Android selection, cancel, confirmation, unknown reply, readonly and exact page invoke',async()=>{
 Object.defineProperty(window.navigator,'userAgent',{configurable:true,value:'Android isolated DOM bridge fixture'});
 globalThis.isTauri=true;
 const calls=[],files=[],pages=[];let saved=false,dropReply=false;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{if(command==='financial_file_action'){files.push(args.request);return args.request.action==='choose'?{status:'staged'}:{status:'ready',candidateId:'synthetic-pdf',name:'synthetic.pdf',raw:copy(native.raw)}}if(command==='financial_pdf_page'){pages.push(args.request);return{pngBase64:'iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB',width:1,height:1,pages:1,page:0}}throw Error('unexpected platform command')}};
 const request=async op=>{calls.push(copy(op));switch(op.action){case 'broker_pdf_view':return{broker_pdf_view:saved?copy(native.view):copy(emptyView)};case 'broker_pdf_inspect':assert.deepEqual(op.raw,native.raw);return{broker_pdf_preview:copy(native.preview)};case 'broker_pdf_archive':assert.equal(op.confirmed,true);assert.equal(op.sha256,native.archive1.sha256);saved=true;if(dropReply)throw Error('synthetic dropped reply');return{broker_pdf_archive:copy(native.archive1),broker_pdf_view:copy(native.view)};case 'broker_pdf_read':assert.equal(op.id,native.archive1.id);return copy(native.read);default:throw Error('unexpected PDF operation')} };
 await fixture(h(BrokerPdfArchive,{scope:'native-fixture',accounts:native.initial.accounts,request}),async({host,root,click,input})=>{
  assert.equal(host.querySelector('[aria-label="PDF月份"]').value,previousPdfMonth());
  await input('PDF本地账户',native.archive1.account);await input('PDF券商账户','U1234567');await input('PDF月份','2026-09');
  await click('选择官方Activity PDF');assert.equal(calls.length,0);assert.match(host.textContent,/重新验证系统资产访问/);
  await click('读取已选官方Activity PDF');await click('识别PDF账户与月份');assert.equal(saved,false);assert.match(host.textContent,/模板、账户与月份匹配/);
  await click('取消PDF归档预览');assert.equal(saved,false);assert.equal(calls.filter(c=>c.action==='broker_pdf_archive').length,0);
  await click('读取已选官方Activity PDF');await click('识别PDF账户与月份');await act(async()=>host.querySelector('[aria-label="确认PDF归档"]').click());await click('确认加密归档PDF');assert.equal(calls.filter(c=>c.action==='broker_pdf_archive').length,1);
  assert.match(host.textContent,/原件改版，旧版保留/);await click('打开PDF原件 1');assert.deepEqual(pages,[{id:native.archive1.id,page:0}]);assert.match(host.querySelector('[role="dialog"]').textContent,/原页 1\/1/);await click('关闭PDF查看');
  saved=false;dropReply=true;await click('读取已选官方Activity PDF');await click('识别PDF账户与月份');await act(async()=>host.querySelector('[aria-label="确认PDF归档"]').click());await click('确认加密归档PDF');assert.match(host.textContent,/保存状态待核对/);const count=calls.filter(c=>c.action==='broker_pdf_archive').length;await click('核对档案保存状态');assert.equal(calls.filter(c=>c.action==='broker_pdf_archive').length,count);assert.match(host.textContent,/未重复保存/);
  await act(async()=>root.render(h(BrokerPdfArchive,{scope:'readonly-fixture',accounts:native.initial.accounts,readonly:true,request})));await input('PDF本地账户',native.archive1.account);await input('PDF券商账户','U1234567');await input('PDF月份','2026-09');await click('读取本月PDF与双源档案');assert.equal([...host.querySelectorAll('button')].some(b=>b.textContent==='选择官方Activity PDF'),false);await click('打开PDF原件 1');assert.equal(pages.length,2);
 });
 assert.deepEqual(files.slice(0,2),[{action:'choose',kind:'broker_pdf'},{action:'read',kind:'broker_pdf'}]);delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;
});
test('original Ledger opens PDF archive through settings and the normal asset More menu without an independent shell',async()=>{
 const base=native.initial,calls=[];const transport=async operation=>{calls.push(operation.action);return operation.action==='broker_pdf_view'?{...base,broker_pdf_view:copy(native.view)}:operation.action==='read'?{...base,snapshot:copy(base.receipt.result)}:base};
 for(const page of ['settings','portfolio'])await fixture(h(Ledger,{identity:'native-fixture',identityOwner:'2'.repeat(32),page,transport}),async({host,input,click})=>{
  if(page==='portfolio'){
   await click('更多');
   const entry=[...host.querySelectorAll('button')].find(b=>b.getAttribute('aria-label')==='IBKR 数据归档 · Flex 与官方 PDF');assert.ok(entry,'normal More archive entry exists');await act(async()=>entry.click());
  }
  const panel=host.querySelector('[aria-label="IBKR官方PDF手动归档"]');if(!panel&&process.env.NANFENG_PDF_UI_DIAG)writeFileSync(process.env.NANFENG_PDF_UI_DIAG,JSON.stringify({page,calls,buttons:[...host.querySelectorAll('button')].map(b=>b.textContent),messages:[...host.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent)}),{flag:'wx'});assert.ok(panel,'existing Ledger page contains original PDF component');assert.equal(panel.closest('[hidden]')===null,true,'PDF archive is visible after normal navigation');panel.open=true;
  await input('PDF本地账户',native.archive1.account);await input('PDF券商账户','U1234567');await input('PDF月份','2026-09');await click('读取本月PDF与双源档案');assert.match(panel.textContent,/仅匹配PDF已归档/);assert.match(panel.textContent,/未执行入账|正式提交均须沿原流程另查/);
 });
});

test('the archive uses the visible broker account when the local investment ledger has no accounts',async()=>{
 const archiveAccount='a'.repeat(32),broker='U1234567',calls=[];
 const request=async operation=>{calls.push(operation);return{broker_pdf_view:{...emptyView,source:native.view.source}}};
 await fixture(h(BrokerPdfArchive,{scope:'broker-source',accounts:[],brokerAccount:{id:archiveAccount,broker},request}),async({host,click})=>{
  assert.match(host.textContent,/盈透账户.*4567/);
  assert.equal(host.querySelector('[aria-label="PDF本地账户"]'),null);
  await click('读取本月PDF与双源档案');
  assert.deepEqual(calls,[{action:'broker_pdf_view',account:archiveAccount,broker_account:broker,period:previousPdfMonth()}]);
  const readDaily=[...host.querySelectorAll('[aria-label="券商每日来源档案"] button')].find(button=>button.textContent==='读取每日来源档案');
  assert.equal(readDaily?.disabled,false);
 });
});

test('the Ledger retains the verified broker account after a read receipt omits its opening display',async()=>{
 const archiveAccount='a'.repeat(32),broker='U1234567';
 const base={...native.initial,accounts:[],snapshot:null};
 const finance={...base,broker_display_bootstrap:{archive_account:archiveAccount,raw:{account:broker},data:null}};
 const transport=async op=>{
  assert.equal(op.action,'broker_pdf_view');
  assert.equal(op.account,archiveAccount);
  return {...base,broker_pdf_view:emptyView};
 };
 const props={identity:'native-fixture',identityOwner:'2'.repeat(32),page:'settings',transport};
 await fixture(h(Ledger,{...props,initialFinance:finance}),async({host,root,click,input})=>{
  const panel=host.querySelector('[aria-label="IBKR官方PDF手动归档"]');
  assert.match(panel.textContent,/盈透账户.*4567/);
  panel.open=true;
  await input('PDF月份','2026-09');
  await click('读取本月PDF与双源档案');
  await act(async()=>root.render(h(Ledger,{...props,initialFinance:base})));
  assert.match(panel.textContent,/盈透账户.*4567/);
  assert.match(panel.textContent,/尚无已匹配的双源档案/);
  assert.equal(panel.querySelector('[aria-label="PDF月份"]').value,'2026-09');
 });
});

test('the archive recovers the broker account when opened after returning from Android file selection',async()=>{
 const archiveAccount='a'.repeat(32),broker='U1234567';
 const base={...native.initial,accounts:[],snapshot:null};
 const operations=[];
 const transport=async op=>{
  if(op.action==='accounts'||op.action==='broker_pdf_view')operations.push(op.action);
  if(op.action==='accounts')return {...base,broker_archive_account:{id:archiveAccount,broker}};
  if(op.action==='broker_pdf_view'&&op.account===archiveAccount)return {...base,broker_pdf_view:emptyView};
  throw Error('unexpected operation');
 };
 await fixture(h(Ledger,{identity:'native-fixture',identityOwner:'2'.repeat(32),page:'settings',transport,initialFinance:base}),async({host,click,input})=>{
  const panel=host.querySelector('[aria-label="IBKR官方PDF手动归档"]');
  assert.deepEqual(operations,[]);
  await act(async()=>{panel.open=true;await new Promise(r=>setTimeout(r,0));});
  assert.match(panel.textContent,/盈透账户.*4567/);
  await input('PDF月份','2026-09');
  await click('读取本月PDF与双源档案');
  assert.deepEqual(operations,['accounts','broker_pdf_view']);
  assert.match(panel.textContent,/尚无已匹配的双源档案/);
 });
});
