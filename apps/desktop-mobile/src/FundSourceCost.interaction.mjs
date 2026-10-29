import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
const {ManualFundTranscription}=await loader.ssrLoadModule('/src/ManualFundTranscription.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
async function mount(Component,props){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);await act(async()=>root.render(h(Component,props)));return {c,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false);await act(async()=>e.click())}
test('manual remaining cost revokes review, preserves failed input, and emits explicit scope',async()=>{
 let wire,saved=false;
 const {c,close}=await mount(ManualFundTranscription,{profileId:'profile',enabled:true,busy:false,onArchive:async(name,raw)=>{wire=JSON.parse(new TextDecoder().decode(new Uint8Array(raw)));return saved}});
 try{
  for(const [label,value] of [['抄录基金标识','SYN001'],['抄录基金份额','10'],['抄录基金净值','2'],['抄录份额截止','2020-01-02'],['抄录净值日期','2020-01-01'],['抄录披露日期','2020-01-03'],['抄录原件来源','page 1 cost column']])await change(c,label,value);
  const checks=[...c.querySelectorAll('input[type=checkbox]')];
  await act(async()=>{checks.at(-2).click();checks.at(-1).click()});
  await change(c,'抄录基金剩余账面成本','17.5');assert.equal(checks.at(-1).checked,false);
  await act(async()=>checks.at(-1).click());await click(c,'归档并预览手工抄录');
  assert.equal(wire.version,4);assert.equal(wire.book_cost,'17.5');assert.equal(wire.cost_basis,'remaining_book_cost');
  assert.equal(c.querySelector('[aria-label="抄录基金剩余账面成本"]').value,'17.5');
  await change(c,'抄录基金剩余账面成本','');await act(async()=>checks.at(-1).click());await click(c,'归档并预览手工抄录');
  assert.equal(wire.version,2);assert.equal('book_cost' in wire,false);
  await change(c,'抄录基金剩余账面成本','0');saved=true;
  await act(async()=>checks.at(-1).click());await click(c,'归档并预览手工抄录');
  assert.equal(wire.version,4);assert.equal(wire.book_cost,'0');
  assert.equal(c.querySelector('[aria-label="抄录基金剩余账面成本"]').value,'');
  assert.equal(c.querySelector('[aria-label="抄录基金标识"]').value,'');
  assert.equal(checks.at(-1).checked,false);assert.equal(checks.at(-2).checked,false);
 }finally{await close()}
});
const report={result:'matched',input_fingerprint:'independent-current-fingerprint',projection:{projection:{version:'fund-moving-average-v2'}}};
const item={account_reference:'account',account_label:'synthetic account',account_legacy_unverified:false,
 file:{id:'source-cost',profile_id:'profile',name:'cost.json',raw:[123,125],raw_sha256:'a'.repeat(64),received_ms:170,issues:[],
 parsed:{fund_code:'SYN001',currency:'CNY',scope:'single_fund_position',shares:'10',nav:'2',book_cost:'17.5',cost_basis:'remaining_book_cost',as_of_ms:150,nav_date_ms:140,disclosure_date_ms:160,status:'confirmed',source:'independent source page 1'}},
 receipt:{file_id:'source-cost',confirmed_ms:180,report:{...report,input_fingerprint:'frozen-source-fingerprint'}},current:report,valuation:null,
 cost_comparison:{state:'compared',source_cost:'17.5',local_cost:'18',difference:'-0.5',shares_match:true}};
async function show(row){const request=async q=>{assert.equal(q.action,'fund_view');return {fund_view:{accounts:[],platforms:[],files:[row],next_cursor:null}}};const mounted=await mount(FundPanel,{readonly:false,request});await click(mounted.c,'读取基金平台与资料历史');return mounted}
test('normal parent panel qualifies matched fields and prominently explains a separate cost gap',async()=>{
 const {c,close}=await show(item);try{
  assert.match(c.textContent,/份额、净值及净值日期已匹配；成本、现金与在途须独立核对/);
  const section=c.querySelector('[aria-label="来源账面成本核对"]');assert.match(section.textContent,/差额（来源减本地）-0.5 CNY/);
  assert.match(section.querySelector('[role=alert]').textContent,/成本存在差异/);
  assert.match(c.textContent,/frozen-source-fingerprint/);assert.match(c.textContent,/independent-current-fingerprint/);
  assert.match(section.textContent,/不自动消除差额/);
 }finally{await close()}
});
test('authenticated native source snapshot reaches normal panel with unready cost and exact source text',async()=>{
 assert.ok(process.env.NANFENG_FUND_COST_SNAPSHOT,'native snapshot required');
 const native=JSON.parse(readFileSync(process.env.NANFENG_FUND_COST_SNAPSHOT,'utf8')).item;
 assert.equal(native.file.parsed.book_cost,'17.5');assert.equal(native.receipt.report.snapshot.book_cost,'17.5');
 const {c,close}=await show(native);try{
  assert.match(c.querySelector('[aria-label="来源账面成本核对"]').textContent,/17.5 CNY/);
  assert.match(c.textContent,/成本暂不能判定：基金投影尚未就绪/);
  assert.match(c.textContent,/synthetic page 1 remaining cost column/);
 }finally{await close()}
});
