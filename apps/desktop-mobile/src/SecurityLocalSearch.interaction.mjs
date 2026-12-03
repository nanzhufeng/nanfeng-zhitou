import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://local-search.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','Event','Node','ResizeObserver','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {SecuritySearchAdd}=await server.ssrLoadModule('/src/SecuritySearchAdd.tsx');
// Exact declarations from the existing original Android catalog, no invented financial records.
const catalog=JSON.parse(readFileSync(new URL('./fixtures/ordinary-search/android-catalog-20261107.json',import.meta.url),'utf8'));
const microsoft=catalog.ordinary_securities.find(x=>x.symbol==='MSFT');
const alibaba=catalog.ordinary_securities.find(x=>x.symbol==='9988.HK');
after(async()=>{await server.close();await browser.happyDOM.close()});
const pause=ms=>new Promise(r=>setTimeout(r,ms));
const visibleRows=host=>[...host.querySelectorAll('.security-search-results article')].filter(e=>!e.closest('[hidden]'));
async function mount(invoke,namespace='guest'){
 browser.localStorage.clear();globalThis.isTauri=true;browser.__TAURI_INTERNALS__={invoke};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),opened=[],added=[];
 let props={namespace,active:true,entries:[],disabled:false,onOpen:e=>opened.push(e),onAdd:async e=>{added.push(e);return true},onClose(){}};
 const render=async patch=>{props={...props,...patch};await act(async()=>{root.render(h(SecuritySearchAdd,props));await pause(20)})};
 const query=async value=>{await act(async()=>{const e=host.querySelector('input');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));});await act(async()=>pause(360));};
 await render({});return {host,opened,added,render,query,close:async()=>{await act(async()=>root.unmount());host.remove();delete browser.__TAURI_INTERNALS__;delete globalThis.isTauri;}};
}
test('offline existing company opens exact local identity without adding it or waiting for remote search',async()=>{
 const t=await mount(async(command,args)=>{if(command==='ordinary_research_action'&&args.request.operation.action==='accounts')return catalog;throw Error('offline')});
 try{await t.query('MSFT');assert.equal(visibleRows(t.host).length,1,'stored Microsoft remains searchable offline');assert.equal(visibleRows(t.host)[0].dataset.searchSymbol,'MSFT');await act(async()=>t.host.querySelector('button[aria-label="查看行情 MSFT · 微软"]').click());assert.deepEqual(t.opened,[microsoft]);assert.deepEqual(t.added,[]);
  await t.query('微软');assert.equal(visibleRows(t.host).length,1);await t.query('microsoft');assert.equal(visibleRows(t.host).length,1);await t.query('09988');assert.equal(visibleRows(t.host)[0]?.dataset.searchSymbol,'9988.HK');
  await t.query('not-stored-anywhere');assert.equal(visibleRows(t.host).length,0);assert.match(t.host.textContent,/offline|搜索.*不可用/);
 }finally{await t.close()}
});
test('network results merge without duplicate identities and local read failure does not suppress provider rows',async()=>{
 const wire='{"QuotationCodeTable":{"Status":0,"Data":[{"Code":"MSFT","Name":"微软","PinYin":"WF","ID":"MSFT","MktNum":"105","SecurityTypeName":"美股","Classify":"UsStock","UnifiedCode":"MSFT","InnerCode":"MSFT"}]}}';
 let localFails=false;const t=await mount(async(command,args)=>{if(command==='ordinary_research_action'){if(localFails)throw Error('local unavailable');return catalog;}if(command==='public_market_request'&&args.request.action==='search')return {body:wire,fetchedMs:Date.now()};throw Error('no quote');});
 try{await t.query('MSFT');assert.equal(visibleRows(t.host).length,1);localFails=true;await t.render({active:false});await t.render({active:true});await t.query('MSFT');assert.equal(visibleRows(t.host).length,1,'provider remains usable when local catalog fails');}finally{await t.close()}
});
test('late local directory cannot cross namespace or hidden search',async()=>{
 let release;const held=new Promise(r=>release=r);const t=await mount(async(command,args)=>{if(command==='ordinary_research_action')return args.request.namespace==='guest'?held:{ordinary_securities:[alibaba]};throw Error('offline')});
 try{await t.query('微软');await t.render({namespace:'another-local-source'});await t.query('微软');await act(async()=>{release(catalog);await pause(30)});assert.equal(visibleRows(t.host).length,0);await t.query('阿里');assert.equal(visibleRows(t.host).length,1);await t.render({active:false});assert.equal(visibleRows(t.host).length,0);}finally{release(catalog);await t.close()}
});
test('stored result is usable while provider request remains unresolved, and absent source never reads a guest catalog',async()=>{
 let release;const pending=new Promise(r=>release=r),calls=[];
 const t=await mount(async(command,args)=>{calls.push({command,args});if(command==='ordinary_research_action')return catalog;if(command==='public_market_request'&&args.request.action==='search')return pending;throw Error('quotes unavailable')});
 try{await t.query('微');assert.equal(visibleRows(t.host).length,1);assert.doesNotMatch(t.host.textContent,/正在搜索/);await t.render({namespace:undefined});assert.equal(visibleRows(t.host).length,0);assert.equal(calls.filter(c=>c.command==='ordinary_research_action'&&c.args.request.namespace===undefined).length,0);}finally{release({body:'{"QuotationCodeTable":{"Status":0,"Data":[]}}',fetchedMs:Date.now()});await t.close()}
});
test('malformed local declarations do not create usable company identities',async()=>{
 const t=await mount(async command=>{if(command==='ordinary_research_action')return {ordinary_securities:[{...microsoft,currency:'HKD'}]};throw Error('offline')});
 try{await t.query('微软');assert.equal(visibleRows(t.host).length,0);assert.deepEqual(t.opened,[]);}finally{await t.close()}
});
