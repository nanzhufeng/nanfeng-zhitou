import assert from 'node:assert/strict';
import {act,createElement} from 'react';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
let root;
try{
 const {OrdinaryMarketEvents}=await server.ssrLoadModule('/src/OrdinaryMarketEvents.tsx');
 const host=document.createElement('div');document.body.append(host);root=createRoot(host);
 let items=[],reviews=[],creates=0,loseReceipt=true,unclear=false,queued=null,dirty=false,uncertain=false;
 const snapshot=()=>structuredClone({market_insights:items,market_insight_reviews:reviews,market_insight_original_links:[]});
 const request=async operation=>{
  if(operation.action==='market_insight_list')return snapshot();
  if(operation.action==='market_insight_create'){
   if(unclear){creates++;queued={owner:'a'.repeat(32),draft:operation.draft,recorded_ms:Date.now(),status:'observing'};throw new Error('Unresolved transport response');}
   creates++;items.push({owner:'a'.repeat(32),draft:operation.draft,recorded_ms:Date.now(),status:'observing'});
   if(loseReceipt){loseReceipt=false;throw new Error('Lost transport response after commit');}
  }else if(operation.action==='market_insight_review'){
   const item=items.find(i=>i.draft.id===operation.draft.insight_id);
   assert.equal(item.status,operation.draft.expected_status);
   reviews.push({owner:item.owner,draft:operation.draft,recorded_ms:Date.now()});item.status=operation.draft.status;
  }else throw new Error('Unexpected action');
  return snapshot();
 };
 const onDraftChange=value=>{dirty=value},onUncertainChange=value=>{uncertain=value};
 const render=active=>act(async()=>root.render(createElement(OrdinaryMarketEvents,{namespace:'guest',active,onSources:()=>{},request,onDraftChange,onUncertainChange})));
 const visible=node=>!node.closest('[hidden]');
 const click=async text=>{const nodes=[...host.querySelectorAll('button')].filter(n=>visible(n)&&n.textContent.trim()===text);assert.equal(nodes.length,1,text);assert.equal(nodes[0].disabled,false,text);await act(async()=>nodes[0].click());};
 const change=async(selector,value)=>act(async()=>{const node=host.querySelector(selector);assert.ok(node,selector);const proto=node.tagName==='TEXTAREA'?browser.HTMLTextAreaElement.prototype:node.tagName==='SELECT'?browser.HTMLSelectElement.prototype:browser.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(node,value);node.dispatchEvent(new Event(node.tagName==='SELECT'?'change':'input',{bubbles:true}));});
 const submit=async selector=>act(async()=>host.querySelector(selector).dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
 const back=async()=>{const event=new Event('nanfeng:android-back',{cancelable:true});await act(async()=>window.dispatchEvent(event));return event.defaultPrevented;};
 await render(true);await click('产业观察');assert.match(host.textContent,/当前筛选没有观察记录/);
 await click('新建观察');await change('.market-insight-form input[maxlength="160"]','Synthetic observation');
 assert.equal(dirty,true,'workspace receives draft protection state');
 await change('.market-insight-form input[type=url]','https://example.com/observation');
 await change('.market-insight-form textarea','Synthetic viewpoint');await change('.market-insight-form input[inputmode=numeric]','0');
 assert.equal(await back(),true);assert.equal(host.querySelector('.market-insight-form input[maxlength="160"]').value,'Synthetic observation','back keeps draft');
 await click('新建观察');await submit('.market-insight-form');
 assert.equal(creates,1,'lost receipt reconciles without duplicate submission');assert.equal(items.length,1);
 assert.equal(host.querySelector('.market-insight-form input[maxlength="160"]').value,'','exact receipt clears saved draft');
 assert.equal(dirty,false);assert.equal(uncertain,false);
 await click('返回观察');await act(async()=>host.querySelector('.market-event-row').click());
 assert.match(host.querySelector('dl').textContent,/0%/);
 await click('人工修订状态');await change('.market-insight-review textarea','New evidence needs verification');await submit('.market-insight-review');
 assert.equal(items[0].status,'verifying');assert.equal(reviews.length,1);assert.match(host.querySelector('.market-observation-history').textContent,/New evidence needs verification/);
 assert.equal(await back(),true);await render(false);assert.equal(await back(),false,'hidden page does not intercept');
 await act(async()=>root.unmount());root=createRoot(host);await render(true);await click('产业观察');
 assert.equal(host.querySelectorAll('.market-event-row').length,1,'remount reads saved service record');assert.match(host.querySelector('.market-event-row').textContent,/验证中/);
 unclear=true;await click('新建观察');await change('.market-insight-form input[maxlength="160"]','Unresolved observation');await change('.market-insight-form input[type=url]','https://example.com/unresolved');await change('.market-insight-form textarea','Unresolved viewpoint');await submit('.market-insight-form');
 assert.equal(uncertain,true);assert.equal(dirty,true);assert.equal(host.querySelector('.market-insight-form button[type=submit]').disabled,true);
 await click('返回观察');assert.equal(creates,2);items.push(queued);await click('重新读取');
 assert.equal(uncertain,false,'uncertain operation can still reread and reconcile');assert.equal(dirty,false);assert.equal(creates,2,'reread never resubmits');
 await act(async()=>root.unmount());root=createRoot(host);let restoredReads=0,restoreWrites=0;
 const restoredRequest=async operation=>{if(operation.action!=='market_insight_list'){restoreWrites++;throw Error('Forbidden restore write');}restoredReads++;return {market_insights:[{...items[0],draft:{...items[0].draft,title:'Restored observation only'}}],market_insight_reviews:[],market_insight_original_links:[]};};
 const renderRestored=async known=>act(async()=>{root.render(createElement(OrdinaryMarketEvents,{namespace:'guest',active:true,readonly:true,sourceKnown:known,sourceId:'restored-workspace',request:restoredRequest,onSources(){}}));await new Promise(r=>setTimeout(r,10));});
 await renderRestored(false);assert.equal(restoredReads,0,'unknown source must not read current observations');assert.match(host.textContent,/来源尚未核对/);
 await renderRestored(true);await click('产业观察');assert.equal(restoredReads,1);assert.match(host.querySelector('.market-event-row').textContent,/Restored observation only/);assert.match(host.textContent,/只读恢复观察/);
 const create=[...host.querySelectorAll('button')].find(e=>e.textContent.trim()==='新建观察');assert.equal(create.disabled,true);await act(async()=>create.click());assert.equal(restoreWrites,0);assert.equal(creates,2,'readonly source never replays current writes');
 console.log('PASS ordinary observation: guest read/create/review/reopen, original editor, zero confidence, draft-preserving back, hidden-page isolation, exact lost-receipt reconciliation without duplicate writes');
}finally{if(root)await act(async()=>root.unmount());await server.close();await browser.happyDOM.close();}
