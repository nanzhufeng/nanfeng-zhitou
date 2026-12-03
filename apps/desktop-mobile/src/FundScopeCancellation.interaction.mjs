import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Explicit local DTOs; this exercises the production scope controller, not Native finance.
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPortfolioScopePanel}=await loader.ssrLoadModule('/src/FundPortfolioScopePanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
const button=(c,text)=>{const b=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);return b};
async function click(c,text){const b=button(c,text);assert.equal(b.disabled,false,text);await act(async()=>b.click())}
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))})}
async function mount(fault){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[],protections=[],selected=[];
 let preview,history={cash:[{id:'cash-local',label:'局部合成现金',currency:'CNY'}],groups:[],scopes:[]};
 const saved=()=>({id:preview.id,owner:'scope-local-owner',label:preview.draft.label,cash_accounts:preview.draft.cash_accounts,groups:[],reason:preview.draft.reason,confirmed_ms:1767657600001});
 const request=async o=>{calls.push(o);if(o.action==='summary_scope_prepare'){preview={id:'scope-local-preview',draft:structuredClone(o.draft),groups:[],input_fingerprint:'a'.repeat(64)};return {summary_scope_preview:preview}}if(o.action==='summary_scope_finish'){if(o.publish){if(fault==='publish-conflict')history.scopes=[{...saved(),reason:'异源理由'}];else if(fault!=='publish-missing')history.scopes=[saved()];if(fault==='publish-lost')throw Error('局部合成保存回包丢失');return {summary_scope:saved(),summary_scope_inventory:history}}if(fault==='missing')return {};if(fault==='malformed-cash')return {summary_scope_inventory:{...history,cash:[null]}};if(fault==='malformed-scope')return {summary_scope_inventory:{...history,scopes:[{id:preview.id}]}};if(fault==='published-field')return {summary_scope:saved(),summary_scope_inventory:history};if(fault==='conflict')return {summary_scope_inventory:{...history,scopes:[saved()]}};return {summary_scope_inventory:history}}return {summary_scope_inventory:history}};
 await act(async()=>root.render(h(FundPortfolioScopePanel,{readonly:false,scopeId:'',onSelect:id=>selected.push(id),onProtectionChange:v=>protections.push(v),request})));
 await click(c,'读取全部可选账户与持仓');await change(c,'统计范围名称','本轮范围');await change(c,'统计范围核对理由','局部合成核对');await act(async()=>c.querySelector('[aria-label="范围现金 cash-local"]').click());await click(c,'预览所选统计范围');
 return {c,calls,protections,selected,saved,setHistory:v=>{history=v},close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
for(const fault of ['missing','conflict','malformed-cash','malformed-scope','published-field'])test(`scope cancel ${fault} reply preserves original preview and ownership until authoritative reread`,async()=>{
 const f=await mount(fault);try{await click(f.c,'取消范围预览');assert.ok(f.c.querySelector('[aria-label="统计范围确认预览"]'),'取消缺字段或发布冲突不能丢失原预览');assert.equal(button(f.c,'确认保存统计范围').disabled,true);assert.equal(f.protections.at(-1),true);await click(f.c,'核对原统计范围预览');assert.equal(f.c.querySelector('[aria-label="统计范围确认预览"]'),null);assert.equal(f.c.querySelector('[aria-label="统计范围名称"]').value,'本轮范围');assert.equal(f.protections.at(-1),false);assert.equal(f.calls.filter(o=>o.action==='summary_scope_finish').length,1)}finally{await f.close()}
});
test('normal scope cancellation releases original ownership and keeps inputs',async()=>{const f=await mount('normal');try{await click(f.c,'取消范围预览');assert.equal(f.c.querySelector('[aria-label="统计范围确认预览"]'),null);assert.equal(f.c.querySelector('[aria-label="统计范围名称"]').value,'本轮范围');assert.equal(f.protections.at(-1),false)}finally{await f.close()}});

test('malformed scope recovery history preserves preview, protection and draft until a complete reread',async()=>{
 const f=await mount('missing');try{
  await click(f.c,'取消范围预览');f.setHistory({cash:[null],groups:[],scopes:[]});await click(f.c,'核对原统计范围预览');assert.ok(f.c.querySelector('[aria-label="统计范围确认预览"]'));assert.equal(f.protections.at(-1),true);assert.equal(button(f.c,'确认保存统计范围').disabled,true);
  f.setHistory({cash:[],groups:[],scopes:[]});await click(f.c,'核对原统计范围预览');assert.equal(f.c.querySelector('[aria-label="统计范围确认预览"]'),null);assert.equal(f.c.querySelector('[aria-label="统计范围名称"]').value,'本轮范围');assert.equal(f.protections.at(-1),false);
 }finally{await f.close()}
});

async function publish(f){await act(async()=>f.c.querySelector('[aria-label="统计范围确认预览"] input[type=checkbox]').click());await click(f.c,'确认保存统计范围')}
for(const fault of ['publish-missing','publish-conflict','publish-lost'])test(`scope ${fault} retains the exact draft and resolves only from authoritative matching history`,async()=>{
 const f=await mount(fault);try{await publish(f);assert.ok(f.c.querySelector('[aria-label="统计范围确认预览"]'));assert.equal(f.protections.at(-1),true);assert.deepEqual(f.selected,[]);
 if(fault!=='publish-lost'){await click(f.c,'核对原统计范围预览');if(fault==='publish-conflict'){assert.ok(f.c.querySelector('[aria-label="统计范围确认预览"]'));assert.equal(f.protections.at(-1),true)}else{assert.equal(f.c.querySelector('[aria-label="统计范围确认预览"]'),null);assert.equal(f.c.querySelector('[aria-label="统计范围名称"]').value,'本轮范围');assert.equal(f.protections.at(-1),false);return}}
 f.setHistory({cash:[],groups:[],scopes:[f.saved()]});await click(f.c,'核对原统计范围预览');assert.equal(f.c.querySelector('[aria-label="统计范围确认预览"]'),null);assert.deepEqual(f.selected,['scope-local-preview']);assert.equal(f.protections.at(-1),false);assert.equal(f.calls.filter(o=>o.action==='summary_scope_finish').length,1)
 }finally{await f.close()}
});
test('normal scope publication selects only the exact reread version and releases protection',async()=>{const f=await mount('normal');try{await publish(f);assert.equal(f.c.querySelector('[aria-label="统计范围确认预览"]'),null);assert.deepEqual(f.selected,['scope-local-preview']);assert.equal(f.protections.at(-1),false)}finally{await f.close()}});
