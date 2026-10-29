import {after,test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({settings:{disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
const {JournalDraftContext}=await loader.ssrLoadModule('/src/JournalDraftState.tsx');
const dto=JSON.parse(readFileSync('../../.runtime/g09-actual-source-native-dto.json','utf8'));
const d=dto.preview.draft,account=d.account;
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text||e.getAttribute('aria-label')===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
async function mount(extra,readonly=false,profile=dto.profile,inventory=dto.settlement_view){const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[],drafts=new Map();const request=async o=>{calls.push(o);if(o.action==='fund_view'||o.action==='fund_cancel')return {fund_view:{platforms:[],files:[],accounts:[{account:{id:account,platform:'southern',label:'synthetic',created_ms:1},profile}]}};if(o.action==='fund_settlement_view')return {fund_settlement_view:inventory};if(o.action==='fund_orders_view')return {fund_orders_view:dto.order_view};if(o.action==='fund_originals')return {fund_originals:{rows:[{id:d.original_id,sha256:d.original_sha256,label:'synthetic'}],next_offset:null}};if(o.action==='fund_original_candidate')return {fund_account_original:dto.original};return extra(o)};await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(id,s)=>s?drafts.set(id,s):drafts.delete(id)},h(FundPanel,{readonly,request}))));if(!readonly)await change(c,'本地基金账户',account);return {c,calls,drafts,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
async function fill(c){await click(c,'读取既有实际现金事件');await change(c,'实际来源现金事件',d.cash_event_id);await click(c,'读取实际来源账户原件');await change(c,'实际来源账户原件',d.original_id);for(const [label,value] of [['原件独立声明实际金额',d.amount],['实际来源业务截止（UTC毫秒）',d.cutoff_ms],['实际来源原件定位',d.locator],['实际来源本人对应理由',d.mapping_reason]])await change(c,label,value)}
async function preview(c){await fill(c);await click(c,'预览实际现金来源')}
async function confirm(c){await act(async()=>c.querySelector('[aria-label="明确核对实际现金来源"]').click());await click(c,'明确确认实际现金来源')}
test('normal FundPanel uses existing audited cash and independent original, explicit confirmation and parent dirty protection',async()=>{
 const {c,calls,drafts,close}=await mount(async o=>{if(o.action==='fund_settlement_source_prepare'){assert.deepEqual(o.draft,d);return {fund_settlement_source_preview:dto.preview}}if(o.action==='fund_settlement_source_confirm'){assert.deepEqual(o.preview,dto.preview);assert.equal(o.confirmed,true);return {fund_settlement_source_receipt:dto.receipt}}throw Error(o.action)});
 try{await preview(c);assert.match(c.textContent,/实际现金 98 · 来源 97.75 · 差额（实际减来源）0.25/);assert.ok([...drafts.values()].some(s=>s.dirty));assert.equal(calls.some(o=>o.action==='fund_settlement_source_confirm'),false);await change(c,'本地基金账户','new');assert.ok(c.querySelector('[aria-label="基金草稿替换确认"]'));await click(c,'继续编辑当前基金草稿');assert.equal(c.querySelector('[aria-label="原件独立声明实际金额"]').value,'97.75');await confirm(c);assert.match(c.textContent,/实际现金来源已保存/);assert.equal(calls.some(o=>['fund_settlement_confirm','fund_order_finish','fund_configure'].includes(o.action)),false);assert.match(c.textContent,/整包历史真实性/)}finally{await close()}
});
test('lost confirm retains whole preview and locks adjacent entries; incomplete, changed same-ID and wrong scope stay locked',async()=>{
 let lookup={complete:false,item:null};const {c,calls,drafts,close}=await mount(async o=>{if(o.action==='fund_settlement_source_prepare')return {fund_settlement_source_preview:dto.preview};if(o.action==='fund_settlement_source_confirm')throw Error('response lost');if(o.action==='fund_settlement_source_by_id'){assert.deepEqual(o,{action:'fund_settlement_source_by_id',profile_id:d.profile_id,account,id:dto.preview.id});return {fund_settlement_source_lookup:lookup}}throw Error(o.action)});
 try{await preview(c);await confirm(c);assert.ok([...drafts.values()].some(s=>s.uncertain));assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,true);for(const text of ['读取待确认申购来源原件','读取赎回来源账户原件清单'])assert.equal([...c.querySelectorAll('button')].find(e=>e.textContent===text).disabled,true);
 await click(c,'核对本次实际现金来源');assert.match(c.textContent,/继续锁定/);
 for(const mutate of [x=>x.item.receipt.frozen.draft.mapping_reason+=' changed',x=>x.item.receipt.frozen.boundary.cash_records='0',x=>x.item.receipt.frozen.draft.account='foreign']){lookup=structuredClone(dto.lookup);mutate(lookup);await click(c,'核对本次实际现金来源');assert.match(c.textContent,/继续锁定/);assert.equal(c.querySelector('[aria-label="原件独立声明实际金额"]').value,'97.75')}
 lookup=dto.restored.fund_settlement_source_lookup;await click(c,'核对本次实际现金来源');assert.match(c.textContent,/精确实际现金来源已保存/);assert.equal(calls.filter(o=>o.action==='fund_settlement_source_confirm').length,1);assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,false);assert.ok(c.textContent.includes('当时冻结比较'));assert.ok(c.textContent.includes('当前独立比较'));
 }finally{await close()}
});
test('complete exact absence retains independent input, revokes approval and never retries automatically',async()=>{
 const {c,calls,close}=await mount(async o=>o.action==='fund_settlement_source_prepare'?{fund_settlement_source_preview:dto.preview}:o.action==='fund_settlement_source_by_id'?{fund_settlement_source_lookup:dto.absent}:Promise.reject(Error('lost')));
 try{await preview(c);await confirm(c);await click(c,'核对本次实际现金来源');assert.match(c.textContent,/尚未保存/);assert.equal(c.querySelector('[aria-label="原件独立声明实际金额"]').value,'97.75');assert.equal(c.querySelector('[aria-label="实际来源现金事件"]').value,d.cash_event_id);assert.equal(c.querySelector('[aria-label="明确核对实际现金来源"]'),null);assert.equal(calls.filter(o=>o.action==='fund_settlement_source_confirm').length,1)}finally{await close()}
});
test('readonly parent discovers old configuration and reads restored exact history and original without write actions',async()=>{
 const {c,calls,close}=await mount(async o=>{if(o.action==='fund_settlement_source_profiles')return {fund_settlement_source_profiles:dto.profiles};if(o.action==='fund_settlement_source_page'){assert.equal(o.profile_id,d.profile_id);return {fund_settlement_source_page:{rows:[dto.restored.fund_settlement_source_lookup.item],next_before:null}}}if(o.action==='fund_settlement_source_by_id')return {fund_settlement_source_lookup:dto.restored.fund_settlement_source_lookup};if(o.action==='fund_settlement_source_original'){assert.deepEqual(o,{action:'fund_settlement_source_original',profile_id:d.profile_id,account,id:dto.receipt.id});return {fund_account_original:dto.original}}throw Error(o.action)},true,dto.active_profile);
 try{assert.equal(c.querySelector('[aria-label="原件独立声明实际金额"]'),null);await click(c,'发现实际来源历史配置');await click(c,'查看此实际历史配置 '+d.profile_id);await click(c,'读取实际现金来源历史');await click(c,'读取实际历史原件 '+dto.receipt.id);assert.ok(c.querySelector('[aria-label="实际来源历史原件"]').textContent.includes(d.original_sha256));await change(c,'实际来源精确收据ID',dto.receipt.id);await click(c,'精确读取实际现金来源');assert.ok(c.textContent.includes('当前独立比较'));assert.equal(calls.some(o=>/prepare|confirm|configure|settlement_view|orders_view/.test(o.action)),false)}finally{await close()}
});
test('missing independent amount and cutoff stay null Unknown, edits revoke approval; numeric cutoff response rejected',async()=>{
 let p=dto.unknown_preview;const {c,calls,close}=await mount(async o=>{if(o.action==='fund_settlement_source_prepare'){assert.equal(o.draft.amount,null);assert.equal(o.draft.cutoff_ms,null);return {fund_settlement_source_preview:p}}throw Error(o.action)});
 try{await fill(c);await change(c,'原件独立声明实际金额','');await change(c,'实际来源业务截止（UTC毫秒）','');await click(c,'预览实际现金来源');assert.match(c.querySelector('[aria-label="实际现金来源明确审阅"]').textContent,/未知/);await act(async()=>c.querySelector('[aria-label="明确核对实际现金来源"]').click());await change(c,'实际来源本人对应理由',d.mapping_reason+' edit');assert.equal(c.querySelector('[aria-label="明确核对实际现金来源"]'),null);await change(c,'实际来源本人对应理由',d.mapping_reason);p=structuredClone(dto.unknown_preview);p.reviewed_ms=Number(p.reviewed_ms);await click(c,'预览实际现金来源');assert.match(c.textContent,/预览失败/);assert.equal(calls.some(o=>o.action==='fund_settlement_source_confirm'),false)}finally{await close()}
});
test('history and original reject wrong scopes or SHA, duplicate/oversized pages; keep the previously complete page',async()=>{
 let page=dto.page,original=dto.original;const {c,close}=await mount(async o=>o.action==='fund_settlement_source_page'?{fund_settlement_source_page:page}:o.action==='fund_settlement_source_original'?{fund_account_original:original}:Promise.reject(Error(o.action)),true);
 try{await click(c,'读取实际现金来源历史');const text=c.querySelector('[aria-label="实际现金来源历史"]').textContent;
 for(const mutate of [x=>x.rows[0].receipt.frozen.draft.account='foreign',x=>x.rows[0].receipt.frozen.draft.profile_id='foreign',x=>x.rows.push(x.rows[0]),x=>x.rows=Array(31).fill(x.rows[0])]){page=structuredClone(dto.page);mutate(page);await click(c,'读取实际现金来源历史');assert.match(c.textContent,/历史读取失败/);assert.equal(c.querySelector('[aria-label="实际现金来源历史"]').textContent,text)}
 for(const mutate of [x=>x.document_sha256='f'.repeat(64),x=>x.scope.account_reference='foreign',x=>x.scope.owner='foreign']){original=structuredClone(dto.original);mutate(original);await click(c,'读取实际历史原件 '+dto.receipt.id);assert.match(c.textContent,/历史原件读取失败/);assert.equal(c.querySelector('[aria-label="实际来源历史原件"]'),null)}
 }finally{await close()}
});
test('owned cash inventory is deduplicated by exact event; foreign account/configuration legs never become selectable',async()=>{
 // Inventory transport mutations only; all business amounts/comparisons stay real Native DTOs.
 const foreign=structuredClone(dto.settlement_view.receipts[0]);foreign.receipt.preview.order.account='foreign';foreign.receipt.cash_record.event.id='foreign-event';
 const old=structuredClone(dto.settlement_view.receipts[0]);old.receipt.preview.order.profile_id='foreign-profile';old.receipt.cash_record.event.id='old-event';
 const inventory={...dto.settlement_view,receipts:[dto.settlement_view.receipts[0],structuredClone(dto.settlement_view.receipts[0]),foreign,old]};
 const {c,calls,close}=await mount(async o=>{if(o.action==='fund_settlement_source_prepare')return {fund_settlement_source_preview:dto.preview};throw Error(o.action)},false,dto.profile,inventory);
 try{await click(c,'读取既有实际现金事件');const opts=c.querySelector('[aria-label="实际来源现金事件"]').options;assert.equal(opts.length,2);assert.equal(opts[1].value,d.cash_event_id);assert.match(opts[1].textContent,/既有现金 98 CNY/);assert.equal(c.querySelector('[aria-label="原件独立声明实际金额"]').value,'');assert.equal(calls.some(o=>o.action==='fund_settlement_source_prepare'),false)}finally{await close()}
});
test('30-row transport pages have bounded forward/back navigation, repeating cursor refuses replacement',async()=>{
 // Structural transport fixture, not 30 newly audited business receipts or 31 Native configuration evidence.
 const rows=Array.from({length:30},(_,n)=>{const i=structuredClone(dto.page.rows[0]);i.receipt.id='transport-'+n;i.receipt.frozen.id=i.receipt.id;return i});
 let bad=false;const seen=[];const {c,close}=await mount(async o=>{if(o.action==='fund_settlement_source_page'){seen.push(o.before);return {fund_settlement_source_page:o.before===null?{rows,next_before:rows[29].receipt.id}:bad?{rows,next_before:rows[29].receipt.id}:dto.page}}throw Error(o.action)},true);
 try{await click(c,'读取实际现金来源历史');assert.match(c.querySelector('[aria-label="实际现金来源历史"]').textContent,/本页 30 条/);bad=true;await click(c,'读取更早实际来源');assert.match(c.textContent,/历史读取失败/);assert.match(c.querySelector('[aria-label="实际现金来源历史"]').textContent,/本页 30 条/);bad=false;await click(c,'读取更早实际来源');assert.match(c.querySelector('[aria-label="实际现金来源历史"]').textContent,/本页 1 条/);await click(c,'返回较新实际来源');assert.deepEqual(seen,[null,'transport-29','transport-29',null]);assert.match(c.querySelector('[aria-label="实际现金来源历史"]').textContent,/本页 30 条/)}finally{await close()}
});
test('settings feature review declares low-frequency entry and explicit trust boundary',async()=>{
 const {featureReviewCatalog}=await loader.ssrLoadModule('/src/featureReviewCatalog.ts');const entry=featureReviewCatalog.find(i=>i.id==='fund_actual_settlement_source');assert.ok(entry);assert.match(entry.entry,/低频折叠/);assert.match(entry.reason,/整包历史真实性/);assert.match(entry.state,/完整同内容或完整不存在/);
});
