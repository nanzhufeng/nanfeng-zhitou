import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const actual=JSON.parse(readFileSync(process.env.NF_G16_IDENTITY_CACHE_ACTUAL,'utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {Identity}=await server.ssrLoadModule('/src/Identity.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('actual cached profile feedback stays visible in original identity entry without unlocking finance',async()=>{
  const requests=[];const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
    if(command==='build_capabilities')return {identity:true,foundationProbe:false};
    if(command==='identity_service_status')return 'ready';
    if(command==='identity_action'){requests.push(args.request);assert.deepEqual(args.request,{action:'boot'});throw actual.listError;}
    throw new Error('unexpected operation');
  }};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,30))});
    assert.ok(host.querySelector('.investment-workspace.is-guest'));assert.equal(host.querySelector('.workspace-ledger'),null);
    await act(async()=>host.querySelector('button[aria-label="设置"]').click());
    assert.ok([...host.querySelectorAll('[role="alert"]')].some(el=>el.textContent===actual.listError));
    assert.ok(host.querySelector('#identity-entry'));assert.ok(host.querySelector('input[autocomplete="username"]'));
    assert.doesNotMatch(host.textContent,/synthetic-private|synthetic-never-return-token|C:\/private|已登录|登录成功/);
    assert.deepEqual(requests,[{action:'boot'}]);
  }finally{await act(async()=>root.unmount());host.remove()}
});
