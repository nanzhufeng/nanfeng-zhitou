import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const modules={};
for(const name of ['MarketToolRegistry','MarketInsightPanel','MarketReviewPanel','JournalDraftState','WorkspacePanel'])modules[name]=await server.ssrLoadModule('/src/'+name+'.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const change=async(e,value)=>{assert.ok(e);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})};
function fixture(){const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};return {c,states,dirty:()=>[...states.values()].some(s=>s.dirty),uncertain:()=>[...states.values()].some(s=>s.uncertain),render:(form)=>act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},form))),click:async text=>act(async()=>{const b=[...c.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.textContent)===text);assert.ok(b,text);assert.equal(b.disabled,false,text);b.click()}),close:async()=>{await act(async()=>root.unmount());assert.equal(states.size,0);c.remove()}}}
test('market tool draft stays registered and unchanged across ordinary reads and unknown save receipts',async()=>{
 const f=fixture();let submitted,writes=0,mode='empty';
 const request=async o=>{if(o.action==='market_tool_save'){submitted={...o.draft};writes++;throw Error('lost receipt')};return {market_tool_notes:mode==='empty'?[]:[{...submitted,owner:'owner',revision:submitted.expected_revision+1,updated_ms:100,last_health_check_ms:null,...(mode==='wrong'?{note:'different'}:{})}]}};
 const render=active=>f.render(h(modules.MarketToolRegistry.MarketToolRegistry,{active,request}));
 try{await render(true);assert.equal(f.dirty(),false);await f.click('登记本人使用情况');await change(f.c.querySelector('textarea'),'keep original');assert.equal(f.dirty(),true);
 await f.click('重新读取本地登记');assert.equal(f.c.querySelector('textarea').value,'keep original');
 await render(false);await render(true);assert.equal(f.c.querySelector('textarea').value,'keep original');assert.equal(f.dirty(),true);
 await act(async()=>f.c.querySelector('form').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));assert.equal(writes,1);assert.equal(f.uncertain(),true);
 await render(false);await render(true);assert.equal(f.uncertain(),true);assert.equal(f.c.querySelector('textarea').value,'keep original');
 mode='wrong';await f.click('重新读取本地登记');assert.equal(f.uncertain(),true);assert.equal(f.c.querySelector('textarea').value,'keep original');
 mode='match';await f.click('重新读取本地登记');assert.equal(f.uncertain(),false);assert.equal(f.dirty(),false);assert.equal(f.c.querySelector('form'),null);assert.equal(writes,1);
 await f.click('登记本人使用情况');await change(f.c.querySelector('textarea'),'cancel this');await f.click('取消');assert.equal(f.dirty(),false);
 }finally{await f.close()}
});
test('market insight candidate and original status revision register all editable drafts',async()=>{
 const f=fixture(),original={owner:'owner',draft:{id:'original',title:'saved'},recorded_ms:100,status:'observing'};
 const request=async()=>({market_insights:[original],market_insight_reviews:[],market_insight_original_links:[]});
 try{await f.render(h(modules.MarketInsightPanel.MarketInsightPanel,{active:true,readonly:false,securities:[],request}));assert.equal(f.dirty(),false);
 const inputs=[...f.c.querySelector('.market-insight-form').querySelectorAll('input,textarea')];
 for(const input of inputs){const value=input.value;await change(input,input.type==='datetime-local'?'2026-10-01T10:01':'draft');assert.equal(f.dirty(),true,input.parentElement.textContent);await change(input,value);assert.equal(f.dirty(),false)}
 await f.click('人工修订状态');assert.equal(f.dirty(),true);await change(f.c.querySelector('.market-insight-review textarea'),'keep reason');await f.click('重读本地线索');assert.equal(f.c.querySelector('.market-insight-review textarea').value,'keep reason');await f.click('取消');assert.equal(f.dirty(),false);
 }finally{await f.close()}
});
test('market evidence preview cancellation preserves reason and unknown confirmation remains protected',async()=>{
 const f=fixture();const evidence={input:{request:{id:'input',source:{name:'synthetic'}},raw:[],raw_sha256:'hash',issues:[]},decisions:[],excluded:false};
 const decision={id:'decision',input_id:'input',raw_sha256:'hash',choice:'exclude',reason:'original reason',recorded_ms:100,confirmed_by:'owner',previous:null};let confirms=0;
 const request=async o=>{if(o.action==='market_review_prepare')return {market_review_preview:{decision,input:evidence.input}};if(o.action==='market_review_cancel')return {};if(o.action==='market_review_confirm'){confirms++;return undefined};throw Error(o.action)};
 try{await f.render(h(modules.MarketReviewPanel.MarketReviewPanel,{evidence,readonly:false,busy:false,request,refresh:async()=>{}}));await change(f.c.querySelector('input'),'original reason');assert.equal(f.dirty(),true);await f.click('预览排除此精确输入');await f.click('取消市场证据预览');assert.equal(f.c.querySelector('input').value,'original reason');assert.equal(f.dirty(),true);
 await f.click('预览排除此精确输入');await act(async()=>f.c.querySelector('input[type="checkbox"]').click());await f.click('明确确认市场证据决定');assert.equal(confirms,1);assert.equal(f.uncertain(),true);assert.equal(f.c.querySelector('input').value,'original reason');
 }finally{await f.close()}
});
test('market insight lost receipt cannot be cleared by same ID with wrong fields or owner',async()=>{
 const f=fixture();let submitted,writes=0,mode='absent';const original={owner:'owner',draft:{id:'original',title:'saved'},recorded_ms:100,status:'observing'};
 const list=()=>({market_insights:[original,...(mode==='absent'?[]:[{owner:mode==='owner'?'other-owner':'owner',draft:{...submitted,...(mode==='fields'?{viewpoint:'different'}:{})},recorded_ms:101,...(mode==='missing-status'?{}:{status:mode==='status'?'invalid':'observing'})}])],market_insight_reviews:[],market_insight_original_links:[]});
 const request=async o=>{if(o.action==='market_insight_create'){writes++;submitted={...o.draft};throw Error('lost receipt')}return list()};
 const render=active=>f.render(h(modules.MarketInsightPanel.MarketInsightPanel,{active,readonly:false,securities:[],request}));
 try{await render(true);const form=f.c.querySelector('.market-insight-form');await change(form.querySelector('input'),'candidate');await change(form.querySelector('input[type="url"]'),'https://example.invalid/source');await change(form.querySelector('textarea'),'original viewpoint');
 await act(async()=>form.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));assert.equal(writes,1);assert.equal(f.uncertain(),true);assert.equal(form.querySelector('button').disabled,true);
 await render(false);await render(true);assert.equal(f.uncertain(),true);
 for(const wrong of ['fields','owner','missing-status','status']){mode=wrong;await f.click('重读本地线索');assert.equal(f.uncertain(),true);assert.equal(form.querySelector('textarea').value,'original viewpoint')}
 mode='match';await f.click('重读本地线索');assert.equal(f.uncertain(),false);assert.equal(f.dirty(),false);assert.equal(form.querySelector('textarea').value,'');assert.equal(writes,1);
 }finally{await f.close()}
});
test('market revision lost receipt requires the exact original owner and status transition',async()=>{
 const f=fixture();let submitted,writes=0,mode='absent';const original={owner:'owner',draft:{id:'original',title:'saved'},recorded_ms:100,status:'observing'};
 const request=async o=>{if(o.action==='market_insight_review'){submitted={...o.draft};writes++;throw Error('lost receipt')}return {market_insights:[original],market_insight_reviews:mode==='absent'?[]:[{owner:mode==='owner'?'other':'owner',draft:{...submitted,...(mode==='fields'?{status:'invalid'}:{})},recorded_ms:101}],market_insight_original_links:[]}};
 try{await f.render(h(modules.MarketInsightPanel.MarketInsightPanel,{active:true,readonly:false,securities:[],request}));await f.click('人工修订状态');await change(f.c.querySelector('.market-insight-review textarea'),'original reason');await f.click('保存修订');assert.equal(f.uncertain(),true);assert.equal(writes,1);
 for(const wrong of ['fields','owner']){mode=wrong;await f.click('重读本地线索');assert.equal(f.uncertain(),true);assert.equal(f.c.querySelector('.market-insight-review textarea').value,'original reason')}
 mode='match';await f.click('重读本地线索');assert.equal(f.uncertain(),false);assert.equal(f.dirty(),false);assert.equal(f.c.querySelector('.market-insight-review'),null);assert.equal(writes,1);
 }finally{await f.close()}
});
