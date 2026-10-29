import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFileSync} from 'node:fs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
const report={result:{unknown:{reason:'projection_not_ready'}},input_fingerprint:'fixture-fp'};
const row=id=>({account_reference:'account',account_label:'合成账户',account_legacy_unverified:false,
 file:{id,profile_id:'profile',name:id+'.json',raw:[123,125],raw_sha256:'a'.repeat(64),received_ms:170,parsed:null,issues:[]},receipt:null,current:null,valuation:null});
const latest={accounts:[],platforms:[],files:Array.from({length:30},(_,i)=>row('new-'+i)),next_cursor:'new-29'};
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
async function mount(request){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);await act(async()=>root.render(h(FundPanel,{readonly:false,request})));return {c,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
test('normal fund panel reaches older sources with bounded page controls',async()=>{
 const old=row('old-source');let prepared=false,bad=false;
 const middle={...latest,files:Array.from({length:30},(_,i)=>row('middle-'+i)),next_cursor:'middle-29'};
 const last={...latest,files:[old,...Array.from({length:4},(_,i)=>row('old-'+i))],next_cursor:null};
 const request=async q=>{if(q.action==='fund_view')return {fund_view:latest};
  if(q.action==='fund_history_page'){return {fund_view:bad?{...middle,next_cursor:q.before}:q.before===null?latest:q.before==='new-29'?middle:last}}
  if(q.action==='fund_prepare'){assert.equal(q.file_id,old.file.id);prepared=true;return {fund_preview:{token:'preview',file:old.file}}}
  throw Error(q.action)};
 const {c,close}=await mount(request);try{
  assert.ok(c.textContent.includes('还有更早资料'));await click(c,'读取更早基金资料');assert.ok(c.querySelector('[aria-label="基金资料 middle-0"]'));
  bad=true;await click(c,'读取更早基金资料');assert.ok(c.querySelector('[aria-label="基金资料 middle-0"]'),'bad cursor preserves page');
  bad=false;await click(c,'读取更早基金资料');assert.ok(c.querySelector('[aria-label="基金资料 old-source"]'));
  await click(c,'返回较新基金资料');assert.ok(c.querySelector('[aria-label="基金资料 middle-0"]'));await click(c,'返回较新基金资料');assert.ok(c.querySelector('[aria-label="基金资料 new-0"]'));
  await click(c,'读取更早基金资料');await click(c,'读取更早基金资料');await click(c.querySelector('[aria-label="基金资料 old-source"]'),'预览此基金声明');assert.equal(prepared,true);assert.ok(c.querySelector('[aria-label="基金声明确认预览"]'));
 }finally{await close()}
});
test('uncertain confirm checks exact old file independently of latest page and never unlocks on failed or mismatched lookup',async()=>{
 const old=row('old-source');let submitted=false,mode='fail',writes=0,lookups=0;
 const request=async q=>{if(q.action==='fund_view')return {fund_view:submitted?latest:{...latest,files:[old],next_cursor:null}};
  if(q.action==='fund_prepare')return {fund_preview:{token:'preview',file:old.file}};
  if(q.action==='fund_confirm'){submitted=true;writes++;throw Error('lost response')}
  if(q.action==='fund_file_by_id'){lookups++;assert.equal(q.file_id,old.file.id);if(mode==='fail')throw Error('lookup failed');return {fund_lookup:{complete:true,item:{...old,file:mode==='wrong'?{...old.file,raw:[0]}:old.file,receipt:{file_id:old.file.id,confirmed_ms:180,report}}}}}
  throw Error(q.action)};
 const {c,close}=await mount(request);try{
  await click(c,'预览此基金声明');await act(async()=>c.querySelector('[aria-label="基金声明确认预览"] input').click());await click(c,'明确确认基金声明');
  await click(c,'核对本次基金资料写入');assert.ok(c.querySelector('[role="alert"]'),'lookup failure keeps uncertain locked');
  mode='wrong';await click(c,'核对本次基金资料写入');assert.ok(c.querySelector('[role="alert"]'),'different bytes keep locked');
  mode='ok';await click(c,'核对本次基金资料写入');assert.equal(c.querySelector('[role="alert"]'),null);assert.equal(writes,1);assert.equal(lookups,3);assert.match(c.textContent,/未重复提交/);
 }finally{await close()}
});

async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
const configured={...latest,accounts:[{account:{id:'account',platform:'southern',label:'合成账户'},profile:{id:'profile',platform:'southern',account_reference:'account',enabled:true,capabilities:[]}}]};
for(const recoverMode of ['existing','absent'])test(`uncertain archive full exact ${recoverMode} keeps input until checked, original names never overwritten`,async()=>{
 let mode='fail',writes=0;const old=row('old-source');
 const request=async q=>{if(q.action==='fund_view')return {fund_view:configured};if(q.action==='fund_cancel')return {};
  if(q.action==='fund_archive'){writes++;assert.equal(q.name,'renamed.json');throw Error('lost archive response')}
  if(q.action==='fund_file_match'){assert.equal(q.profile_id,'profile');assert.deepEqual(q.raw,[123,125]);if(mode==='fail')throw Error('lookup failed');return {fund_lookup:{complete:mode!=='incomplete',item:mode==='absent'?null:{...old,file:mode==='wrong'?{...old.file,profile_id:'foreign-profile'}:old.file}}}}
  throw Error(q.action)};
 const {c,close}=await mount(request);try{
  await change(c,'本地基金账户','account');const e=c.querySelector('input[type="file"]');
  await act(async()=>{Object.defineProperty(e,'files',{configurable:true,value:[{name:'renamed.json',size:2,arrayBuffer:async()=>Uint8Array.from([123,125]).buffer}]});e.dispatchEvent(new window.Event('change',{bubbles:true}))});
  const permission=[...c.querySelectorAll('label')].find(e=>e.textContent==='确认本地存储与展示权限').querySelector('input');await act(async()=>permission.click());
  await click(c,'归档基金原始资料');await click(c,'核对本次基金资料写入');assert.ok(c.querySelector('[role="alert"]'));
  mode='incomplete';await click(c,'核对本次基金资料写入');assert.ok(c.querySelector('[role="alert"]'));
  mode='wrong';await click(c,'核对本次基金资料写入');assert.ok(c.querySelector('[role="alert"]'));
  mode=recoverMode==='existing'?'ok':'absent';await click(c,'核对本次基金资料写入');assert.equal(c.querySelector('[role="alert"]'),null);assert.equal(writes,1);
  if(recoverMode==='existing'){assert.ok(c.textContent.includes('原名称记录：old-source.json'));assert.equal(permission.checked,false)}
  else {assert.equal(permission.checked,true);assert.ok(c.textContent.includes('输入保留'));assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='归档基金原始资料').disabled,false)}
 }finally{await close()}
});

test('Native authenticated history response binds normal panel pages and frozen old receipt',async()=>{
 const native=JSON.parse(readFileSync(new URL('../../../.runtime/g09-history-native-snapshot.json',import.meta.url),'utf8'));
 const request=async q=>{if(q.action==='fund_view')return {fund_view:native.first};if(q.action==='fund_history_page')return {fund_view:q.before===native.first.next_cursor?native.second:native.third};throw Error(q.action)};
 const {c,close}=await mount(request);try{await click(c,'读取更早基金资料');await click(c,'读取更早基金资料');const old=native.lookup.item;const detail=c.querySelector(`[aria-label="基金资料 ${old.file.id}"]`);assert.ok(detail);assert.ok(detail.textContent.includes(old.file.raw_sha256));assert.ok(detail.textContent.includes(old.receipt.report.input_fingerprint));assert.ok(c.textContent.includes('已到历史末页'));}finally{await close()}
});
