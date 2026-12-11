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
test('security keeps one privacy entry in asset protection and returns to that row',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="security"]');
 const security=host.querySelector('#settings-security');
 const buttons=[...security.querySelectorAll('button')];
 assert.equal(buttons.filter(button=>button.textContent.trim()==='账号管理').length,0);
 assert.equal(security.textContent.includes('首页、市场、自选与公共研究无需解锁'),false);
 const privacy=buttons.filter(button=>button.textContent.includes('隐私与授权'));
 assert.equal(privacy.length,1);
 assert.equal(privacy[0].closest('.security-card')?.querySelector('h2').textContent,'资产保护');
 const main=host.querySelector('.investment-main');
 main.scrollTop=84;
 await label(host,'隐私与授权');
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'privacy');
 assert.match(host.querySelector('#settings-privacy').textContent,/首页、市场、自选与公共研究无需账号与资产解锁/);
 await nativeBack();
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'security');
 assert.equal(main.scrollTop,84);
 assert.equal(document.activeElement,privacy[0]);
}));

test('backup opened from recovery returns to recovery then security',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="security"]');await label(host,'账号恢复');await label(host,'恢复本机备份');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'data');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'recovery');await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'security');
}));
test('guest backup shows only ordinary data, with one-level back and row focus',async()=>run(async host=>{
 await settings(host);
 await click(host,'[data-settings-entry="data"]');
 const backup=host.querySelector('[aria-label="备份与恢复"]');
 const rows=[...backup.querySelectorAll('button')];
 assert.deepEqual(rows.map(row=>row.querySelector('strong').textContent),['普通资料']);
 assert.equal(backup.querySelector('details'),null);
 await label(host,'普通资料');
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'backup-ordinary');
 assert.equal(backup.closest('.settings-data-overview').hidden,true);
 await nativeBack();
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'data');
 assert.equal(document.activeElement,rows[0]);
}));
test('about opens directly, contains no diagnostics, and returns to the settings index',async()=>run(async host=>{
 await settings(host);
 await click(host,'[data-settings-entry="about"]');
 const about=host.querySelector('[aria-label="关于南枫智投"]');
 assert.ok(about);
 assert.deepEqual([...about.querySelectorAll('h2')].map(node=>node.textContent),['南枫智投','版本信息','开发者信息']);
 assert.equal(about.querySelectorAll('button').length,1);
 assert.equal(about.querySelector('details,textarea'),null);
 assert.equal(host.querySelector('[aria-label="本机诊断"]'),null);
 await nativeBack();
 assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');
 assert.equal(document.activeElement===host.querySelector('[data-settings-entry="about"]'),true);
}));

test('notification settings no longer contains reminder/task business directories',async()=>run(async host=>{
 await settings(host);await click(host,'[data-settings-entry="notifications"]');const content=host.querySelector('.settings-notification-page');assert.ok(content);assert.equal(content.querySelector('.notification-settings-entries'),null);await nativeBack();assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'index');
}));
test('personal task types share their original return destination',async()=>run(async host=>{
 await click(host,'.investment-nav button:nth-child(4)');await click(host,'.mobile-avatar');await label(host,'后台任务');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');await label(host,'AI任务记录');assert.equal(host.querySelector('.investment-workspace').dataset.page,'ai-records');await label(host,'跟踪任务');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');await nativeBack();assert.equal(host.querySelector('.personal-center-page')?.hidden,false);
}));

test('settings has exactly the six approved configuration roots and personal has two rows',async()=>run(async host=>{
 await settings(host);assert.deepEqual([...host.querySelectorAll('[data-settings-entry]')].map(e=>e.dataset.settingsEntry),['security','appearance','notifications','data','ai','about']);await nativeBack();assert.equal(host.querySelectorAll('.personal-center-rows button').length,2);
}));

test('report currency draft survives its category and root exit protection without a write',async()=>{
 let writes=0;
 await run(async host=>{
  await settings(host);await click(host,'[data-settings-entry="appearance"]');await click(host,'.appearance-currency-entry');
  const field=host.querySelector('select[aria-label="默认报告币"]');
  assert.ok(field);
  await act(async()=>{field.value='USD';field.dispatchEvent(new window.Event('change',{bubbles:true}))});
  for(let layer=0;layer<5;layer++)await nativeBack();
  assert.ok(host.querySelector('[aria-label="退出南枫智投"]'));
  assert.equal(field.value,'USD');assert.equal(writes,0);
  await nativeBack();assert.equal(host.querySelector('[aria-label="退出南枫智投"]'),null);assert.equal(field.value,'USD');
 },{guest:false,sampleEnabled:true,preferences:{revision:1,feature_review:{funds:'keep'},report_currency:'CNY',hide_financial_data:false,ai_execution_enabled:false},onSavePreferences:async value=>{writes++;return {...value,revision:2}}});
});

test('account card returns directly to personal instead of inventing a settings index',async()=>run(async host=>{
 await click(host,'.investment-nav button:nth-child(4)');await click(host,'.mobile-avatar');await click(host,'.personal-identity-card');assert.equal(host.querySelector('.investment-workspace').dataset.settingsGroup,'login');await nativeBack();assert.equal(host.querySelector('.personal-center-page')?.hidden,false);
}));
