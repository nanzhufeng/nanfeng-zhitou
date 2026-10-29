import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {act,createElement} from 'react';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const browser=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
let root;
try{
 const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
 const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 const researchView=structuredClone(actual.ready.research_view);const original=researchView.facts.find(row=>row.kind==='original').fact;original.canonical_source={url:'https://example.com/handoff'};const originalFingerprint='d'.repeat(64);const links=[];let linkWrites=0;
 const insight={owner:actual.ready.research_view.scope.owner,draft:{id:'b'.repeat(32),title:'Synthetic market handoff',source_url:original.canonical_source.url,published_ms:Date.UTC(2026,9,14,8),observed_ms:Date.UTC(2026,9,15,8),viewpoint:'A hypothesis, never original text',confidence_pct:0,catalog:null,instrument:null,theme:null,supporting:'',opposing:'',potential_impact:''},recorded_ms:Date.UTC(2026,9,15,9),status:'observing'};
 const calls=[];
 browser.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  calls.push({command,action:args?.request?.operation?.action,namespace:args?.request?.namespace});
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
  if(command==='ordinary_backup_action')return {namespace:args.request.namespace,readonly:false,active:null,pending:false,workspaces:null};
  if(command==='ordinary_market_action'){
   const op=args.request.operation;
   if(op.security)assert.deepEqual(op.security,security,'complete current security declaration');
   if(op.action==='market_insight_link_original'){
    assert.equal(args.request.namespace,'guest');assert.equal(op.confirmed,true);assert.deepEqual(op.scope,original.scope);assert.equal(op.original_fingerprint,originalFingerprint);assert.equal(op.draft.insight_id,insight.draft.id);assert.equal(op.draft.original_id,original.id);
    linkWrites++;links.push({owner:original.scope.owner,draft:op.draft,linked_ms:Date.now(),security,original_scope:original.scope,original_fingerprint:originalFingerprint});throw Error('Synthetic lost association reply');
   }
   assert.equal(op.action,'market_insight_list');return {market_insights:args.request.namespace==='guest'?[insight]:[],market_insight_reviews:[],market_insight_original_links:args.request.namespace==='guest'?links:[],ordinary_originals:op.security?[{id:original.id,scope:original.scope,fingerprint:originalFingerprint,source_url:original.canonical_source.url,collected_ms:original.collected_ms}]:null};
  }
  if(command==='ordinary_security_overview')return {...actual.reopened,securities:actual.boot.securities};
  assert.equal(command,'ordinary_research_action','handoff must not request any identity/asset operation');
  const {namespace,operation,security:entry}=args.request;
  if(namespace!=='guest'){assert.equal(operation.action,'accounts');return {ordinary_securities:[]};}
  if(operation.action==='accounts')return entry?actual.boot:{ordinary_securities:[security]};
  if(operation.action==='research_view')return {research_view:researchView};
  if(operation.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};
  throw Error('Unexpected write or operation: '+operation.action);
 }};
 const host=document.createElement('div');document.body.append(host);root=createRoot(host);
 const props={guest:true,profile:{username:'guest',email:'',device_id:''},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}}};
 const tick=async()=>act(async()=>{await new Promise(r=>setTimeout(r,25))});
 const render=async extra=>{await act(async()=>root.render(createElement(InvestmentWorkspace,{...props,...extra})));await tick();};
 const visible=n=>!n.closest('[hidden],.workspace-panel-hidden');
 const click=async(label,scope=host)=>{const nodes=[...scope.querySelectorAll('button')].filter(n=>visible(n)&&n.textContent.trim()===label);assert.equal(nodes.length,1,label);assert.equal(nodes[0].disabled,false,label);await act(async()=>nodes[0].click());await tick();};
 const change=async(label,value)=>{const node=host.querySelector(`[aria-label="${label}"]`);assert.ok(node,label);await act(async()=>{const proto=node.tagName==='SELECT'?browser.HTMLSelectElement.prototype:node.tagName==='TEXTAREA'?browser.HTMLTextAreaElement.prototype:browser.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(node,value);node.dispatchEvent(new Event(node.tagName==='SELECT'?'change':'input',{bubbles:true}));});await tick();};
 const back=async()=>{const event=new Event('nanfeng:android-back',{cancelable:true});await act(async()=>window.dispatchEvent(event));await tick();return event.defaultPrevented;};
 await render();await act(async()=>host.querySelector('.mobile-bottom-nav button:nth-child(2)').click());await tick();
 await click('事件');await click('产业观察');await act(async()=>host.querySelector('.market-event-row').click());
 await click('带入公司研究');assert.equal(host.querySelector('.investment-workspace').dataset.page,'research');
 assert.match(host.querySelector('[aria-label="产业观察研究移交"]').textContent,/Synthetic market handoff/);
 assert.ok(host.querySelector('[aria-label="产业观察研究移交"]').textContent.includes(insight.draft.source_url));
 await act(async()=>host.querySelector('.mobile-bottom-nav button:first-child').click());await tick();
 assert.equal(await back(),false,'hidden research handoff does not intercept the homepage back');
 await act(async()=>host.querySelector('.mobile-bottom-nav button:nth-child(4)').click());await tick();
 assert.equal(await back(),true);assert.equal(host.querySelector('.investment-workspace').dataset.page,'market');assert.ok(host.querySelector('.market-event-detail'),'return preserves selected observation');
 await click('带入公司研究');await click('新建研究');await change('研究证券',actual.ready.research_view.scope.entity);
 assert.ok(host.querySelector('.market-original-links')&&visible(host.querySelector('.market-original-links')),'current-company original association is visible without creating or choosing a study');
 const candidate=actual.preview.research_preview.publication.frozen_candidate;
 await change('已有研究',`${candidate.thesis_id}:${candidate.branch}`);await click('按需编辑');
 const ancestors=[];for(let node=host.querySelector('[aria-label="本人原报告录入"]');node;node=node.parentElement?.closest('details'))ancestors.unshift(node);
 for(const details of ancestors)if(!details.open){await act(async()=>details.querySelector(':scope > summary').click());assert.equal(details.open,true,'open the actual report form through its disclosure');}
 await change('原报告正文','Existing human original text');await click('采用线索来源（不覆盖已输入正文）');
 assert.equal(host.querySelector('[aria-label="原报告来源"]').value,insight.draft.source_url);
 assert.equal(host.querySelector('[aria-label="原报告UTC发布时间"]').value,'2026-10-14T08:00');
 assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'Existing human original text');
 assert.equal(linkWrites,0,'source adoption never writes an association');
 const association=host.querySelector('[aria-label="线索与原文持久关联"]');assert.ok(association);assert.ok(!association.textContent.includes(original.id),'ordinary card hides raw IDs');
 await click('确认关联此原文',association);assert.equal(linkWrites,1);assert.match(association.textContent,/已关联，可追溯/);assert.match(association.textContent,/未重复写入/);assert.equal(association.querySelector('button'),null,'exact readback replaces the button after lost acknowledgement');
 assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'Existing human original text');
 assert.equal(await back(),true);assert.equal(host.querySelector('.investment-workspace').dataset.page,'research');
 assert.equal(await back(),true);assert.equal(host.querySelector('.investment-workspace').dataset.page,'market');
 assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'Existing human original text','ordinary navigation preserves research draft');
 assert.match(host.querySelector('.market-event-detail [aria-label="已关联观察原文"]')?.textContent??'',/Isolated ordinary research/,'return to observation reads the saved association');
 await render({guest:false,profile:{username:'another',email:'',device_id:''}});
 assert.equal(host.querySelector('[aria-label="产业观察研究移交"]'),null,'namespace change removes old source context');
 assert.ok(!calls.some(c=>/create|review|prepare|finish|publish/.test(c.action??'')),'handoff and explicit source adoption never save or publish research facts');
 console.log('PASS actual workspace: guest observation detail→research source handoff→back to same observation; exact URL/publication adoption preserves existing body; nested back retains draft; namespace isolation; scoped original link recovers lost acknowledgement without replay; no private commands or research fact writes');
}finally{if(root)await act(async()=>root.unmount());delete browser.__TAURI_INTERNALS__;delete globalThis.isTauri;await server.close();await browser.happyDOM.close();}
