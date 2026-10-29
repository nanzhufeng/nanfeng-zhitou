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
const {JournalDraftContext}=await loader.ssrLoadModule('/src/JournalDraftState.tsx');
const dto=JSON.parse(readFileSync('../../.runtime/g09-adjudication-native-dto.json','utf8'));
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text||e.getAttribute('aria-label')===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
const account=dto.preview.draft.account,source=dto.source_lookup.item;
async function mount(extra,readonly=false,originalProvider=()=>dto.original){const calls=[],drafts=new Map(),c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const request=async o=>{calls.push(o);if(o.action==='fund_view')return {fund_view:{accounts:[{account:{id:account,platform:'southern',label:'synthetic adjudication account',created_ms:1},profile:dto.current_profile}],platforms:[],files:[]}};
 if(o.action==='fund_pending_source_page')return {fund_pending_source_page:dto.source_page};
 if(o.action==='fund_pending_source_original'){assert.equal(o.profile_id,dto.preview.draft.profile_id);assert.equal(o.id,dto.preview.draft.source_receipt_id);assert.equal(o.account,account);return {fund_account_original:originalProvider()}}
 return extra(o)};
 await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(id,state)=>state?drafts.set(id,state):drafts.delete(id)},h(FundPanel,{readonly,request}))));
 if(!readonly)await change(c,'本地基金账户',account);
 return {c,calls,drafts,close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
async function choose(c){await change(c,'申购历史配置ID',dto.old_profile.id);await click(c,'读取待确认申购来源历史');await click(c,'审阅采用此申购来源 '+source.receipt.id);await click(c,'读取裁决所选收据原件');if(c.querySelector('[aria-label="本人选择原件"]'))await click(c,'返回本人来源选择');await change(c,'本人申购来源选择理由',dto.preview.draft.reason)}
async function preview(c){await choose(c);await click(c,'预览本人申购来源选择')}
test('normal parent chooses audited old receipt without switching writing profile; explicit confirmation and complete source set',async()=>{
 const {c,calls,drafts,close}=await mount(async o=>{if(o.action==='fund_pending_adjudication_prepare'){assert.deepEqual(o.draft,dto.preview.draft);return {fund_pending_adjudication_preview:dto.preview}}if(o.action==='fund_pending_adjudication_confirm'){assert.deepEqual(o.preview,dto.preview);assert.equal(o.confirmed,true);return {fund_pending_adjudication_receipt:dto.receipt}}throw Error('unexpected '+o.action)});
 try{await preview(c);assert.ok([...drafts.values()].some(s=>s.dirty));assert.match(c.textContent,/完整来源集合 · 2 条/);for(const r of dto.preview.sources)assert.ok(c.textContent.includes(r.receipt_sha256));assert.equal(c.querySelector('[aria-label="明确核对本人申购来源选择"]').checked,false);assert.equal(calls.some(o=>o.action==='fund_pending_adjudication_confirm'),false);
 await change(c,'本地基金账户','new');assert.ok(c.querySelector('[aria-label="基金草稿替换确认"]'));await click(c,'继续编辑当前基金草稿');assert.equal(c.querySelector('[aria-label="本人申购来源选择理由"]').value,dto.preview.draft.reason);
 await act(async()=>c.querySelector('[aria-label="明确核对本人申购来源选择"]').click());await click(c,'明确确认本人申购来源选择');assert.match(c.textContent,/本人选择已保存/);assert.equal(calls.some(o=>o.action==='fund_configure'),false);assert.equal(calls.some(o=>['fund_order_finish','confirm'].includes(o.action)),false);
 }finally{await close()}
});
test('lost confirm locks parent; incomplete or changed full content cannot unlock; exact stale receipt unlocks without retry',async()=>{
 let lookup={complete:false,item:null};const {c,calls,drafts,close}=await mount(async o=>{if(o.action==='fund_pending_adjudication_prepare')return {fund_pending_adjudication_preview:dto.preview};if(o.action==='fund_pending_adjudication_confirm')throw Error('response lost');if(o.action==='fund_pending_adjudication_by_id'){assert.deepEqual(o,{action:'fund_pending_adjudication_by_id',account,id:dto.preview.id});return {fund_pending_adjudication_lookup:lookup}}throw Error(o.action)});
 try{await preview(c);await act(async()=>c.querySelector('[aria-label="明确核对本人申购来源选择"]').click());await click(c,'明确确认本人申购来源选择');assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,true);assert.ok([...drafts.values()].some(s=>s.uncertain));await click(c,'核对本次本人申购来源选择');assert.match(c.textContent,/继续锁定/);
 lookup=structuredClone(dto.lookup);lookup.item.receipt.frozen.draft.reason+=' changed';await click(c,'核对本次本人申购来源选择');assert.match(c.textContent,/继续锁定/);assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,true);
 lookup=dto.stale_lookup;await click(c,'核对本次本人申购来源选择');assert.match(c.textContent,/精确本人选择已保存/);assert.match(c.textContent,/证据已变化/);assert.equal(calls.filter(o=>o.action==='fund_pending_adjudication_confirm').length,1);
 }finally{await close()}
});
test('complete absence preserves reason and selected source, revokes preview and never automatically resubmits',async()=>{
 const {c,calls,close}=await mount(async o=>o.action==='fund_pending_adjudication_prepare'?{fund_pending_adjudication_preview:dto.preview}:o.action==='fund_pending_adjudication_by_id'?{fund_pending_adjudication_lookup:dto.absent}:Promise.reject(Error('lost')));
 try{await preview(c);await act(async()=>c.querySelector('[aria-label="明确核对本人申购来源选择"]').click());await click(c,'明确确认本人申购来源选择');await click(c,'核对本次本人申购来源选择');assert.equal(c.querySelector('[aria-label="本人申购来源选择理由"]').value,dto.preview.draft.reason);assert.equal(c.querySelector('[aria-label="明确核对本人申购来源选择"]'),null);assert.match(c.textContent,/尚未保存/);assert.equal(calls.filter(o=>o.action==='fund_pending_adjudication_confirm').length,1)}finally{await close()}
});
test('readonly history retains opposing evidence-current choices and independent conflict; exact receipt original reads and stale layer',async()=>{
 let page=dto.page;const {c,calls,close}=await mount(async o=>{if(o.action==='fund_pending_adjudication_page'){assert.equal(o.account,account);return {fund_pending_adjudication_page:page}}throw Error(o.action)},true);
 try{await click(c,'读取本人申购来源选择历史');assert.equal(c.querySelectorAll('[data-adjudication-current="evidence_current"]').length,2);assert.equal(c.querySelector('[aria-label="本人申购来源选择理由"]'),null);assert.match(c.textContent,/不代表唯一当前采用权威/);const warnings=[...c.querySelectorAll('[role="alert"]')].filter(e=>e.textContent.includes('来源声明冲突'));assert.equal(warnings.length,2);assert.ok(warnings.every(e=>e.parentElement.tagName==='SECTION'));await click(c,'读取本人选择原件 '+dto.receipt.id);assert.ok(c.querySelector('[aria-label="本人选择历史原件"]'));assert.ok(c.textContent.includes(dto.original.document_sha256));await click(c,'返回本人来源选择');page=dto.stale_page;await click(c,'读取本人申购来源选择历史');assert.equal(c.querySelectorAll('[data-adjudication-current="stale"]').length,2);assert.match(c.textContent,/当前全部来源\s*3\s*条/);for(const r of dto.preview.sources)assert.ok(c.textContent.includes(r.receipt_sha256));assert.equal(calls.some(o=>o.action==='fund_pending_adjudication_prepare'),false)}finally{await close()}
});
test('prepare rejects wrong receipt scope, selected original SHA, duplicate/missing references and Number prefixes while preserving reason',async()=>{
 let value=dto.preview;const {c,close}=await mount(async o=>o.action==='fund_pending_adjudication_prepare'?{fund_pending_adjudication_preview:value}:Promise.reject(Error(o.action)));
 try{await choose(c);const mutations=[p=>p.draft.account='a'.repeat(32),p=>p.draft.profile_id=dto.current_profile.id,p=>p.draft.source_receipt_id='a'.repeat(32),p=>p.original_sha256='f'.repeat(64),p=>p.sources.push(p.sources[0]),p=>p.sources=p.sources.filter(s=>s.receipt_id!==p.draft.source_receipt_id),p=>p.sources=p.sources.filter(s=>s.receipt_id===p.draft.source_receipt_id),p=>p.sources[0].receipt_sha256='bad',p=>p.prefix.orders.facts=3,p=>p.reviewed_ms=Number(p.reviewed_ms),p=>p.cutoff_ms=null,p=>p.amount=null,p=>p.extra='unknown'];
 for(const mutate of mutations){value=structuredClone(dto.preview);mutate(value);await click(c,'预览本人申购来源选择');assert.match(c.textContent,/预览失败，输入保留/);assert.equal(c.querySelector('[aria-label="明确核对本人申购来源选择"]'),null);assert.equal(c.querySelector('[aria-label="本人申购来源选择理由"]').value,dto.preview.draft.reason)}
 value=dto.preview;await click(c,'预览本人申购来源选择');assert.ok(c.querySelector('[aria-label="明确核对本人申购来源选择"]'));await act(async()=>c.querySelector('[aria-label="明确核对本人申购来源选择"]').click());await change(c,'本人申购来源选择理由','reason edited');assert.equal(c.querySelector('[aria-label="明确核对本人申购来源选择"]'),null);
 }finally{await close()}
});
test('invalid history and fake evidence-current cannot replace valid page; precise wrong ID preserves it',async()=>{
 let value=dto.page,lookup=dto.lookup;const {c,close}=await mount(async o=>o.action==='fund_pending_adjudication_page'?{fund_pending_adjudication_page:value}:o.action==='fund_pending_adjudication_by_id'?{fund_pending_adjudication_lookup:lookup}:Promise.reject(Error(o.action)),true);
 try{await click(c,'读取本人申购来源选择历史');const ids=dto.page.rows.map(r=>r.receipt.id);
 const mutations=[p=>p.rows[0].receipt.frozen.draft.account='f'.repeat(32),p=>p.rows[0].current.prefix.orders.facts=3,p=>p.rows[0].current.agreement.source_count=1,p=>p.rows[0].current.agreement.amount_count=3,p=>p.rows[0].current.agreement.input_fingerprint='f'.repeat(64),p=>p.rows[0].current.status='unique_authority',p=>p.rows[0].receipt.frozen.sources[0].receipt_sha256='bad',p=>p.rows.push(p.rows[0]),p=>p.next_before=p.rows[0].receipt.id];
 for(const mutate of mutations){value=structuredClone(dto.page);mutate(value);await click(c,'读取本人申购来源选择历史');assert.match(c.textContent,/保留当前页/);for(const id of ids)assert.ok(c.querySelector(`[aria-label="本人选择结果 ${id}"]`))}
 value=structuredClone(dto.stale_page);value.rows[0].current.status='evidence_current';await click(c,'读取本人申购来源选择历史');assert.match(c.textContent,/保留当前页/);
 await change(c,'本人申购来源选择精确ID','0'.repeat(32));await click(c,'精确查询本人申购来源选择');assert.match(c.textContent,/精确查询失败/);for(const id of ids)assert.ok(c.querySelector(`[aria-label="本人选择结果 ${id}"]`));lookup=dto.absent;await click(c,'精确查询本人申购来源选择');assert.match(c.textContent,/未找到此本人选择/);
 }finally{await close()}
});
test('30 row cursor is explicit and account bound; back and duplicate-page protection preserve history',async()=>{
 // Synthetic pagination envelope reuses real Native semantic items; only record IDs vary.
 const rows=Array.from({length:30},(_,n)=>{const r=structuredClone(dto.page.rows[0]),id=(1000+n).toString(16).padStart(32,'0');r.receipt.id=id;r.receipt.frozen.id=id;return r});
 const cursor=rows.at(-1).receipt.id;let bad=false;const {c,calls,close}=await mount(async o=>{assert.equal(o.action,'fund_pending_adjudication_page');assert.equal(o.account,account);return {fund_pending_adjudication_page:bad?{rows,next_before:cursor}:o.before?{rows:[dto.page.rows[1]],next_before:null}:{rows,next_before:cursor}}},true);
 try{await click(c,'读取本人申购来源选择历史');assert.equal(c.querySelectorAll('[data-adjudication-current]').length,30);await click(c,'读取更早本人申购来源选择');assert.equal(calls.at(-1).before,cursor);assert.equal(c.querySelectorAll('[data-adjudication-current]').length,1);await click(c,'返回较新本人申购来源选择');assert.equal(calls.at(-1).before,null);bad=true;await click(c,'读取更早本人申购来源选择');assert.match(c.textContent,/保留当前页/);assert.equal(c.querySelectorAll('[data-adjudication-current]').length,30)}finally{await close()}
});
test('feature review describes low frequency adoption without claiming unique authority',async()=>{
 const {featureReviewCatalog}=await loader.ssrLoadModule('/src/featureReviewCatalog.ts');const feature=featureReviewCatalog.find(f=>f.id==='fund_pending_source');assert.match(feature.entry,/行内|来源历史行/);assert.match(feature.state,/完整来源引用/);assert.match(feature.state,/不代表唯一当前采用权威/);assert.match(feature.state,/完整不存在保留输入/);assert.match(feature.reason,/不新增导航或常驻按键/);
});
test('wrong receipt-bound original SHA or owner scope blocks preview; cancelling selection releases parent draft protection',async()=>{
 let value=structuredClone(dto.original);value.document_sha256='f'.repeat(64);const {c,calls,drafts,close}=await mount(async o=>Promise.reject(Error(o.action)),false,()=>value);
 try{await change(c,'申购历史配置ID',dto.old_profile.id);await click(c,'读取待确认申购来源历史');await click(c,'审阅采用此申购来源 '+source.receipt.id);await click(c,'读取裁决所选收据原件');if(c.querySelector('[aria-label="本人选择原件"]'))await click(c,'返回本人来源选择');assert.match(c.textContent,/原件读取失败/);await change(c,'本人申购来源选择理由',dto.preview.draft.reason);assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='预览本人申购来源选择').disabled,true);
 value=structuredClone(dto.original);value.scope.account_reference='f'.repeat(32);await click(c,'读取裁决所选收据原件');if(c.querySelector('[aria-label="本人选择原件"]'))await click(c,'返回本人来源选择');assert.match(c.textContent,/原件读取失败/);assert.equal(calls.some(o=>o.action==='fund_pending_adjudication_prepare'),false);await click(c,'取消本次本人申购来源选择草稿');assert.ok([...drafts.values()].every(s=>!s.dirty));await change(c,'本地基金账户','new');assert.equal(c.querySelector('[aria-label="基金草稿替换确认"]'),null);
 }finally{await close()}
});
