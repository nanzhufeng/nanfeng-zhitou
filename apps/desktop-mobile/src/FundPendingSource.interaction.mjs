import {after,test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({settings:{disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
const {Ledger}=await loader.ssrLoadModule('/src/Ledger.tsx');
const native=JSON.parse(readFileSync('../../.runtime/g09-pending-native-dto.json','utf8'));
const historicalNative=JSON.parse(readFileSync('../../.runtime/g09-pending-history-native-dto.json','utf8'));
const conflictNative=JSON.parse(readFileSync('../../.runtime/g09-pending-conflict-native-dto.json','utf8'));
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text||e.getAttribute('aria-label')===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
async function mount(extra,props={},currentProfile=native.profile){const calls=[],d=native.preview.draft;
 const request=async o=>{calls.push(o);if(o.action==='fund_view'||o.action==='fund_cancel')return {fund_view:{accounts:[{account:{id:d.account,platform:'southern',label:'synthetic pending account',created_ms:1},profile:currentProfile}],platforms:[],files:[]}};
 if(o.action==='fund_originals')return {fund_originals:{rows:[{id:native.original.id,sha256:native.original.document_sha256,label:'pending-native.txt'}],next_offset:null}};
 if(o.action==='fund_original_candidate')return {fund_account_original:native.original};return extra(o)};
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);await act(async()=>root.render(h(FundPanel,{readonly:false,request,...props})));return {c,calls,close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
async function fill(c){const d=native.preview.draft;await change(c,'本地基金账户',d.account_reference);assert.ok(c.querySelector('[aria-label="待确认申购来源审阅"]'));await click(c,'读取待确认申购来源原件');await change(c,'申购来源原件',d.original_id);await change(c,'来源待确认申购申请金额',d.amount);await change(c,'来源申购币种',d.currency);await change(c,'申购业务截止（UTC毫秒）',d.cutoff_ms);await change(c,'申购原文定位',d.locator);await change(c,'申购账户对应理由',d.mapping_reason)}
test('normal readonly parent exposes cross-profile conflict independently of frozen comparison and reads the opposing exact original',async()=>{
 const item=conflictNative.page.rows[0],opposing=item.current_agreement.amounts.find(a=>a.original_id===conflictNative.opposing_original.id);assert.ok(opposing);
 const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_pending_source_profiles')return {fund_pending_source_profiles:conflictNative.profiles};
  if(o.action==='fund_pending_source_page')return {fund_pending_source_page:conflictNative.page};
  if(o.action==='fund_pending_source_original'){assert.equal(o.profile_id,opposing.profile_id);assert.equal(o.account,item.receipt.frozen.draft.account);assert.equal(o.id,opposing.receipt_id);return {fund_account_original:conflictNative.opposing_original}}
  throw Error('unexpected '+o.action);
 },{readonly:true},conflictNative.current_profile);try{
  await click(c,'读取申购历史配置列表');await change(c,'选择申购历史配置',conflictNative.old_profile.id);await click(c,'读取待确认申购来源历史');
  const warning=[...c.querySelectorAll('[role="alert"]')].find(x=>x.textContent.includes('来源声明冲突'));assert.ok(warning);assert.match(warning.textContent,/2 个不同金额/);assert.match(warning.textContent,/待本人裁决/);
  assert.match(c.textContent,/99\.5/);assert.match(c.textContent,/101/);assert.ok(c.textContent.includes(item.receipt.frozen.comparison.input_fingerprint));assert.ok(c.textContent.includes(item.current.input_fingerprint));
  await click(c,'读取同范围来源原件 '+opposing.receipt_id);assert.ok(c.textContent.includes(conflictNative.opposing_original.document_sha256));
  assert.equal(calls.some(o=>/prepare|confirm|configure/.test(o.action)),false);
 }finally{await close()}
});
test('normal source history rejects missing or foreign agreement, numeric time, false consistent and malformed counts while retaining valid conflict evidence',async()=>{
 let response=conflictNative.page;const {c,close}=await mount(async o=>{assert.equal(o.action,'fund_pending_source_page');return {fund_pending_source_page:response}},{readonly:true},conflictNative.old_profile);try{
  await click(c,'读取待确认申购来源历史');const expected=c.querySelector('[aria-label="申购来源历史"]').textContent;
  const row=response.rows[0],a=row.current_agreement;
  for(const bad of [null,{...a,account:'foreign'},{...a,currency:'USD'},{...a,cutoff_ms:'179'},{...a,known_ms:9007199254740993},{...a,status:'consistent'},{...a,source_count:1},{...a,omitted_amount_count:1},{...a,amounts:[a.amounts[0],a.amounts[0]]}]){
   response={rows:[{...row,current_agreement:bad}],next_before:null};await click(c,'读取待确认申购来源历史');assert.match(c.textContent,/申购历史读取失败/);assert.equal(c.querySelector('[aria-label="申购来源历史"]').textContent,expected);
  }
 }finally{await close()}
});
test('normal parent discovers actual Native old configuration and selects its receipt without knowing or typing an old ID',async()=>{
 const {c,calls,close}=await mount(async o=>{
  assert.equal(o.account,historicalNative.old_profile.account_reference);
  if(o.action==='fund_pending_source_profiles'){assert.equal(o.before,null);assert.equal('profile_id' in o,false);return {fund_pending_source_profiles:historicalNative.profiles}}
  if(o.action==='fund_pending_source_original'){assert.equal(o.profile_id,historicalNative.old_profile.id);assert.equal(o.id,historicalNative.page.rows[0].receipt.id);return {fund_account_original:historicalNative.original}}
  assert.equal(o.profile_id,historicalNative.old_profile.id);
  if(o.action==='fund_pending_source_page')return {fund_pending_source_page:historicalNative.page};
  if(o.action==='fund_pending_source_by_id')return {fund_pending_source_lookup:historicalNative.lookup};
  throw Error('unexpected '+o.action);
 },{readonly:true},historicalNative.current_profile);try{
  await click(c,'读取申购历史配置列表');
  const option=c.querySelector(`[aria-label="选择申购历史配置"] option[value="${historicalNative.old_profile.id}"]`);assert.ok(option);assert.match(option.textContent,/配置时间 \d{4}-\d{2}-\d{2}/);assert.match(option.textContent,/1 条来源/);
  await change(c,'选择申购历史配置',historicalNative.old_profile.id);await click(c,'读取待确认申购来源历史');assert.match(c.textContent,new RegExp(historicalNative.page.rows[0].receipt.id));
  await click(c,'读取申购来源原件 '+historicalNative.page.rows[0].receipt.id);assert.ok(c.querySelector('[aria-label="申购历史原件"]'));assert.match(c.textContent,new RegExp(historicalNative.original.document_sha256));
  assert.ok(c.querySelector('[aria-label="申购历史原件"] .research-original-text'));
  assert.ok(c.textContent.includes(Buffer.from(historicalNative.original.document).toString('utf8')));await click(c,'返回申购来源审阅');
  assert.equal(c.querySelector('[aria-label="申购历史配置ID"]').value,historicalNative.old_profile.id);
  assert.equal(calls.some(o=>['fund_pending_source_prepare','fund_pending_source_confirm','fund_configure'].includes(o.action)),false);
  await change(c,'选择申购历史配置',historicalNative.current_profile.id);assert.equal(c.querySelector('[aria-label="申购来源历史"]'),null);
  assert.equal(c.querySelector('[aria-label="申购历史原件"]'),null);
 }finally{await close()}
});
test('normal discovery rejects foreign account, malformed time, duplicate versions and oversized response without hiding an existing valid page',async()=>{
 let response=historicalNative.profiles;const {c,close}=await mount(async o=>{assert.equal(o.action,'fund_pending_source_profiles');return {fund_pending_source_profiles:response}},{readonly:true},historicalNative.current_profile);try{
  await click(c,'读取申购历史配置列表');const first=c.querySelector('[aria-label="申购历史配置列表"]').textContent;
  for(const bad of [ {...response,rows:[{...response.rows[0],account:'foreign'}]}, {...response,rows:[{...response.rows[0],configured_ms:9007199254740993}]}, {...response,rows:[response.rows[0],response.rows[0]]}, {...response,rows:Array(31).fill(response.rows[0])} ]){
   response=bad;await click(c,'读取申购历史配置列表');assert.match(c.textContent,/历史配置读取失败/);assert.equal(c.querySelector('[aria-label="申购历史配置列表"]').textContent,first);
  }
 }finally{await close()}
});
test('normal readonly parent reads an explicitly selected historical profile without hiding receipts or changing the active write profile',async()=>{
 const requests=[];
 const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_pending_source_page'||o.action==='fund_pending_source_by_id'){
   requests.push(o);assert.equal(o.profile_id,native.profile.id);assert.equal(o.account,native.preview.draft.account);
   return o.action==='fund_pending_source_page'?{fund_pending_source_page:native.page}:{fund_pending_source_lookup:native.lookup};
  }throw Error('unexpected '+o.action);
 },{readonly:true},{...native.profile,id:'f'.repeat(32)});try{
  await change(c,'申购历史配置ID','');await click(c,'读取待确认申购来源历史');assert.equal(requests.length,0);assert.match(c.textContent,/历史配置ID/);
  await change(c,'申购历史配置ID',native.profile.id);await click(c,'读取待确认申购来源历史');assert.match(c.textContent,new RegExp(native.receipt.id));
  await change(c,'申购历史配置ID','0'.repeat(32));assert.equal(c.querySelector('[aria-label="申购来源历史"]'),null);assert.equal(c.querySelector('[aria-label="申购来源精确ID"]').value,'');
  await change(c,'申购历史配置ID',native.profile.id);await change(c,'申购来源精确ID',native.receipt.id);await click(c,'精确查询申购来源');assert.match(c.textContent,new RegExp(native.receipt.id));
  assert.equal(calls.some(o=>['fund_pending_source_prepare','fund_pending_source_confirm','fund_configure'].includes(o.action)),false);
 }finally{await close()}
});
test('normal FundPanel consumes actual Native pending DTO and locks lost confirmation until complete exact receipt',async()=>{
 let lookup='incomplete';const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_pending_source_prepare'){assert.deepEqual(o.draft,native.preview.draft);return {fund_pending_source_preview:native.preview}}
  if(o.action==='fund_pending_source_confirm')throw Error('response lost after commit');
  if(o.action==='fund_pending_source_by_id'){assert.equal(o.profile_id,native.profile.id);assert.equal(o.id,native.preview.id);assert.equal(o.account,native.preview.draft.account);return {fund_pending_source_lookup:lookup==='incomplete'?{item:null}:lookup==='wrong'?{complete:true,item:{...native.lookup.item,receipt:{...native.receipt,frozen:{...native.preview,facts_fingerprint:'wrong'}}}}:native.lookup}}
  throw Error('unexpected '+o.action);
 });try{
  await fill(c);await click(c,'预览待确认申购来源');assert.match(c.textContent,/差额（本地减来源）0.5/);assert.match(c.textContent,/待确认申购申请金额/);assert.match(c.textContent,new RegExp(native.preview.comparison.pending_order_ids[0]));
  await change(c,'申购历史配置ID','f'.repeat(32));
  await act(async()=>c.querySelector('[aria-label="明确核对申购来源"]').click());await change(c,'来源待确认申购申请金额','98');assert.equal(c.querySelector('[aria-label="申购来源确认预览"]'),null);
  await change(c,'来源待确认申购申请金额','99.5');await click(c,'预览待确认申购来源');assert.equal(c.querySelector('[aria-label="明确核对申购来源"]').checked,false);
  await act(async()=>c.querySelector('[aria-label="明确核对申购来源"]').click());await click(c,'明确确认待确认申购来源');assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,true);
  assert.equal(c.querySelector('[aria-label="申购历史配置ID"]').disabled,true);
  await click(c,'核对本次申购来源写入');assert.match(c.textContent,/继续锁定/);lookup='wrong';await click(c,'核对本次申购来源写入');assert.match(c.textContent,/继续锁定/);
  lookup='exact';await click(c,'核对本次申购来源写入');assert.equal(c.querySelector('[aria-label="来源待确认申购申请金额"]').value,'');assert.match(c.textContent,/当时事实指纹/);assert.match(c.textContent,/当前输入指纹/);
  assert.equal(calls.filter(o=>o.action==='fund_pending_source_confirm').length,1);assert.equal(calls.some(o=>['confirm','fund_order_finish'].includes(o.action)),false);
 }finally{await close()}
});
test('prepare failure, parent replacement protection, successful save and independent order entry preserve facts',async()=>{
 let fail=true,navigated;const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_pending_source_prepare'){if(fail)throw Error('configuration changed');return {fund_pending_source_preview:native.preview}}
  if(o.action==='fund_pending_source_confirm')return {fund_pending_source_receipt:native.receipt};throw Error('unexpected '+o.action);
 },{onReviewOrders:a=>navigated=a});try{
  await fill(c);await click(c,'预览待确认申购来源');assert.match(c.textContent,/预览失败，输入保留/);
  await change(c,'本地基金账户','new');assert.ok(c.querySelector('[aria-label="基金草稿替换确认"]'));await click(c,'继续编辑当前基金草稿');assert.equal(c.querySelector('[aria-label="来源待确认申购申请金额"]').value,'99.5');
  fail=false;await click(c,'预览待确认申购来源');await act(async()=>c.querySelector('[aria-label="明确核对申购来源"]').click());await click(c,'明确确认待确认申购来源');assert.equal(c.querySelector('[aria-label="来源待确认申购申请金额"]').value,'');
  await click(c,'基金订单审阅');assert.equal(navigated,native.preview.draft.account);assert.equal(calls.some(o=>o.action==='fund_order_finish'),false);
  await change(c,'申购原文定位','new draft');await change(c,'本地基金账户','new');await click(c,'丢弃本表单草稿并更换来源');assert.equal(c.querySelector('[aria-label="待确认申购来源审阅"]'),null);await change(c,'本地基金账户',native.preview.draft.account);assert.equal(c.querySelector('[aria-label="申购原文定位"]').value,'');
 }finally{await close()}
});
test('complete exact absence revokes preview and preserves input without automatic retry; missing item stays locked',async()=>{
 let missing=true;const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_pending_source_prepare')return {fund_pending_source_preview:native.preview};
  if(o.action==='fund_pending_source_confirm')throw Error('unknown commit');
  if(o.action==='fund_pending_source_by_id'){assert.equal(o.profile_id,native.profile.id);return {fund_pending_source_lookup:missing?{complete:true}:native.absent}}throw Error('unexpected '+o.action);
 });try{await fill(c);await click(c,'预览待确认申购来源');await act(async()=>c.querySelector('[aria-label="明确核对申购来源"]').click());await click(c,'明确确认待确认申购来源');await click(c,'核对本次申购来源写入');assert.match(c.textContent,/继续锁定/);
  missing=false;await click(c,'核对本次申购来源写入');assert.equal(c.querySelector('[aria-label="申购来源确认预览"]'),null);assert.equal(c.querySelector('[aria-label="来源待确认申购申请金额"]').value,'99.5');assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,false);assert.equal(calls.filter(o=>o.action==='fund_pending_source_confirm').length,1);
 }finally{await close()}
});
test('readonly normal parent paginates and queries exact profile/account history without write forms',async()=>{
 const {c,calls,close}=await mount(async o=>{
  assert.equal(o.profile_id,native.profile.id);assert.equal(o.account,native.preview.draft.account);
  if(o.action==='fund_pending_source_page')return {fund_pending_source_page:o.before?{rows:[],next_before:null}:{...native.page,next_before:native.receipt.id}};
  if(o.action==='fund_pending_source_by_id')return {fund_pending_source_lookup:native.lookup};throw Error('unexpected '+o.action);
 },{readonly:true});try{await click(c,'读取待确认申购来源历史');assert.match(c.textContent,/本页 1 条/);await click(c,'读取更早申购来源');assert.equal(calls.at(-1).before,native.receipt.id);await click(c,'返回较新申购来源');assert.equal(calls.at(-1).before,null);
  await change(c,'申购来源精确ID',native.receipt.id);await click(c,'精确查询申购来源');assert.match(c.textContent,new RegExp(native.receipt.id));assert.equal(c.querySelector('[aria-label="来源待确认申购申请金额"]'),null);assert.equal(calls.some(o=>o.action==='fund_pending_source_prepare'||o.action==='fund_pending_source_confirm'),false);
 }finally{await close()}
});
test('JS preserves integer JSON strings and optional unknown fields, rejects Number DTO and invalid form input',async()=>{
 const protocol=await loader.ssrLoadModule('/src/pendingSourceProtocol.ts');
 for(const text of ['9007199254740993','9223372036854775807']){const parsed=JSON.parse(JSON.stringify({cutoff_ms:text}));assert.equal(parsed.cutoff_ms,text);assert.equal(protocol.pendingCutoff(parsed.cutoff_ms),text);const p=structuredClone(native.preview);p.reviewed_ms=text;p.comparison.known_ms=text;p.boundary.facts=text;p.comparison.knowledge_end=text;assert.equal(protocol.validPendingPreview(JSON.parse(JSON.stringify(p))),true)}
 for(const v of [9007199254740993,9223372036854775807,NaN,'9223372036854775808','1e3','1.5','-1','01'])assert.equal(protocol.pendingInteger(v),false);
 const number=structuredClone(native.preview);number.boundary.facts=1;assert.equal(protocol.validPendingPreview(number),false);
 let unknown=false;const {c,calls,close}=await mount(async o=>{if(o.action==='fund_pending_source_prepare'){if(!unknown)return {fund_pending_source_preview:number};assert.equal(o.draft.amount,null);assert.equal(o.draft.cutoff_ms,null);const p=structuredClone(native.preview);p.draft=o.draft;p.comparison.cutoff_ms=null;p.comparison.comparison={status:'unknown',reason:'pending_source_amount_missing'};return {fund_pending_source_preview:p}}throw Error('unexpected '+o.action)});
 try{await fill(c);await click(c,'预览待确认申购来源');assert.match(c.textContent,/未返回本次完整精确/);
  const count=calls.filter(o=>o.action==='fund_pending_source_prepare').length;await change(c,'申购业务截止（UTC毫秒）','9223372036854775808');await click(c,'预览待确认申购来源');assert.equal(calls.filter(o=>o.action==='fund_pending_source_prepare').length,count);
  await change(c,'申购业务截止（UTC毫秒）','180');await change(c,'来源待确认申购申请金额','1e2');await click(c,'预览待确认申购来源');assert.equal(calls.filter(o=>o.action==='fund_pending_source_prepare').length,count);
  unknown=true;await change(c,'来源待确认申购申请金额','');await change(c,'申购业务截止（UTC毫秒）','');await click(c,'预览待确认申购来源');assert.match(c.textContent,/未知/);assert.match(c.textContent,/来源缺少明确申请金额/);assert.match(c.textContent,/不补零/);
 }finally{await close()}
});
test('normal Ledger parent opens precise existing order review without posting or guessing amount',async()=>{
 const cash=JSON.parse(readFileSync('../../.runtime/g09-account-cash-native.json','utf8')),calls=[],c=document.createElement('div');document.body.append(c);const root=createRoot(c),d=native.preview.draft;
 const transport=async o=>{calls.push(o);return {...structuredClone(cash.finance),snapshot:o.action==='read'?structuredClone(cash.finance.snapshot):null,...(o.action==='fund_view'?{fund_view:{accounts:[{account:{id:d.account,platform:'southern',label:'synthetic',created_ms:1},profile:native.profile}],platforms:[],files:[]}}:o.action==='fund_orders_view'?{fund_orders_view:{rows:[],facts:[],at_ms:180}}:{})}};
 try{await act(async()=>root.render(h(Ledger,{identity:'synthetic',identityOwner:native.preview.owner,page:'funds',transport})));await click(c,'对账');await change(c,'本地基金账户',d.account);await click(c,'基金订单审阅');const orders=c.querySelector('[aria-label="本地基金候选与独立确认"]');assert.equal(orders.open,true);assert.match(orders.textContent,new RegExp(d.account));await click(c,'读取基金候选与投影');assert.equal(c.querySelector('[aria-label="基金申请数值"]').value,'');assert.equal(c.querySelector('[aria-label="基金申请理由"]').value,'');assert.equal(c.querySelector('[aria-label="基金订单身份来源"]').value,'');assert.equal(calls.some(o=>o.action==='fund_order_finish'||o.action==='fund_order_prepare'),false);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('readonly rejects foreign profile, oversized page, repeated cursor and mismatched exact ID',async()=>{
 let mode='foreign';const {c,close}=await mount(async o=>{assert.equal(o.profile_id,native.profile.id);assert.equal(o.account,native.preview.draft.account);const item=structuredClone(native.lookup.item);
  if(o.action==='fund_pending_source_page'){if(mode==='foreign'){item.receipt.frozen.draft.profile_id='other';return {fund_pending_source_page:{rows:[item],next_before:null}}}if(mode==='large')return {fund_pending_source_page:{rows:Array(31).fill(item),next_before:null}};return {fund_pending_source_page:{rows:[],next_before:'same-cursor'}}}
  if(o.action==='fund_pending_source_by_id')return {fund_pending_source_lookup:native.lookup};throw Error('unexpected '+o.action);
 },{readonly:true});try{await click(c,'读取待确认申购来源历史');assert.match(c.textContent,/历史分页范围、内容或游标无效/);assert.equal(c.querySelector('[aria-label="申购来源历史"]'),null);mode='large';await click(c,'读取待确认申购来源历史');assert.equal(c.querySelector('[aria-label="申购来源历史"]'),null);mode='repeat';await click(c,'读取待确认申购来源历史');await click(c,'读取更早申购来源');assert.match(c.textContent,/历史分页范围、内容或游标无效/);await change(c,'申购来源精确ID','different-id');await click(c,'精确查询申购来源');assert.match(c.textContent,/精确查询内容或ID不一致/)}finally{await close()}
});
