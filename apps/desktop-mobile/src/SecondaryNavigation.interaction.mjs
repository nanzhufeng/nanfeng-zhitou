import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://secondary.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const props={profile:{username:'secondary',email:'',device_id:'fixture',verified_ms:1},guest:true,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
async function click(root,selector){const e=root.querySelector(selector);assert.ok(e,selector);await act(async()=>{e.click();await new Promise(r=>setTimeout(r,35))})}
async function run(body){window.localStorage.clear();const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,20))});await body(host)}finally{await act(async()=>root.unmount());host.remove()}}
test('notification children return to the exact settings group and reading offset, then personal center',async()=>run(async host=>{
 await click(host,'.mobile-avatar');await click(host,'.personal-center-rows button:first-child');
 await click(host,'.settings-index-group:first-child > button:nth-of-type(3)');
 const main=host.querySelector('.investment-main');main.scrollTop=73;
 await click(host,'.notification-settings-entries > button:first-of-type');assert.equal(host.querySelector('.investment-workspace').dataset.page,'alerts');assert.equal(host.querySelector('.ordinary-watch-workspace').dataset.watchMode,'inbox');
 await click(host,'.secondary-workspace-page .workspace-page-heading > button');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'notifications');assert.equal(main.scrollTop,73);
 await click(host,'.notification-settings-entries > button:nth-of-type(2)');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');assert.equal(host.querySelector('.ordinary-watch-workspace').dataset.watchMode,'tasks');
 await click(host,'.secondary-workspace-page .workspace-page-heading > button');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'notifications');assert.equal(main.scrollTop,73);
 await click(host,'.settings-detail-heading > button');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');await click(host,'.settings-detail-heading > button');assert.ok(host.querySelector('[aria-label="个人中心"]'));
}));
test('personal reminder and task entrances return to the same personal page',async()=>run(async host=>{
 await click(host,'.mobile-avatar');await click(host,'.personal-quick-links > button:nth-child(2)');assert.equal(host.querySelector('.investment-workspace').dataset.page,'alerts');await click(host,'.secondary-workspace-page .workspace-page-heading > button');assert.ok(host.querySelector('[aria-label="个人中心"]'));
 await click(host,'.personal-center-rows > button:nth-child(2)');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');await click(host,'.secondary-workspace-page .workspace-page-heading > button');await click(host,'.personal-center-heading > button');assert.equal(host.querySelector('.personal-center-page'),null);assert.equal(host.querySelector('.investment-workspace').dataset.page,'overview');
}));
