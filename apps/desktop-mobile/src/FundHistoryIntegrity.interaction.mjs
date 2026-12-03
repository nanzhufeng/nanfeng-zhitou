import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Local synthetic IPC fault injection only; no Native session or real account data.
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
const report={result:{unknown:{reason:'projection_not_ready'}},input_fingerprint:'synthetic-fingerprint'};
const row=id=>({account_reference:'account',account_label:'本地合成账户',account_legacy_unverified:false,file:{id,profile_id:'profile',name:id+'.json',raw:[123,125],raw_sha256:'a'.repeat(64),received_ms:170,parsed:null,issues:[]},receipt:null,current:null,valuation:null});
const view=files=>({accounts:[],platforms:[],files,next_cursor:null});
async function mount(request){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);await act(async()=>root.render(h(FundPanel,{readonly:false,request})));return {c,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
for(const fault of ['foreign-file','missing-time','malformed-result','missing-receipt'])test(`uncertain fund confirmation rejects ${fault} and preserves exact preview until a valid receipt`,async()=>{
 const source=row('source');let mode=fault,writes=0,submitted=false;
 const request=async q=>{
  if(q.action==='fund_view')return {fund_view:view([source])};
  if(q.action==='fund_prepare')return {fund_preview:{token:'token',file:source.file}};
  if(q.action==='fund_confirm'){writes++;submitted=true;throw Error('lost reply')}
  if(q.action==='fund_file_by_id'){
   assert.equal(submitted,true);assert.equal(q.file_id,source.file.id);
   const receipt={file_id:mode==='foreign-file'?'other-file':source.file.id,confirmed_ms:180,report};
   if(mode==='missing-time')delete receipt.confirmed_ms;
   if(mode==='malformed-result')receipt.report={...report,result:{difference:{shares:'false',nav:false,nav_date:false}}};
   const item={...source,receipt};if(mode==='missing-receipt')delete item.receipt;
   return {fund_lookup:{complete:true,item}};
  }
  throw Error(q.action);
 };
 const {c,close}=await mount(request);try{
  await click(c,'预览此基金声明');await act(async()=>c.querySelector('[aria-label="基金声明确认预览"] input').click());await click(c,'明确确认基金声明');
  await click(c,'核对本次基金资料写入');assert.ok(c.querySelector('[role="alert"]'),'invalid receipt must leave the write unresolved');
  assert.ok(c.querySelector('[aria-label="基金声明确认预览"]'),'exact original preview survives');
  assert.equal([...c.querySelectorAll('button')].find(e=>e.textContent==='明确确认基金声明').disabled,true);
  mode='valid';await click(c,'核对本次基金资料写入');assert.equal(c.querySelector('[role="alert"]'),null);assert.equal(c.querySelector('[aria-label="基金声明确认预览"]'),null);assert.equal(writes,1);
 }finally{await close()}
});
for(const fault of ['duplicate-page','overlapping-page','missing-receipt'])test(`fund history ${fault} keeps last valid page and permits a read-only retry`,async()=>{
 const first=row('first'),older=row('older');let mode=fault;const calls=[];
 const request=async q=>{calls.push(q.action);if(q.action==='fund_view')return {fund_view:{...view([first]),next_cursor:'cursor-first'}};
  if(q.action==='fund_history_page'){
   const item={...older};if(mode==='missing-receipt')delete item.receipt;
   return {fund_view:view(mode==='duplicate-page'?[item,item]:mode==='overlapping-page'?[first,item]:[item])};
  }throw Error(q.action)};
 const {c,close}=await mount(request);try{
  await click(c,'读取更早基金资料');assert.ok(c.querySelector('[aria-label="基金资料 first"]'),'failed page must preserve current source');
  assert.equal(c.querySelector('[aria-label="基金资料 older"]'),null);assert.match(c.textContent,/历史页读取失败/);
  mode='valid';await click(c,'读取更早基金资料');assert.ok(c.querySelector('[aria-label="基金资料 older"]'));assert.equal(c.querySelector('[aria-label="基金资料 first"]'),null);
  assert.deepEqual(calls,['fund_view','fund_history_page','fund_history_page']);
 }finally{await close()}
});
test('a missing normal fund view reports the failed reread and retains its valid source',async()=>{
 let missing=false;
 const request=async q=>{assert.equal(q.action,'fund_view');return missing?{}:{fund_view:view([row('retained')])}};
 const {c,close}=await mount(request);try{
  missing=true;await click(c,'读取基金平台与资料历史');
  assert.ok(c.querySelector('[aria-label="基金资料 retained"]'));
  assert.match(c.textContent,/未完整返回/);
  missing=false;await click(c,'读取基金平台与资料历史');
  assert.doesNotMatch(c.textContent,/未完整返回/);
 }finally{await close()}
});
