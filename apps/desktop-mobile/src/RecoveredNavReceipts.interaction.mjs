import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {RecoveryPanel}=await server.ssrLoadModule('/src/RecoveryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('normal RecoveryPanel discovers NAV history without internal receipt IDs',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container),calls=[];
 try{
  await act(async()=>root.render(h(RecoveryPanel,{owner:'2'.repeat(32),candidate:'recovered-synthetic',blocked:false,request:async op=>{calls.push(op);throw Error('No Native list reply supplied by this structural test');}})));
  const section=container.querySelector('[aria-label="恢复库已归档NAV回执"]');
  assert.ok(section,'authenticated recovered workspace must expose NAV archive discovery');assert.equal(section.open,false);
  const button=[...section.querySelectorAll('button')].find(b=>b.textContent==='列出恢复库NAV回执');assert.ok(button);
  await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.deepEqual(calls,[{action:'broker_nav_recovered_list',after:null}]);
  assert.match(section.textContent,/未核实/);assert.equal(container.querySelector('[aria-label^="恢复NAV回执 "]'),null);
 }finally{await act(async()=>root.unmount());container.remove();}
});
