import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://secondary.local.invalid',settings:{enableJavaScriptEvaluation:true,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.MutationObserver=window.MutationObserver;globalThis.getComputedStyle=window.getComputedStyle.bind(window);Object.defineProperty(globalThis,'localStorage',{value:window.localStorage,configurable:true});
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({plugins:process.env.SETTINGS_BASELINE?[{name:'settings-baseline',enforce:'pre',load(id){const name=id.split('/').at(-1);if(['InvestmentWorkspace.tsx','SettingsIndex.tsx','PersonalMenu.tsx','NotificationSettingsView.tsx'].includes(name))return readFileSync('../../.runtime/mac-continuation/settings-consolidation-20261101/before/'+name,'utf8')}}]:[],server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const props={profile:{username:'secondary',email:'',device_id:'fixture',verified_ms:1},guest:true,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
async function click(root,selector){const e=root.querySelector(selector);assert.ok(e,selector+' '+root.innerHTML.slice(0,500));await act(async()=>{e.click();await new Promise(r=>setTimeout(r,35))})}
async function run(body,overrides={}){window.localStorage.clear();const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>{root.render(h(InvestmentWorkspace,{...props,...overrides}));await new Promise(r=>setTimeout(r,20))});await body(host)}finally{await act(async()=>root.unmount());host.remove()}}
const nativeDispatch=readFileSync(new URL('../src-tauri/gen/android/app/src/main/java/com/nanzhufeng/zhitou/poc/WebViewBackNavigation.kt',import.meta.url),'utf8').match(/const val DISPATCH = "([^"]+)"/)[1];
async function nativeBack(){let consumed;await act(async()=>{consumed=window.eval(nativeDispatch);await new Promise(r=>setTimeout(r,35))});assert.equal(consumed,true,'nested settings must consume native dispatch');}
async function settings(host){await click(host,'.investment-nav button:nth-child(4)');await click(host,'.mobile-avatar');await click(host,'.personal-center-rows button:first-child');}
for(const method of ['header','system'])test(`${method}: security children return to actual parent one level at a time`,async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="security"]');await click(host,'.security-card button');
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'devices');
 if(method==='header')await click(host,'.settings-detail-heading > button');else await nativeBack();
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'security');
 await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');
 await nativeBack();assert.ok(host.querySelector('[aria-label="个人中心"]'));
}));
async function label(host,text){const button=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden]')&&(e.textContent.trim()===text||e.querySelector('strong')?.textContent.trim()===text));assert.ok(button,text);await act(async()=>{button.click();await new Promise(r=>setTimeout(r,35))});}
test('account recovery and login retain each visited parent and scroll position',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="security"]');const main=host.querySelector('.investment-main');main.scrollTop=84;
 await label(host,'账号恢复');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'recovery');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'security');assert.equal(main.scrollTop,84);
 await label(host,'登录设备');await label(host,'登录与账号管理');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'login');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'devices');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'security');
}));
test('backup opened from recovery returns to recovery then security',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="security"]');await label(host,'账号恢复');await label(host,'恢复本机备份');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'data');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'recovery');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'security');
}));
test('about and feature review return to their settings category',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="about"]');for(const title of ['关于南枫智投','功能审阅']){await label(host,title);await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'about');}await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');await nativeBack();assert.equal(host.querySelector('.personal-center-page')?.hidden,false);
}));
for(const method of ['header','system'])test(`${method}: monitoring opened from market returns directly to market on every visit`,async()=>run(async host=>{
 for(let visit=0;visit<2;visit++){
  await click(host,'.mobile-bottom-nav button:nth-child(2)');const main=host.querySelector('.investment-main');
  await label(host,'观察与信息源');main.scrollTop=123;await label(host,'监测规则');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'monitoring');
  if(method==='header')await click(host,'.settings-detail-heading > button');else await nativeBack();
  assert.equal(host.querySelector('.investment-workspace').dataset.page,'market');assert.equal(main.scrollTop,123);
 }
}));

for(const entry of ['appearance','notifications','ai','data','security','about'])test(`settings category ${entry} returns to index then personal`,async()=>run(async host=>{
 await settings(host);await click(host,`[data-settings-entry="${entry}"]`);await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');await nativeBack();assert.equal(host.querySelector('.personal-center-page')?.hidden,false);
}));
test('notification settings no longer contains reminder/task business directories',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="notifications"]');const content=host.querySelector('.notification-settings-view');assert.ok(content);assert.equal(content.querySelector('.notification-settings-entries'),null);await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');
}));
test('personal task types share their original return destination',async()=>run(async host=>{
 await click(host,'.investment-nav button:nth-child(4)');await click(host,'.mobile-avatar');await label(host,'后台任务');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');await label(host,'AI任务记录');assert.equal(host.querySelector('.investment-workspace').dataset.page,'ai-records');await label(host,'跟踪任务');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');await nativeBack();assert.equal(host.querySelector('.personal-center-page')?.hidden,false);
}));

test('settings has exactly the six approved configuration roots and personal has two rows',async()=>run(async host=>{
 await settings(host);assert.deepEqual([...host.querySelectorAll('[data-settings-entry]')].map(e=>e.dataset.settingsEntry),['security','appearance','notifications','data','ai','about']);await nativeBack();assert.equal(host.querySelectorAll('.personal-center-rows button').length,2);
}));

for(const kind of ['currency','review'])test(`unsaved ${kind} survives its category and root exit protection without a write`,async()=>{
 let writes=0;await run(async host=>{
  await settings(host);await click(host,`[data-settings-entry="${kind==='currency'?'appearance':'about'}"]`);if(kind==='currency')await click(host,'.appearance-currency-entry');else await label(host,'功能审阅');
  const field=host.querySelector(kind==='currency'?'select[aria-label="默认报告币"]':'select[aria-label="基金的审阅决定"]');assert.ok(field);await act(async()=>{field.value=kind==='currency'?'USD':'defer';field.dispatchEvent(new window.Event('change',{bubbles:true}))});
  for(let layer=0;layer<4;layer++)await nativeBack();await nativeBack();assert.ok(host.querySelector('[aria-label="退出南枫智投"]'));assert.equal(field.value,kind==='currency'?'USD':'defer');assert.equal(writes,0);await nativeBack();assert.equal(host.querySelector('[aria-label="退出南枫智投"]'),null);assert.equal(field.value,kind==='currency'?'USD':'defer');
 },{guest:false,sampleEnabled:true,preferences:{revision:1,feature_review:{funds:'keep'},report_currency:'CNY',hide_financial_data:false,ai_execution_enabled:false},onSavePreferences:async value=>{writes++;return {...value,revision:2}}});
});

test('account card returns directly to personal instead of inventing a settings index',async()=>run(async host=>{
 await click(host,'.investment-nav button:nth-child(4)');await click(host,'.mobile-avatar');await click(host,'.personal-identity-card');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'login');await nativeBack();assert.equal(host.querySelector('.personal-center-page')?.hidden,false);
}));
