import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const receiptPath=process.env.NANFENG_RESEARCH_DIRECTORY_RECEIPT??'../../.runtime/android-identity-qa/research-ordinary-native.json';
const original=JSON.parse(readFileSync(receiptPath,'utf8'));
const window=new Window({url:'http://directory.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchCompanyDirectory}=await server.ssrLoadModule('/src/ResearchCompanyDirectory.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('company directory has no company/fund toggle and never reads fund records',async()=>{
 const stock=original.boot.securities[0],fund={...stock,instrument:'isolated-fund',symbol:'FUNDQA',name:'保留的基金资料',kind:'etf'};
 const declaration=s=>({id:`${s.venue}:${s.symbol}:${s.currency}:${s.kind}`,...s}),securities=[stock,fund],before=JSON.stringify(securities),calls=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{calls.push({command,security:args.request.security});assert.equal(command,'ordinary_security_overview');assert.equal(args.request.security.kind,'stock');return {...original.reopened,securities:[stock]};}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>{root.render(h(ResearchCompanyDirectory,{namespace:'guest',securities,mapping:new Map(securities.map(s=>[s.instrument,declaration(s)])),active:true,onOpen(){}}));});
  assert.equal(calls.length,1);assert.equal(host.querySelector('[aria-label="研究对象类型"]'),null);assert.equal(host.querySelectorAll('.research-directory-row').length,1);assert.doesNotMatch(host.textContent,/保留的基金资料/);assert.equal(host.querySelector('[role="columnheader"]').textContent,'公司');assert.equal(JSON.stringify(securities),before);
 }finally{await act(async()=>root.unmount());host.remove();}
});
test('returning to the same research directory keeps rows during refresh and failure, but scope changes clear them and ignore late results',async()=>{
 const before=JSON.stringify(original),security=original.boot.securities[0];
 const entry={id:`${security.venue}:${security.symbol}:${security.currency}:${security.kind}`,symbol:security.symbol,name:security.name,venue:security.venue,currency:security.currency,kind:security.kind,changed_ms:1};
 const mapping=new Map([[security.instrument,entry]]),pending=[],calls=[];
 window.__TAURI_INTERNALS__={invoke:(command,args)=>{calls.push({command,args});return new Promise((resolve,reject)=>pending.push({resolve,reject}));}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 let namespace='guest',active=true,currentMapping=mapping;
 const render=()=>act(async()=>{root.render(h(ResearchCompanyDirectory,{namespace,securities:[security],mapping:currentMapping,active,onOpen(){}}));});
 const row=()=>host.querySelector('.research-directory-row');
 const settle=async(mode='resolve')=>{const request=pending.shift();assert.ok(request);await act(async()=>{if(mode==='reject')request.reject(Error('isolated read failure'));else request.resolve({...original.reopened,securities:[security]});});};
 try{
  await render();assert.equal(row(),null);assert.equal(host.querySelector('[aria-busy]').getAttribute('aria-busy'),'true');
  await settle();assert.ok(row());const title=row().querySelector('.research-topic strong').textContent;assert.ok(title);
  const recent=row().querySelector('.research-directory-date').title;
  assert.ok(recent);
  active=false;await render();active=true;await render();
  assert.ok(row(),'refresh must not blank the directory and collapse its rows');
  assert.equal(row().querySelector('.research-topic strong').textContent,title);
  assert.equal(row().querySelector('.research-directory-date').title,recent);
  await settle('reject');assert.equal(row().querySelector('.research-topic strong').textContent,title);
  assert.match(row().textContent,/待重读/);assert.match(row().textContent,/上次/);
  active=false;await render();active=true;await render();assert.ok(row());
  namespace='account:other';await render();assert.equal(row(),null,'another owner must never see the previous directory');
  await settle();assert.equal(row(),null,'late previous-owner response must be ignored');
  await settle('reject');assert.match(row().textContent,/读取失败/);assert.doesNotMatch(row().textContent,new RegExp(title.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')));
  namespace='guest';await render();await settle();assert.equal(row().querySelector('.research-topic strong').textContent,title);
  currentMapping=new Map([[security.instrument,{...entry,name:'另一份声明'}]]);await render();assert.equal(row(),null,'a changed declaration cannot reuse old rows even when Native IDs match');
  await settle('reject');assert.equal(JSON.stringify(original),before);assert.ok(calls.every(c=>c.command==='ordinary_security_overview'));
 }finally{await act(async()=>root.unmount());host.remove();}
});
