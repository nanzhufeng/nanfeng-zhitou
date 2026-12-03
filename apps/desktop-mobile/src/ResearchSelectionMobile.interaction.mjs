import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync(process.env.NANFENG_RESEARCH_NATIVE_RECEIPT??new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8'));
const security=actual.security??{id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
// happy-dom 20.14.5 starts MediaQueryList listener state at false and loses
// listener identity across queries. Model browser change semantics explicitly.
let viewportWidth=420,coarsePointer=false;
Object.defineProperty(globalThis,'innerWidth',{get:()=>window.innerWidth,configurable:true});
Object.defineProperty(globalThis,'innerHeight',{get:()=>window.innerHeight,configurable:true});
const mediaLists=new Set();
window.matchMedia=query=>{
 const list=new window.EventTarget();
 Object.defineProperties(list,{media:{value:query},matches:{get:()=>query==='(max-width: 900px)'?viewportWidth<=900:query==='(pointer: coarse)'?coarsePointer:false}});
 mediaLists.add(list);return list;
};
function viewport(width,coarse=false){
 const previous=new Map([...mediaLists].map(list=>[list,list.matches]));
 viewportWidth=width;coarsePointer=coarse;
 window.happyDOM.setViewport({width,height:900});
 for(const list of mediaLists)if(list.matches!==previous.get(list))list.dispatchEvent(new window.Event('change'));
}
viewport(420);
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
const browserErrors=[];
window.addEventListener('error',event=>browserErrors.push(String(event.error??event.message)));
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
const {ResearchSelect}=await server.ssrLoadModule('/src/ResearchSelect.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const pause=()=>new Promise(r=>setTimeout(r,15));
async function click(e){assert.ok(e,'accessible selection target exists');assert.equal(e.disabled,false);await act(async()=>{e.click();await pause()});}
async function key(e,k){await act(async()=>{e.dispatchEvent(new window.KeyboardEvent('keydown',{key:k,bubbles:true,cancelable:true}));await pause()});}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e);await act(async()=>{const proto=e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await pause()});}
test('mobile ordinary research selects real options through accessible controls, cancels without a read, and returns keyboard focus',async()=>{
 window.localStorage.clear();browserErrors.length=0;const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[],commands=[];let writes=0;
 globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  commands.push(command);assert.equal(args.request.namespace,'guest');
  if(command==='ordinary_security_overview'){assert.deepEqual(args.request.security,security);return actual.overview;}
  assert.equal(command,'ordinary_research_action');const op=args.request.operation;calls.push(op.action);
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
  if(op.action==='research_view')return {research_view:actual.reopened.research_view};
  if(op.action==='research_save'){assert.equal(op.authorized,true);writes++;throw Error('Synthetic unknown reply');}
  throw Error('Selection must never issue a write or identity request');
 }};
 try{
  await act(async()=>{root.render(h(OrdinaryResearch,{namespace:'guest',entries:[],onDraftChange(){},onWatchlist(){}}));await pause()});
   const newStudy=[...host.querySelectorAll('button')].find(e=>e.textContent==='新建研究'&&!e.closest('[hidden]'));await click(newStudy);
  let trigger=host.querySelector('button[aria-label="研究证券"]');assert.ok(trigger,'mobile options must be exposed through an accessible trigger');
  await click(trigger);assert.equal(trigger.getAttribute('aria-expanded'),'true');
  let dialog=document.querySelector('dialog[aria-label="研究证券选项"]');assert.ok(dialog?.open);
  const rows=[...dialog.querySelectorAll('[role="option"]')];assert.equal(rows.length,2);assert.ok(rows[1].textContent.includes(security.symbol));
  const before=calls.length;await key(rows[0],'Escape');assert.equal(Boolean(document.querySelector('dialog')),false);assert.equal(calls.length,before);assert.equal(document.activeElement,trigger);
  await click(trigger);dialog=document.querySelector('dialog');await key(dialog.querySelector('[role="option"]'),'End');assert.ok(document.activeElement.textContent.includes(security.symbol));
  await click(document.activeElement);assert.equal(Boolean(document.querySelector('dialog')),false);assert.ok(host.querySelector('.research-scope-company').textContent.includes(security.symbol));assert.ok(calls.includes('research_view'));
  const study=host.querySelector('button[aria-label="已有研究"]');await click(study);dialog=document.querySelector('dialog');const saved=[...dialog.querySelectorAll('[role="option"]')][1];assert.ok(saved);await click(saved);
  assert.ok(host.querySelector('.research-reader'),'selected study renders the real reader');assert.equal(Boolean(document.querySelector('dialog')),false);
  const source=host.querySelector('[aria-label="筛选研究来源"]');assert.ok(source,'current source filter remains available');assert.equal(Boolean(document.querySelector('dialog')),false);assert.ok(calls.every(x=>['accounts','research_view'].includes(x)));
  await click([...host.querySelectorAll('button')].find(e=>e.textContent==='按需编辑'&&!e.closest('[hidden]')));
  for(const details of host.querySelectorAll('.research-editor-layer details'))await act(async()=>{details.open=true;details.dispatchEvent(new Event('toggle'));await pause()});
  await change(host,'候选研究标题','Synthetic accessible unsaved title');
  trigger=host.querySelector('button[aria-label="研究证券"]');await click(trigger);await act(async()=>{viewport(1200);await pause()});
  assert.ok(host.querySelector('select[aria-label="研究证券"]').selectedOptions[0].textContent.includes(security.symbol));
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Synthetic accessible unsaved title');
  await act(async()=>{viewport(420);await pause()});
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Synthetic accessible unsaved title');
  trigger=host.querySelector('button[aria-label="研究证券"]');
  await click(trigger);await click(document.querySelector('[role="option"]'));assert.ok(host.querySelector('[aria-label="研究草稿替换确认"]'));
  await click([...host.querySelectorAll('button')].find(e=>e.textContent==='继续编辑当前研究'));assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Synthetic accessible unsaved title');assert.ok(host.querySelector('.research-scope-company').textContent.includes(security.symbol));
  for(const [label,value] of Object.entries({'候选研究正文':'Synthetic unsaved public reasoning','候选研究时间范围':'30 days','候选价值驱动':'driver','候选关键假设':'assumption','候选风险':'risk','候选失效条件':'invalidation','候选催化剂':'catalyst','候选监控指标':'metric'}))await change(host,label,value);
  const evidence=actual.reopened.research_view.facts.find(e=>e.kind==='evidence');
  const stanceTrigger=host.querySelector('button[aria-label="候选证据立场 '+evidence.fact.id+'"]');assert.ok(stanceTrigger);
  await click(stanceTrigger);dialog=document.querySelector('dialog');assert.equal(dialog.querySelector('[aria-selected="true"]').textContent,'不引用');
  await key(dialog.querySelector('[role="option"]'),'Escape');assert.equal(stanceTrigger.textContent,'不引用');assert.equal(writes,0);
  await click(stanceTrigger);dialog=document.querySelector('dialog');await click([...dialog.querySelectorAll('[role="option"]')].find(e=>e.textContent==='中性'));assert.equal(stanceTrigger.textContent,'中性');assert.equal(writes,0);
  await click([...host.querySelectorAll('button')].find(e=>e.textContent==='生成研究候选待核对内容'));
  await click([...host.querySelectorAll('input[type="checkbox"]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')));
  await click([...host.querySelectorAll('button')].find(e=>e.textContent==='保存研究事实'));assert.equal(writes,1);
  const reads=calls.filter(e=>e==='research_view').length;await click(trigger);await click(document.querySelector('[role="option"]'));
  assert.ok(host.textContent.includes('研究保存状态待核对'));assert.equal(host.querySelector('[aria-label="研究草稿替换确认"]'),null);assert.equal(calls.filter(e=>e==='research_view').length,reads);assert.equal(writes,1);assert.ok(host.querySelector('.research-scope-company').textContent.includes(security.symbol));assert.equal(Boolean(document.querySelector('dialog')),false);
  assert.ok(commands.every(command=>['ordinary_research_action','ordinary_security_overview'].includes(command)),'ordinary research must not invoke identity or private finance');
  assert.deepEqual(browserErrors,[]);
 }finally{await act(async()=>{root.unmount();await pause()});host.remove();window.localStorage.clear();viewport(420)}
});
test('selection dismisses on outside or Android Back, closes when disabled, and retains ordinary desktop native semantics',async()=>{
 browserErrors.length=0;
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let changes=0;const children=[h('option',{key:'empty',value:''},'请选择'),h('option',{key:'saved',value:'saved'},'原研究')];
 const render=disabled=>root.render(h(ResearchSelect,{label:'研究选择',value:'saved',disabled,onValueChange(){changes++}},...children));
 try{
  await act(async()=>render(false));let trigger=host.querySelector('button');await click(trigger);
  await act(async()=>{document.querySelector('dialog').dispatchEvent(new window.MouseEvent('click',{bubbles:true,clientX:-1,clientY:-1}));await pause()});assert.equal(Boolean(document.querySelector('dialog')),false);assert.equal(changes,0);
  await click(trigger);await act(async()=>{window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}));await pause()});assert.equal(Boolean(document.querySelector('dialog')),false);assert.equal(document.activeElement,trigger);
  await click(trigger);await act(async()=>{render(true);await pause()});assert.equal(Boolean(document.querySelector('dialog')),false);assert.equal(trigger.disabled,true);assert.equal(changes,0);
  await act(async()=>{viewport(1200);render(false);await pause()});assert.equal(Boolean(host.querySelector('button')),false,'wide viewport must restore native select');assert.equal(host.querySelector('select').value,'saved');
  await act(async()=>{viewport(1200,true);await pause()});trigger=host.querySelector('button');assert.ok(trigger,'coarse pointer keeps accessible options on wide screens');
  await click(trigger);await act(async()=>{viewport(420,true);await pause()});assert.equal(Boolean(document.querySelector('dialog')),false);assert.equal(trigger.textContent,'原研究');assert.equal(changes,0);
  await click(trigger);await act(async()=>{viewport(1200,false);await pause()});assert.equal(Boolean(document.querySelector('dialog')),false);assert.equal(host.querySelector('select').value,'saved');assert.equal(changes,0);
  assert.deepEqual(browserErrors,[]);
 }finally{await act(async()=>root.unmount());host.remove();viewport(420)}
});
