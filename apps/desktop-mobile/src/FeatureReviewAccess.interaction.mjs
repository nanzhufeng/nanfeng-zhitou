import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://review-access.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FeatureReviewPanel}=await server.ssrLoadModule('/src/FeatureReviewPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const preferences={revision:4,feature_review:{funds:'defer'}};
test('locking clears private review drafts and an old save response cannot revive them after unlock',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let release,writes=0;
 const save=value=>{writes++;return new Promise(resolve=>release=()=>resolve({...value,revision:5}));};
 const render=(readOnly,prefs=preferences)=>act(async()=>root.render(h(FeatureReviewPanel,{preferences:prefs,readOnly,disabled:false,onSave:readOnly?undefined:save})));
 const choice=()=>host.querySelector('[aria-label="基金的审阅决定"]');
 try{
  await render(false);await act(async()=>{choice().value='keep';choice().dispatchEvent(new Event('change',{bubbles:true}));});
  await act(async()=>[...host.querySelectorAll('button')].find(e=>e.textContent==='保存功能审阅').click());assert.equal(writes,1);
  await render(true,null);assert.equal(choice(),null);assert.match(host.textContent,/只读/);
  await render(false);assert.equal(choice().value,'defer');await act(async()=>release());
  assert.equal(choice().value,'defer');assert.equal(host.querySelector('[role="status"]'),null);assert.equal(host.querySelector('[role="alert"]'),null);assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());host.remove();}
});
test('missing preferences clear private input and a new owner key cannot inherit a same-revision review',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const render=(key,prefs)=>act(async()=>root.render(h(FeatureReviewPanel,{key,preferences:prefs,disabled:false,onSave:async value=>({...value,revision:5})})));
 const choice=()=>host.querySelector('[aria-label="基金的审阅决定"]');
 try{
  await render('owner-a',preferences);await act(async()=>{choice().value='keep';choice().dispatchEvent(new Event('change',{bubbles:true}));});await render('owner-b',preferences);assert.equal(choice().value,'defer');
  await render('owner-b',null);assert.equal(choice().value,'');assert.equal(choice().closest('fieldset').disabled,true);
 }finally{await act(async()=>root.unmount());host.remove();}
});
