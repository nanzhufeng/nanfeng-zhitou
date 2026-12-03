import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://back-fixture.local.invalid',settings:{enableJavaScriptEvaluation:true,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.MutationObserver=window.MutationObserver;globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);globalThis.getComputedStyle=window.getComputedStyle.bind(window);Object.defineProperty(globalThis,'localStorage',{value:window.localStorage,configurable:true});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,useState,useEffect}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({root:fileURLToPath(new URL('..',import.meta.url)),server:{middlewareMode:true,watch:null,hmr:{port:0,host:'127.0.0.1'}},appType:'custom'});
const {PersonalMenu}=await server.ssrLoadModule('/src/PersonalMenu.tsx');
const {AssetOverview}=await server.ssrLoadModule('/src/AssetOverview.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {useMobileBack}=await server.ssrLoadModule('/src/mobileBack.ts');
const source=readFileSync(new URL('../src-tauri/gen/android/app/src/main/java/com/nanzhufeng/zhitou/poc/WebViewBackNavigation.kt',import.meta.url),'utf8');
const dispatch=source.match(/const val DISPATCH = "([^"]+)"/)[1];
after(async()=>{await server.close();await window.happyDOM.close();});
async function mount(Component){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);await act(async()=>root.render(h(Component)));return{host,async close(){await act(async()=>root.unmount());host.remove();}};}
async function back(){let consumed;await act(async()=>{consumed=window.eval(dispatch);});return consumed;}
async function click(host,label){const button=[...host.querySelectorAll('button')].find(e=>e.getAttribute('aria-label')===label||e.textContent.trim()===label||[...e.querySelectorAll('strong,span')].some(n=>n.textContent.trim()===label));assert.ok(button,label);await act(async()=>button.click());}

test('native Back closes only the foremost personal/all menu, with no Escape broadcast',async()=>{
 let closes=0,lower=0,escapes=0;const escape=()=>escapes++;window.addEventListener('keydown',escape);
 function Harness(){const [page,setPage]=useState('all');useMobileBack(true,()=>lower++,0);return page?h(PersonalMenu,{page,username:'fixture',guest:true,onPage:setPage,onClose:()=>{closes++;setPage(null);},onNavigate(){}}):null;}
 const app=await mount(Harness);
 try{assert.ok(app.host.querySelector('[aria-label="全部功能"]'));assert.equal(await back(),true);assert.equal(closes,0);assert.ok(app.host.querySelector('[aria-label="个人中心"]'));assert.equal(app.host.querySelector('[aria-label="全部功能"]'),null);assert.equal(lower,0);assert.equal(escapes,0);assert.equal(await back(),true);assert.equal(closes,1);assert.equal(lower,0);assert.equal(escapes,0);assert.equal(app.host.querySelector('[aria-label="个人中心"]'),null);}
 finally{window.removeEventListener('keydown',escape);await app.close();}
 assert.equal(await back(),false,'unmounted UI must leave platform Back available');
});

test('native Back preserves an uncertain draft, opens existing protection and cancels only that confirmation',async()=>{
 let writes=0;
 function Pending({report}){useEffect(()=>report({dirty:true,uncertain:true,label:'原未知请求',recoveryPage:'holdings'}),[]);return h('div',{'aria-label':'原未确认草稿'},'必须保留的输入');}
 const props={profile:{username:'fixture',email:'fixture@local.invalid',device_id:'fixture',verified_ms:1},busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){writes++;},onRevoke(){writes++;},onSampleChange(){},onSaveSample(){writes++;},ledger:(page,navigate,report)=>h(Pending,{report})};
 const app=await mount(()=>h(InvestmentWorkspace,props));
 try{assert.equal(app.host.querySelector('[aria-label="原未确认草稿"]'),null,'financial module is lazy until its actual entry is opened');await click(app.host,'资产');assert.ok(app.host.querySelector('[aria-label="原未确认草稿"]'));assert.equal(await back(),true);assert.ok(app.host.querySelector('[aria-label="退出南枫智投"]'));assert.ok(app.host.textContent.includes('必须保留的输入'));assert.equal(writes,0);assert.equal(await back(),true);assert.equal(app.host.querySelector('[aria-label="退出南枫智投"]'),null);assert.ok(app.host.textContent.includes('必须保留的输入'));assert.equal(writes,0);}
 finally{await app.close();}
 assert.equal(await back(),false);
});

test('clean business root leaves platform Back available',async()=>{
 const props={profile:{username:'root',email:'',device_id:'fixture',verified_ms:1},guest:true,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
 const app=await mount(()=>h(InvestmentWorkspace,props));try{assert.equal(await back(),false);}finally{await app.close();}
});
