import assert from 'node:assert/strict';
import { after, afterEach, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'Event', 'MouseEvent', 'Node', 'MutationObserver']) {
  globalThis[name] = name === 'window' ? window : window[name];
}
globalThis.requestAnimationFrame = window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame = window.cancelAnimationFrame.bind(window);
globalThis.getComputedStyle = window.getComputedStyle.bind(window);
Object.defineProperty(globalThis, 'localStorage', {configurable:true, value:window.localStorage});
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot: reactCreateRoot } = await import('react-dom/client');
const mountedRoots = new Set();
function createRoot(host) {
  const root = reactCreateRoot(host), unmount = root.unmount.bind(root);
  mountedRoots.add(root);
  root.unmount = () => { mountedRoots.delete(root); unmount(); };
  return root;
}
afterEach(async () => { await act(async () => { for (const root of mountedRoots) root.unmount(); }); document.body.replaceChildren(); });
const server = await createServer({ server: { middlewareMode: true, watch: null, hmr:false }, appType: 'custom' });
const { Identity } = await server.ssrLoadModule('/src/Identity.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

// The current private reader requires an owner/grant-bound pending-cash receipt.
// These session fixtures have no pending financial write; implement that read seam explicitly.
function withBlankEconomicCheckpoint(bridge){
 const authorized=new Map();
 return {...bridge,invoke:async(command,args)=>{
  const request=args?.request;
  if(command==='identity_action'&&request?.action==='private_task_draft'&&request.operation?.action==='read_economic_pending'){
   const current=authorized.get(request.key);assert.ok(current,'checkpoint requires an actual authorized fixture identity');assert.equal(request.access_id,current.access_id);
   return {profile:current.profile,access_id:current.access_id,private_economic_pending:{owner:current.profile.user_id,revision:0,pending:null}};
  }
  const result=await bridge.invoke(command,args);
  if(command==='identity_action'&&result?.profile&&result.access_id&&!result.error&&['online','offline'].includes(result.mode))authorized.set(`${result.profile.authority}-${result.profile.user_id}`,{profile:result.profile,access_id:result.access_id});
  return result;
 }};
}
function buttonIn(root,text){const button=[...root.querySelectorAll('button')].find(b=>b.textContent.trim()===text||b.querySelector('strong')?.textContent.trim()===text||b.querySelector('span')?.textContent.trim()===text);assert.ok(button,`Missing current entry: ${text}`);assert.equal(button.disabled,false,`Disabled entry: ${text}`);return button;}
async function openPersonalCenter(host){
 if(!host.querySelector('.mobile-avatar')){
  const assets=host.querySelector('.mobile-bottom-nav button[aria-label="资产"]');
  assert.ok(assets,'the public shell must expose the asset entry');
  await act(async()=>{assets.click();await new Promise(resolve=>setTimeout(resolve,30));});
 }
 const avatar=host.querySelector('button[aria-label="打开个人中心"]');
 assert.ok(avatar,'personal settings are reached from the asset page');
 await act(async()=>avatar.click());
}
async function enterPrivateWorkspace(host){
 const assets=host.querySelector('.mobile-bottom-nav button[aria-label="资产"]');
 assert.ok(assets,'the current public entry to finance is the asset tab');
 await act(async()=>{assets.click();await new Promise(resolve=>setTimeout(resolve,30));});
}
async function chooseFixtureAccount(host,id){
 const select=host.querySelector('select[aria-label="当前账户"]');assert.ok(select);
 await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(select,id);select.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,30));});
}
async function openDepositManagement(host){
 const account=host.querySelector('select[aria-label="当前账户"]');if(account&&!account.value){const first=[...account.options].find(option=>option.value);assert.ok(first);await chooseFixtureAccount(host,first.value);}
 await act(async()=>{host.querySelector('.mobile-bottom-nav button[aria-label="资产"]').click();await new Promise(resolve=>setTimeout(resolve,20));});
 const details=host.querySelector('details[aria-label="定存与负债管理"]');assert.ok(details);
 if(!details.open)await act(async()=>{details.querySelector('summary').click();await new Promise(resolve=>setTimeout(resolve,20));});
}
async function openSessionSettings(host){
 await openPersonalCenter(host);
 if(host.querySelector('.investment-workspace.is-guest')){
  await act(async()=>host.querySelector('.personal-center-page .personal-identity-card').click());return;
 }
 await act(async()=>buttonIn(host.querySelector('.personal-center-page'),'设置').click());
 await act(async()=>host.querySelector('[data-settings-entry="security"]').click());
 await act(async()=>buttonIn(host.querySelector('[aria-label="账号与安全"]'),'登录设备').click());
}


test('an authoritative offline check unloads private data and permits explicit same-owner offline recovery', async () => {
  const profile = { authority: 'local-fixture', user_id: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', username: '离线恢复', email: 'offline-check@local.invalid', device_id: 'offline-device', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const saved = { key: 'offline-owner', profile, offline_allowed: true, state: 'verified' };
  const online = { mode: 'online', profile, profiles: [saved], sample: '私人样本不可残留', preferences: null, devices: [], message: '', error: null, access_id: 'online-grant', finance: null };
  let financeCalls = 0, offlineCalls = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true };
    if (command === 'identity_service_status') return 'offline';
    if (command === 'identity_action' && args.request.action === 'boot') return online;
    if (command === 'identity_action' && args.request.action === 'check') return { ...online, mode: 'offline_available', profile: null, sample: null, access_id: '', error: 'NETWORK_UNAVAILABLE' };
    if (command === 'identity_action' && args.request.action === 'offline') {
      offlineCalls++; assert.equal(args.request.key, saved.key);
      return { ...online, mode: 'offline', access_id: 'offline-grant', sample: null };
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      financeCalls++;
      assert.equal(args.request.access_id, offlineCalls ? 'offline-grant' : 'online-grant');
      return { ...online, mode: offlineCalls ? 'offline' : 'online', access_id: args.request.access_id,
        finance: { readonly: false, unlocked: true, location: 'same-owner-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(b => b.textContent.includes('检查在线会话')).click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace.is-guest'), 'native lock must remove private workspace');
    assert.equal(host.querySelector('.workspace-ledger'), null);
    assert.doesNotMatch(host.textContent, /私人样本不可残留/);
    const lockedCalls = financeCalls;
    await act(async () => host.querySelector('button[aria-label="首页"]').click());
    assert.equal(financeCalls, lockedCalls, 'locked state cannot reuse the online grant');
    assert.equal(offlineCalls, 0, 'offline access requires explicit choice');
    await openSessionSettings(host);
    assert.match(host.textContent, /可离线进入/);
    await act(async () => { host.querySelector('.identity-entry-known li > button').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(offlineCalls, 1);
    assert.equal(host.querySelector('.investment-workspace.is-guest'), null);
    assert.ok(financeCalls > lockedCalls, 'same owner is reread using the new offline grant');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('an interrupted finance request keeps the signed-in workspace and visible error', async () => {
  const calls = [];
  const profile = { authority: 'local-fixture', user_id: '11111111111111111111111111111111', username: '隔离身份', email: 'fixture@local.invalid', device_id: 'device-1', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const result = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-1', finance: null };
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    calls.push([command, args?.request?.action]);
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return result;
    if (command === 'identity_action' && args.request.action === 'finance') throw new Error('原生财务通道临时中断');
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
  assert.ok(calls.some(([command, action]) => command === 'identity_action' && action === 'finance'));
  assert.ok(host.querySelector('.investment-workspace'), 'signed-in workspace must not unmount on a transport error');
  assert.match(host.textContent, /原生财务通道临时中断/);
  await act(async () => { root.unmount(); }); host.remove();
});

test('an authoritative revoked-device response still closes the signed-in workspace', async () => {
  const profile = { authority: 'local-fixture', user_id: '22222222222222222222222222222222', username: '撤销验收', email: 'revoked@local.invalid', device_id: 'device-2', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-2', finance: null };
  let financeCalls = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') { financeCalls++; if (financeCalls > 3) throw new Error('unexpected repeated finance after revoke'); return { ...boot, mode: 'locked', profile: null, access_id: '', error: 'DEVICE_REVOKED' }; }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
  assert.ok(host.querySelector('.investment-workspace.workspace-product'));
  assert.equal(host.querySelector('.workspace-ledger'), null);
  assert.match(host.textContent, /设备已撤销/);
  await act(async () => { root.unmount(); }); host.remove();
});

test('an expired-session error cannot retain finance from a contradictory profile reply', async () => {
  const profile = { authority: 'local-fixture', user_id: '77777777777777777777777777777777', username: '过期验收', email: 'expired@local.invalid', device_id: 'device-7', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const saved = { key: 'saved-7', profile, offline_allowed: true, state: 'verified' };
  const boot = { mode: 'online', profile, profiles: [saved], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-7', finance: null };
  const financeCalls = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') { financeCalls.push([args.request.access_id, args.request.operation.action]); return { ...boot, access_id: args.request.access_id, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } }; }
    if (command === 'identity_action' && args.request.action === 'check') return {
      ...boot, error: 'SESSION_EXPIRED', message: '在线会话已过期。',
    };
    if (command === 'identity_action' && args.request.action === 'login') return { ...boot, access_id: 'access-7-renewed', message: '当前身份已重新验证。' };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    assert.ok(host.querySelector('.workspace-ledger'));
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      assert.ok(evidence, 'the normal account form must be available before expiry');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '未保存的合成说明');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace.is-guest'), 'expired session must return to the guest shell');
    assert.equal(host.querySelector('.workspace-ledger'), null, 'expired session must unmount financial content');
    assert.match(host.textContent, /在线会话已过期/);
    assert.match(host.textContent, /尚未保存.*身份锁定已从页面清除/, 'forced lock must explain the fate of the unsaved draft');
    const callsAtLock = financeCalls.length;
    await act(async () => host.querySelector('button[aria-label="市场观察台"]')?.click());
    assert.equal(financeCalls.length, callsAtLock, 'the expired grant must not issue another protected read');
    await openSessionSettings(host);
    assert.match(host.textContent, /可离线进入/, 'an already authorized identity can choose the explicit offline path');
    await act(async () => { const identifier = host.querySelector('input[autocomplete="username"]');
      const password = host.querySelector('input[autocomplete="current-password"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(identifier, profile.email);
      identifier.dispatchEvent(new Event('input', { bubbles: true }));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(password, 'fixture-password');
      password.dispatchEvent(new Event('input', { bubbles: true })); });
    await act(async () => { host.querySelector('.identity-auth-main form').dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
      await new Promise(resolve => setTimeout(resolve, 40)); });
    assert.ok(host.querySelector('.workspace-ledger'), 'a valid new session may reopen the same identity workspace');
    assert.ok(financeCalls.some(([accessId, action]) => accessId === 'access-7-renewed' && action === 'open'), 'protected data must be reread under the renewed access id');
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '', 'authoritative expiry cannot restore the old unsaved draft');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a revoked-device error cannot offer stale offline authorization', async () => {
  const profile = { authority: 'local-fixture', user_id: '88888888888888888888888888888888', username: '撤销边界', email: 'device@local.invalid', device_id: 'device-8', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const saved = { key: 'saved-8', profile, offline_allowed: true, state: 'verified' };
  const boot = { mode: 'online', profile, profiles: [saved], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-8', finance: null };
  let financeCalls = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') { financeCalls++; return { ...boot, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } }; }
    if (command === 'identity_action' && args.request.action === 'check') return {
      ...boot, error: 'DEVICE_REVOKED', message: '设备已撤销。',
    };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      assert.ok(evidence);
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '撤销前草稿');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace.is-guest'));
    assert.equal(host.querySelector('.workspace-ledger'), null);
    const lockedCalls = financeCalls;
    await act(async () => host.querySelector('button[aria-label="市场观察台"]')?.click());
    assert.equal(financeCalls, lockedCalls, 'revoked identity cannot use the old finance grant');
    await openSessionSettings(host);
    assert.match(host.textContent, /需要重新登录/);
    assert.equal([...host.querySelectorAll('.identity-entry-known li > button')].some(button => !button.disabled), false);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a transient device-list transport failure keeps the authenticated workspace', async () => {
  const profile = { authority: 'local-fixture', user_id: '33333333333333333333333333333333', username: '设备验收', email: 'devices@local.invalid', device_id: 'device-3', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-3', finance: null };
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'devices') throw new Error('设备列表通道暂时中断');
    if (command === 'identity_action' && args.request.action === 'finance') throw new Error('隔离财务通道未接入');
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
  assert.ok(host.querySelector('.investment-workspace'));
  await openSessionSettings(host);
  const devices = [...host.querySelectorAll('button')].find(button => button.textContent.includes('读取设备列表'));
  assert.ok(devices, 'device-list action should be reachable from settings');
  await act(async () => { devices.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
  assert.ok(host.querySelector('.investment-workspace'), 'a failed device-list request must not discard the signed-in identity');
  assert.match(host.textContent, /设备列表通道暂时中断/);
  await act(async () => { root.unmount(); }); host.remove();
});

test('an uncertain logout offers a local identity reread and restores only the native result', async () => {
  const profile = { authority: 'local-fixture', user_id: '99999999999999999999999999999999', username: '注销回执验收',
    email: 'logout@local.invalid', device_id: 'device-9', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const signedIn = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-9', finance: null };
  let boots = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') { boots++; return signedIn; }
    if (command === 'identity_action' && args.request.action === 'logout') throw new Error('注销回执传输中断');
    if (command === 'identity_action' && args.request.action === 'finance') return { ...signedIn, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('注销当前身份')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace.is-guest'), 'uncertain logout returns to the locked guest shell');
    assert.equal(host.querySelector('.workspace-ledger'), null);
    assert.match(host.textContent, /注销回执传输中断/);
    await openSessionSettings(host);
    const reread = [...host.querySelectorAll('button')].find(button => button.textContent.includes('重新读取本机身份状态'));
    assert.ok(reread, 'the signed-out shell must offer a safe local state reread');
    await act(async () => { reread.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal(boots, 2);
    assert.ok(host.querySelector('.investment-workspace'), 'only an authoritative native boot result may restore the workspace');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a completed native logout with a lost reply stays signed out after local reread', async () => {
  const profile = { authority: 'local-fixture', user_id: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', username: '已注销验收',
    email: 'signedout@local.invalid', device_id: 'device-a', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const signedIn = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-a', finance: null };
  let nativeSignedOut = false;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return nativeSignedOut
      ? { ...signedIn, mode: 'locked', profile: null, access_id: '', message: '本机身份已注销。' } : signedIn;
    if (command === 'identity_action' && args.request.action === 'logout') { nativeSignedOut = true; throw new Error('注销成功但回执丢失'); }
    if (command === 'identity_action' && args.request.action === 'finance') return { ...signedIn, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('注销当前身份')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    await openSessionSettings(host);
    const reread = [...host.querySelectorAll('button')].find(button => button.textContent.includes('重新读取本机身份状态'));
    assert.ok(reread);
    await act(async () => { reread.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace.is-guest'));
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await openSessionSettings(host);
    assert.ok(host.querySelector('form input[autocomplete="username"]'), 'signed-out account page offers the public login form');
    assert.doesNotMatch(host.textContent, /已注销验收/, 'the previous private account is no longer displayed');
    assert.equal([...host.querySelectorAll('button')].some(button => button.textContent.includes('重新读取本机身份状态')), false);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a lost login reply recovers from local identity state without a second login', async () => {
  const profile = { authority: 'local-fixture', user_id: 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', username: '登录回执验收',
    email: 'login@local.invalid', device_id: 'device-b', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const signedIn = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-b', finance: null };
  const signedOut = { ...signedIn, mode: 'locked', profile: null, access_id: '' };
  let nativeSignedIn = false, logins = 0, boots = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') { boots++; return nativeSignedIn ? signedIn : signedOut; }
    if (command === 'identity_action' && args.request.action === 'login') { logins++; nativeSignedIn = true; throw new Error('登录成功但回执丢失'); }
    if (command === 'identity_action' && args.request.action === 'finance') return { ...signedIn, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await openSessionSettings(host);
    await act(async () => { const identifier = host.querySelector('input[autocomplete="username"]');
      const password = host.querySelector('input[autocomplete="current-password"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(identifier, profile.email);
      identifier.dispatchEvent(new Event('input', { bubbles: true }));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(password, 'fixture-password');
      password.dispatchEvent(new Event('input', { bubbles: true })); });
    await act(async () => { host.querySelector('.identity-auth-main form').dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(logins, 1);
    assert.ok(host.querySelector('.investment-workspace.is-guest'));
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await openSessionSettings(host);
    const reread = [...host.querySelectorAll('button')].find(button => button.textContent.includes('重新读取本机身份状态'));
    assert.ok(reread, 'an uncertain login must offer a read-only recovery instead of another authentication');
    await act(async () => { reread.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(boots, 2);
    assert.equal(logins, 1);
    assert.ok(host.querySelector('.investment-workspace'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a lost offline-entry reply rereads the same local identity without a second entry', async () => {
  const profile = { authority: 'local-fixture', user_id: 'cccccccccccccccccccccccccccccccc', username: '离线回执验收',
    email: 'offline-reply@local.invalid', device_id: 'device-c', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const saved = { key: 'saved-c', profile, offline_allowed: true, state: 'verified' };
  const signedOut = { mode: 'locked', profile: null, profiles: [saved], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: '', finance: null };
  const signedIn = { ...signedOut, mode: 'offline', profile, access_id: 'access-c', message: '离线进入，撤销状态未核验。' };
  let nativeEntered = false, entries = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'offline';
    if (command === 'identity_action' && args.request.action === 'boot') return nativeEntered ? signedIn : signedOut;
    if (command === 'identity_action' && args.request.action === 'offline') { entries++; nativeEntered = true; throw new Error('离线进入回执丢失'); }
    if (command === 'identity_action' && args.request.action === 'finance') return { ...signedIn, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await openSessionSettings(host);
    await act(async () => { host.querySelector('.identity-entry-known li > button').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(entries, 1);
    assert.ok(host.querySelector('.investment-workspace.is-guest'));
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await openSessionSettings(host);
    const reread = [...host.querySelectorAll('button')].find(button => button.textContent.includes('重新读取本机身份状态'));
    assert.ok(reread);
    await act(async () => { reread.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(entries, 1);
    assert.ok(host.querySelector('.investment-workspace'));
    assert.match(host.querySelector('[aria-label="当前身份状态"]')?.textContent ?? '', /离线.*未核验撤销/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('an uncertain session recheck hides financial access until the session is verified again', async () => {
  const profile = { authority: 'local-fixture', user_id: '66666666666666666666666666666666', username: '核验验收', email: 'check@local.invalid', device_id: 'device-6', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-6', finance: null };
  let checks = 0, financeCalls = 0, rejectFirstCheck;
  const firstCheck = new Promise((_, reject) => { rejectFirstCheck = reject; });
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') { financeCalls++; return { ...boot, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } }; }
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1) return firstCheck;
      return { ...boot, message: '在线会话与设备仍有效。' };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    assert.ok(host.querySelector('.investment-workspace'));
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      assert.ok(evidence);
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '核验中断前草稿');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.ok(host.querySelector('[aria-label="文件导入与对账"]'), 'pending verification must not unmount unsaved finance forms');
    assert.match(host.querySelector('[aria-label="当前身份状态"]')?.textContent ?? '', /状态待核验/);
    const beforePendingRead = financeCalls;
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('刷新账本')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(financeCalls, beforePendingRead, 'pending verification must not issue a new protected finance request');
    await act(async () => { rejectFirstCheck(new Error('会话核验回执中断')); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace'), 'the profile shell may stay visible for recovery');
    assert.match(host.textContent, /财务访问尚未就绪/);
    assert.match(host.querySelector('[aria-label="当前身份状态"]')?.textContent ?? '', /状态待核验/);
    assert.match(host.textContent, /会话核验回执中断/);
    assert.match(host.textContent, /账务草稿.*暂存.*重新核验/);
    const beforeRecovery = financeCalls;
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(checks, 2);
    assert.doesNotMatch(host.textContent, /财务访问尚未就绪/);
    assert.ok(financeCalls > beforeRecovery, 'verified recovery must reopen the protected finance path');
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '核验中断前草稿');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a renewed grant for the same identity keeps an unsaved ledger draft', async () => {
  const profile = { authority: 'local-fixture', user_id: 'abababababababababababababababab', username: '续期验收', email: 'renew@local.invalid', device_id: 'device-renew', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'grant-before', finance: null };
  const financeGrants = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') return { ...boot, access_id: 'grant-after', message: '在线会话与设备仍有效。' };
    if (command === 'identity_action' && args.request.action === 'finance') {
      financeGrants.push(args.request.access_id);
      return { ...boot, access_id: args.request.access_id, finance: {
        readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
      } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      assert.ok(evidence,JSON.stringify({page:host.querySelector('.investment-workspace')?.dataset.page,forms:[...host.querySelectorAll('form')].map(e=>e.getAttribute('aria-label')),text:host.textContent.slice(-1800)}));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '续期前未保存草稿');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 20)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '续期前未保存草稿');
    await act(async () => { host.querySelector('button[aria-label="市场观察台"]')?.click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(financeGrants.includes('grant-after'), 'later finance reads use the renewed grant');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a different identity cannot inherit the previous ledger draft', async () => {
  const firstProfile = { authority: 'local-fixture', user_id: 'cccccccccccccccccccccccccccccccc', username: '甲身份', email: 'first@local.invalid', device_id: 'device-first', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const nextProfile = { ...firstProfile, user_id: 'dddddddddddddddddddddddddddddddd', username: '乙身份', email: 'second@local.invalid' };
  const first = { mode: 'online', profile: firstProfile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'grant-first', finance: null };
  const next = { ...first, profile: nextProfile, access_id: 'grant-next' };
  const financeGrants = [];
  let checks = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return first;
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1) throw new Error('合成核验回执中断');
      return next;
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      financeGrants.push(args.request.access_id);
      return { ...(args.request.access_id === 'grant-first' ? first : next), access_id: args.request.access_id, finance: {
        readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
      } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      assert.ok(evidence);
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '只属于甲的草稿');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal(checks, 2);
    await openPersonalCenter(host);
    assert.match(host.querySelector('.personal-center-page')?.textContent ?? '', /乙身份/);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '');
    assert.ok(financeGrants.includes('grant-next'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a cash event draft returns only after the same account is reread with a renewed grant', async () => {
  const profile = { authority: 'local-fixture', user_id: 'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee', username: '现金恢复', email: 'cash@local.invalid', device_id: 'device-cash', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'grant-cash-old', finance: null };
  const account = { id: 'cash-account', currency: 'USD', label: '合成账户', opening: '10', opening_ms: 1000, evidence: 'fixture' };
  const snapshot = { account, as_of_ms: 2000, securities: [], trade_sources: {},
    view: { cash: '10', cash_fact_balance: '10', positions: [] }, reversible_cash_ids: [], reversible_trade_ids: [], cash_events: [], trades: [] };
  let checks = 0;
  const reads = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1 || checks === 3) throw new Error('合成现金核验中断');
      return { ...boot, access_id: checks === 2 ? 'grant-cash-new' : 'grant-cash-other' };
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      reads.push([args.request.access_id, args.request.operation.action]);
      return { ...boot, access_id: args.request.access_id, finance: {
        readonly: false, unlocked: true, location: checks >= 4 ? 'other-vault' : 'cash-vault', accounts: [account], securities: [], files: [],
        receipt: null, snapshot: args.request.operation.action === 'read' ? snapshot : null,
      } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await chooseFixtureAccount(host,account.id);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const amount = host.querySelector('.ledger-entry-card form input[inputmode="decimal"]');
      const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      assert.ok(amount && evidence);
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(amount, '7.25');
      amount.dispatchEvent(new Event('input', { bubbles: true }));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '合成现金依据');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 20)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(host.querySelector('.ledger-entry-card form input[inputmode="decimal"]')?.value, '7.25');
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '合成现金依据');
    assert.ok(reads.some(([grant, action]) => grant === 'grant-cash-new' && action === 'read'),JSON.stringify({checks,reads,notice:[...host.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent).filter(Boolean),account:host.querySelector('select[aria-label="当前账户"]')?.value}));
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click();
      await new Promise(resolve => setTimeout(resolve, 20)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '', 'a different vault cannot receive the old draft');
    assert.match(host.textContent, /草稿与当前身份资料库或账户不匹配/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a trade draft returns only with the original account and security mapping', async () => {
  const profile = { authority: 'local-fixture', user_id: 'ffffffffffffffffffffffffffffffff', username: '成交恢复', email: 'trade@local.invalid', device_id: 'device-trade', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'trade-old', finance: null };
  const account = { id: 'trade-account', currency: 'HKD', label: '合成港币账户', opening: '10', opening_ms: 1000, evidence: 'fixture' };
  const security = { editable: true, kind: 'stock', catalog: 'fixture', instrument: 'instrument-1', listing: 'listing-1', symbol: 'SYN', name: '合成证券', venue: 'HK', currency: 'HKD', timezone: 'Asia/Hong_Kong', from_ms: 1000, revision: 1 };
  const snapshot = { account, as_of_ms: 2000, securities: [security], trade_sources: {},
    view: { cash: '10', cash_fact_balance: '10', positions: [] }, reversible_cash_ids: [], reversible_trade_ids: [], cash_events: [], trades: [] };
  let checks = 0;
  const reads = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1 || checks === 3) throw new Error('合成成交核验中断');
      return { ...boot, access_id: checks === 2 ? 'trade-new' : 'trade-changed' };
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      reads.push([args.request.access_id, args.request.operation.action]);
      const currentSecurity = checks >= 4 ? { ...security, instrument: 'instrument-changed' } : security;
      return { ...boot, access_id: args.request.access_id, finance: {
        readonly: false, unlocked: true, location: 'trade-vault', accounts: [account], securities: [currentSecurity], files: [],
        receipt: null, snapshot: args.request.operation.action === 'read' ? { ...snapshot, securities: [currentSecurity] } : null,
      } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const change = async (element, value) => act(async () => {
    assert.ok(element);
    Object.getOwnPropertyDescriptor(element instanceof window.HTMLSelectElement ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(element, value);
    element.dispatchEvent(new Event('input', { bubbles: true }));
    element.dispatchEvent(new Event('change', { bubbles: true }));
  });
  const recheck = async () => {
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
  };
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await chooseFixtureAccount(host,account.id);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await change(host.querySelector('select[aria-label="事件类型"]'), 'buy');
    await change(host.querySelector('select[aria-label="证券映射"]'), 'listing-1');
    await change(host.querySelector('.ledger-entry-card form input[inputmode="decimal"]'), '3');
    await change(host.querySelector('.ledger-entry-card form input[maxlength="100"]'), '合成成交依据');
    await recheck();
    assert.equal(host.querySelector('select[aria-label="事件类型"]')?.value, 'buy');
    assert.equal(host.querySelector('select[aria-label="证券映射"]')?.value, 'listing-1');
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '合成成交依据');
    assert.ok(reads.some(([grant, action]) => grant === 'trade-new' && action === 'read'),JSON.stringify({checks,reads,notice:[...host.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent).filter(Boolean),account:host.querySelector('select[aria-label="当前账户"]')?.value}));
    await recheck();
    assert.equal(host.querySelector('.ledger-entry-card form input[maxlength="100"]')?.value, '', 'changed security identity must reject the old trade draft');
    assert.match(host.textContent, /草稿与当前身份资料库或账户不匹配/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a term deposit opening draft returns only after the original funding cash is reread', async () => {
  const profile = { authority: 'local-fixture', user_id: 'abababababababababababababababab', username: '定存恢复', email: 'deposit@local.invalid', device_id: 'device-deposit', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'deposit-old', finance: null };
  const account = { id: 'deposit-account', currency: 'HKD', label: '合成港币账户', opening: '100', opening_ms: 1000, evidence: 'fixture' };
  const cash = amount => ({ root: 'funding-root', revision: 1, event: { id: 'cash-event', evidence: { raw: [] }, action: { kind: 'Record', fact: { amount, effective_ms: '2000', order: 1 } } } });
  const snapshot = amount => ({ account, as_of_ms: 3000, securities: [], trade_sources: {},
    view: { cash: '20', cash_fact_balance: '20', positions: [] }, reversible_cash_ids: ['funding-root'], reversible_trade_ids: [], cash_events: [cash(amount)], trades: [] });
  let checks = 0;
  const financeCalls = [];
  let fundingChanged = false;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1 || checks === 3) throw new Error('合成定存核验中断');
      return { ...boot, access_id: checks === 2 ? 'deposit-new' : 'deposit-changed' };
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      financeCalls.push([args.request.access_id, args.request.operation.action]);
      const current = snapshot(fundingChanged ? '-90' : '-80');
      return { ...boot, access_id: args.request.access_id, finance: {
        readonly: false, unlocked: true, location: 'deposit-vault', accounts: [account], securities: [], files: [],
        receipt: null, snapshot: ['read', 'term_deposit_read'].includes(args.request.operation.action) ? current : null,
        term_deposits: args.request.operation.action === 'term_deposit_read' ? [] : null,
      } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const change = async (element, value) => act(async () => {
    assert.ok(element);
    Object.getOwnPropertyDescriptor(element instanceof window.HTMLSelectElement ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(element, value);
    element.dispatchEvent(new Event('input', { bubbles: true }));
    element.dispatchEvent(new Event('change', { bubbles: true }));
  });
  const panel = () => host.querySelector('[aria-label="定期存款"]');
  const recheck = async () => {
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await openDepositManagement(host);
  };
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await chooseFixtureAccount(host,account.id);
    await openDepositManagement(host);
    await change(panel()?.querySelector('select'), 'funding-root');
    await change(panel()?.querySelector('input[aria-label="合同到期日（UTC 日期时间）"]'), '2026-10-29T12:00');
    await change([...panel().querySelectorAll('label')].find(label => label.textContent.startsWith('存款凭证或来源依据'))?.querySelector('input'), '合成定存凭证');
    await act(async () => panel()?.querySelector('input[type="checkbox"]')?.click());
    assert.equal(panel()?.querySelector('input[type="checkbox"]')?.checked, true);
    await recheck();
    assert.equal(panel()?.querySelector('select')?.value, 'funding-root');
    assert.equal([...panel().querySelectorAll('label')].find(label => label.textContent.startsWith('存款凭证或来源依据'))?.querySelector('input')?.value, '合成定存凭证');
    assert.equal(panel()?.querySelector('input[type="checkbox"]')?.checked, false, 'restoration requires a fresh confirmation');
    assert.ok(financeCalls.some(([grant, action]) => grant === 'deposit-new' && action === 'term_deposit_read'));
    await act(async () => panel()?.querySelector('input[type="checkbox"]')?.click());
    fundingChanged = true;
    await act(async () => { [...panel().querySelectorAll('button')].find(button => button.textContent.includes('刷新存款与现金'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal(panel()?.querySelector('input[type="checkbox"]')?.checked, false, 'changed funding cash must revoke the prior review');
    await recheck();
    assert.equal([...panel().querySelectorAll('label')].find(label => label.textContent.startsWith('存款凭证或来源依据'))?.querySelector('input')?.value, '');
    assert.match(host.textContent, /定存草稿.*不匹配/);
    assert.ok(!financeCalls.some(([, action]) => action === 'term_deposit_open'), 'recovery never confirms a deposit');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a term deposit settlement draft requires the same deposit and receipt cash after recheck', async () => {
  const profile = { authority: 'local-fixture', user_id: 'cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd', username: '结清恢复', email: 'settle@local.invalid', device_id: 'device-settle', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'settle-old', finance: null };
  const account = { id: 'settle-account', currency: 'HKD', label: '合成港币账户', opening: '100', opening_ms: 1000, evidence: 'fixture' };
  const cash = (root, amount) => ({ root, revision: 1, event: { id: root, evidence: { raw: [] }, action: { kind: 'Record', fact: { amount, effective_ms: '2000', order: 1 } } } });
  const row = principal => ({ terms: { id: 'deposit-id', context: { owner: 'fixture', account: account.id, currency: 'HKD' }, principal, opened_ms: '2000', maturity_ms: '3000', funding_cash_root: 'funding-root', evidence: { source: 'fixture', natural_key: 'deposit-key' } },
    settlement: null, projection: { status: 'matured_awaiting_receipt', outstanding_principal: principal, actual_interest: null, net_interest: null },
    funding_cash: { id: 'funding-root', amount: '-80', effective_ms: '2000' }, receipt_cash: null });
  const snapshot = { account, as_of_ms: 4000, securities: [], trade_sources: {},
    view: { cash: '20', cash_fact_balance: '20', positions: [] }, reversible_cash_ids: ['funding-root', 'receipt-root'], reversible_trade_ids: [],
    cash_events: [cash('funding-root', '-80'), cash('receipt-root', '82')], trades: [] };
  let checks = 0;
  const financeCalls = [];
  let depositChanged = false;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1 || checks === 3) throw new Error('合成结清核验中断');
      return { ...boot, access_id: checks === 2 ? 'settle-new' : 'settle-changed' };
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      financeCalls.push([args.request.access_id, args.request.operation.action]);
      return { ...boot, access_id: args.request.access_id, finance: {
        readonly: false, unlocked: true, location: 'settle-vault', accounts: [account], securities: [], files: [], receipt: null,
        snapshot: ['read', 'term_deposit_read'].includes(args.request.operation.action) ? snapshot : null,
        term_deposits: args.request.operation.action === 'term_deposit_read' ? [row(depositChanged ? '90' : '80')] : null,
      } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const panel = () => host.querySelector('[aria-label="定期存款"]');
  const settle = () => panel()?.querySelector('[aria-label="核对到期或提前支取"]');
  const change = async (element, value) => act(async () => {
    assert.ok(element);
    Object.getOwnPropertyDescriptor(element instanceof window.HTMLSelectElement ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(element, value);
    element.dispatchEvent(new Event('input', { bubbles: true }));
    element.dispatchEvent(new Event('change', { bubbles: true }));
  });
  const recheck = async () => {
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await openDepositManagement(host);
  };
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await chooseFixtureAccount(host,account.id);
    await openDepositManagement(host);
    assert.ok(settle());
    await change(settle()?.querySelectorAll('select')[0], 'deposit-id');
    await change(settle()?.querySelectorAll('select')[2], 'receipt-root');
    await change([...settle().querySelectorAll('label')].find(label => label.textContent.startsWith('结清凭证或来源依据'))?.querySelector('input'), '合成结清凭证');
    await act(async () => settle()?.querySelector('input[type="checkbox"]')?.click());
    await recheck();
    assert.equal(settle()?.querySelectorAll('select')[0]?.value, 'deposit-id');
    assert.equal(settle()?.querySelectorAll('select')[2]?.value, 'receipt-root');
    assert.equal([...settle().querySelectorAll('label')].find(label => label.textContent.startsWith('结清凭证或来源依据'))?.querySelector('input')?.value, '合成结清凭证');
    assert.equal(settle()?.querySelector('input[type="checkbox"]')?.checked, false);
    assert.ok(financeCalls.some(([grant, action]) => grant === 'settle-new' && action === 'term_deposit_read'));
    await act(async () => settle()?.querySelector('input[type="checkbox"]')?.click());
    depositChanged = true;
    await act(async () => { [...panel().querySelectorAll('button')].find(button => button.textContent.includes('刷新存款与现金'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal(settle()?.querySelector('input[type="checkbox"]')?.checked, false, 'changed deposit terms must revoke the prior review');
    await recheck();
    assert.equal(settle()?.querySelectorAll('select')[0]?.value, '', 'changed deposit terms must reject old settlement draft');
    assert.match(host.textContent, /定存草稿.*不匹配/);
    assert.ok(!financeCalls.some(([, action]) => action === 'term_deposit_settle'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('an opening cash correction draft requires the original source, reversible cash and vault after recheck', async () => {
  const profile = { authority: 'local-fixture', user_id: 'edededededededededededededededed', username: '开户更正恢复', email: 'correction@local.invalid', device_id: 'device-correction', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null, devices: [], message: '', error: null, access_id: 'correction-old', finance: null };
  const account = { id: 'correction-account', currency: 'HKD', label: '合成港币账户', opening: '100', opening_ms: 1000, evidence: 'fixture' };
  const cash = amount => ({ root: 'funding-root', revision: 1, event: { id: 'cash-id', evidence: { raw: [] }, action: { kind: 'Record', fact: { amount, effective_ms: '2000', order: 1 } } } });
  const row = principal => ({ terms: { id: 'deposit-id', context: { owner: profile.user_id, account: account.id, currency: 'HKD' }, principal, opened_ms: '2000', maturity_ms: '3000', funding_cash_root: 'funding-root', evidence: { source: 'fixture', natural_key: 'deposit-key' } }, funding_revisions: [], settlement: null, projection: { status: 'active', outstanding_principal: principal, actual_interest: null, net_interest: null }, funding_cash: { id: 'funding-root', amount: '-80', effective_ms: '2000' }, receipt_cash: null });
  let checks = 0, changed = false, reversible = true, location = 'correction-vault';
  const financeCalls = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      if (checks === 1 || checks === 3 || checks === 5) throw new Error('合成更正核验中断');
      return { ...boot, access_id: `correction-new-${checks}` };
    }
    if (command === 'identity_action' && args.request.action === 'finance') {
      financeCalls.push([args.request.access_id, args.request.operation.action]);
      const snapshot = { account, as_of_ms: 4000, securities: [], trade_sources: {}, view: { cash: '20', cash_fact_balance: '20', positions: [] }, reversible_cash_ids: reversible ? ['funding-root'] : [], reversible_trade_ids: [], cash_events: [cash(changed ? '-90' : '-80')], trades: [] };
      return { ...boot, access_id: args.request.access_id, finance: { readonly: false, unlocked: true, location, accounts: [account], securities: [], files: [], receipt: null, snapshot: ['read', 'term_deposit_read'].includes(args.request.operation.action) ? snapshot : null, term_deposits: args.request.operation.action === 'term_deposit_read' ? [row(changed ? '90' : '80')] : null } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const panel = () => host.querySelector('[aria-label="定期存款"]');
  const form = () => panel()?.querySelector('[aria-label="更正定存开户本金与人工现金"]');
  const change = async (element, value) => act(async () => { assert.ok(element); Object.getOwnPropertyDescriptor(element instanceof window.HTMLSelectElement ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(element, value); element.dispatchEvent(new Event('input', { bubbles: true })); element.dispatchEvent(new Event('change', { bubbles: true })); });
  const recheck = async (beforeSuccess = () => {}) => {
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    beforeSuccess();
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await openDepositManagement(host);
  };
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await chooseFixtureAccount(host,account.id);
    await openDepositManagement(host);
    await change(form()?.querySelector('select'), 'deposit-id');
    await change(form()?.querySelector('input[aria-label="更正后本金"]'), '75');
    await change(form()?.querySelector('input[aria-label="开户纠错依据"]'), '合成银行凭证');
    await recheck();
    assert.equal(form()?.querySelector('select')?.value, 'deposit-id');
    assert.equal(form()?.querySelector('input[aria-label="更正后本金"]')?.value, '75');
    assert.equal(form()?.querySelector('input[aria-label="开户纠错依据"]')?.value, '合成银行凭证');
    assert.ok(financeCalls.some(([grant, action]) => grant === 'correction-new-2' && action === 'term_deposit_read'));
    changed = true;
    await act(async () => { [...panel().querySelectorAll('button')].find(button => button.textContent.includes('刷新存款与现金'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal([...form().querySelectorAll('button')].find(button => button.textContent.includes('预览开户与现金更正'))?.disabled, true, 'a changed source cannot be previewed from the recovered draft');
    assert.match(form().textContent, /原定存或现金来源已变化/);
    changed = false;
    await act(async () => { [...panel().querySelectorAll('button')].find(button => button.textContent.includes('刷新存款与现金'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    reversible = false;
    await act(async () => { [...panel().querySelectorAll('button')].find(button => button.textContent.includes('刷新存款与现金'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.equal([...form().querySelectorAll('button')].find(button => button.textContent.includes('预览开户与现金更正'))?.disabled, true, 'cash that is no longer reversible cannot be previewed');
    reversible = true;
    await act(async () => { [...panel().querySelectorAll('button')].find(button => button.textContent.includes('刷新存款与现金'))?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await recheck(() => { location = 'another-vault'; });
    assert.equal(form()?.querySelector('select')?.value, '', 'another vault cannot receive the previous draft');
    assert.match(host.textContent, /定存草稿.*不匹配/);
    assert.ok(!financeCalls.some(([, action]) => action === 'term_deposit_funding_confirm'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a file row-decision draft returns only after the original archive, receipt and a new preview are checked', async () => {
  const profile = { authority: 'local-fixture', user_id: 'fefefefefefefefefefefefefefefefe', username: '文件恢复', email: 'file@local.invalid', device_id: 'device-file', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null, devices: [], message: '', error: null, access_id: 'file-old', finance: null };
  const account = { id: 'file-account', currency: 'USD', label: '合成美元账户', opening: '100', opening_ms: 1000, evidence: 'fixture' };
  const security = { editable: true, kind: 'stock', catalog: 'fixture', instrument: 'instrument-a', listing: 'listing-a', symbol: 'AAA', name: '合成证券', venue: 'XNYS', currency: 'USD', timezone: 'America/New_York', from_ms: 1000, revision: 1 };
  const source = sha => ({ id: 'file-id', name: 'synthetic.csv', raw_sha256: sha, parser: 'nanfeng-csv-v2', groups: [{ id: 'group-a', source_account: 'BROKER-A', symbol: 'AAA', venue: 'XNYS', currency: 'USD', lines: [2] }], document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } });
  const review = serial => ({ id: `review-${serial}`, file: source('original-hash'), groups: [{ mapping: { group: 'group-a', account: 'file-account', listing: 'listing-a' }, batch_id: `batch-${serial}`, source_lines: [2], preview: { issues: [], rows: [{ row: { id: `candidate-${serial}`, line: 2, value: null, issues: [] }, status: 'new' }] } }] });
  let checks = 0, location = 'original-vault';
  let prepares = 0;
  const calls = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') { checks++; if (checks === 1 || checks === 3) throw new Error('合成文件核验中断'); return { ...boot, access_id: `file-new-${checks}` }; }
    if (command === 'identity_action' && args.request.action === 'finance') {
      calls.push([args.request.access_id, args.request.operation.action]);
      const fileReview = args.request.operation.action === 'file_prepare' ? review(++prepares) : null;
      return { ...boot, access_id: args.request.access_id, finance: { readonly: false, unlocked: true, location, accounts: [account], securities: [security], files: [source('original-hash')], receipt: null, file_receipt: null, file_review: fileReview, snapshot: null } };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const flow = () => host.querySelector('[aria-label="文件导入与对账"]');
  const change = async (element, value) => act(async () => { assert.ok(element); Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set.call(element, value); element.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 10)); });
  const recheck = async (beforeSuccess = () => {}) => {
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    beforeSuccess();
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话'))?.click(); await new Promise(resolve => setTimeout(resolve, 25)); });
    await act(async () => { host.querySelector('button[aria-label="投资终端"]')?.click(); await new Promise(resolve => setTimeout(resolve, 25)); });
  };
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await act(async () => { host.querySelector('button[aria-label="投资终端"]')?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await change(flow()?.querySelector('[aria-label="已保存来源"]'), 'file-id');
    await change(flow()?.querySelector('[aria-label="账户映射 AAA"]'), 'file-account');
    await change(flow()?.querySelector('[aria-label="证券映射 AAA"]'), 'listing-a');
    await act(async () => { [...flow().querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    await change(flow()?.querySelector('[aria-label="第2行决定"]'), 'skip');
    await act(async () => { const input = flow().querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '合成逐行跳过依据'); input.dispatchEvent(new Event('input', { bubbles: true })); });
    await recheck();
    assert.equal(flow()?.querySelector('[aria-label="已保存来源"]')?.value, 'file-id');
    assert.equal(flow()?.querySelector('[aria-label="账户映射 AAA"]')?.value, 'file-account');
    assert.equal(flow()?.querySelector('[aria-label="证券映射 AAA"]')?.value, 'listing-a');
    assert.equal(flow()?.querySelector('[aria-label="文件确认预览"]'), null, 'identity recovery never restores an old review as confirmable');
    assert.equal(prepares, 1, 'identity recovery never prepares a new review automatically');
    assert.ok(calls.some(([grant, action]) => grant === 'file-new-2' && action === 'file_receipt'));
    await act(async () => { [...flow().querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(flow()?.querySelector('[aria-label="第2行决定"]')?.value, 'skip');
    assert.equal(flow()?.querySelector('[aria-label="文件审阅理由"]')?.value, '合成逐行跳过依据');
    assert.equal(flow()?.querySelector('.review-check input')?.checked, false, 'old human confirmation is never restored');
    assert.ok(!calls.some(([, action]) => action === 'file_confirm'));
    await recheck(() => { location = 'other-vault'; });
    assert.equal(flow()?.querySelector('[aria-label="已保存来源"]')?.value, '');
    assert.match(host.textContent, /文件草稿.*不匹配/);
    assert.ok(!calls.some(([, action]) => action === 'file_confirm'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('an uncertain file confirmation follows the original receipt across an interrupted identity check', async () => {
  const profile = { authority: 'local-fixture', user_id: 'abababababababababababababababab', username: '文件确认', email: 'confirm@local.invalid', device_id: 'device-confirm', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null, devices: [], message: '', error: null, access_id: 'confirm-old', finance: null };
  const account = { id: 'account-a', currency: 'USD', label: '合成账户', opening: '100', opening_ms: 1000, evidence: 'fixture' };
  const security = { editable: true, kind: 'stock', catalog: 'fixture', instrument: 'instrument-a', listing: 'listing-a', symbol: 'AAA', name: '合成证券', venue: 'XNYS', currency: 'USD', timezone: 'America/New_York', from_ms: 1000, revision: 1 };
  const file = { id: 'file-a', name: 'synthetic.csv', raw_sha256: 'original-sha', parser: 'nanfeng-csv-v2', groups: [{ id: 'group-a', source_account: 'BROKER-A', symbol: 'AAA', venue: 'XNYS', currency: 'USD', lines: [2] }], document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const review = { id: 'review-old', file, groups: [{ mapping: { group: 'group-a', account: account.id, listing: security.listing }, batch_id: 'batch-old', source_lines: [2], preview: { issues: [], rows: [{ row: { id: 'candidate-old', line: 2, value: null, issues: [] }, status: 'new' }] } }] };
  let checks = 0, receiptReads = 0, receiptResponse = { file_receipt: null }, catalogFiles = [file];
  const calls = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') { checks++; if (checks === 1 || checks === 3) throw Error('合成核验中断'); return { ...boot, access_id: `confirm-new-${checks}` }; }
    if (command === 'identity_action' && args.request.action === 'finance') {
      const operation = args.request.operation;
      calls.push([args.request.access_id, operation.action]);
      if (operation.action === 'file_confirm') throw Error('合成确认回包中断');
      if (operation.action === 'file_receipt') { receiptReads++; return { ...boot, access_id: args.request.access_id, finance: { readonly: false, unlocked: true, location: 'original-vault', accounts: [account], securities: [security], files: catalogFiles, receipt: null, ...receiptResponse, snapshot: null } }; }
      return { ...boot, access_id: args.request.access_id, finance: { readonly: false, unlocked: true, location: 'original-vault', accounts: [account], securities: [security], files: catalogFiles, file: operation.action === 'file_source' ? file : null, receipt: null, file_receipt: null, file_review: operation.action === 'file_prepare' ? review : null, snapshot: null } };
    }
    throw Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const flow = () => host.querySelector('[aria-label="文件导入与对账"]');
  const button = label => [...host.querySelectorAll('button')].find(item => item.textContent.includes(label));
  const choose = async (label, value) => act(async () => { const control = flow()?.querySelector(`[aria-label="${label}"]`); assert.ok(control); Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set.call(control, value); control.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 10)); });
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await act(async () => { host.querySelector('button[aria-label="投资终端"]')?.click(); await new Promise(resolve => setTimeout(resolve, 20)); });
    await choose('已保存来源', file.id);
    await choose('账户映射 AAA', account.id);
    await choose('证券映射 AAA', security.listing);
    await act(async () => { button('生成整文件预览').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    await act(async () => { const input = flow().querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '合成审阅'); input.dispatchEvent(new Event('input', { bubbles: true })); flow().querySelector('.review-check input').click(); });
    await act(async () => { button('确认整文件写入').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(calls.filter(([, action]) => action === 'file_confirm').length, 1);
    await openSessionSettings(host);
    await act(async () => { button('检查在线会话')?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(host.querySelector('.workspace-ledger'), null);
    receiptResponse = { file_receipt: { file_id: file.id, review_id: 'another-review', commits: [] } };
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { button('检查当前会话')?.click(); await new Promise(resolve => setTimeout(resolve, 25)); });
    await act(async () => { host.querySelector('button[aria-label="投资终端"]')?.click(); await new Promise(resolve => setTimeout(resolve, 25)); });
    assert.equal(flow()?.querySelector('[aria-label="已保存来源"]')?.value, file.id, 'the original source remains selected for receipt reconciliation');
    assert.ok(calls.some(([grant, action]) => grant === 'confirm-new-2' && action === 'file_receipt'), 'the new access reads the original receipt');
    assert.match(flow().textContent, /确认结果尚不确定/);
    assert.equal(flow().querySelector('[aria-label="已保存来源"]').disabled, true);
    assert.equal(button('生成整文件预览')?.disabled, true);
    receiptResponse = { file_receipt: { file_id: file.id, review_id: review.id, commits: [{}] } };
    await act(async () => { button('读取文件确认回执').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.match(flow().textContent, /确认结果尚不确定/, 'a receipt with damaged commit entries cannot unlock confirmation');
    receiptResponse = {};
    await act(async () => { button('读取文件确认回执').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.match(flow().textContent, /确认结果尚不确定/, 'missing receipt state still cannot release the pending confirmation');
    receiptResponse = { file_receipt: null };
    await act(async () => { button('读取文件确认回执').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.match(flow().textContent, /未发现此文件确认回执/);
    assert.equal(flow().querySelector('[aria-label="文件确认预览"]'), null, 'an old review is never restored');
    assert.equal(calls.filter(([, action]) => action === 'file_prepare').length, 1, 'no automatic preview');
    assert.equal(calls.filter(([, action]) => action === 'file_confirm').length, 1, 'no automatic retry');
    await choose('账户映射 AAA', account.id);
    await choose('证券映射 AAA', security.listing);
    await act(async () => { button('生成整文件预览').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    await act(async () => { const input = flow().querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '合成重新审阅'); input.dispatchEvent(new Event('input', { bubbles: true })); flow().querySelector('.review-check input').click(); });
    await act(async () => { button('确认整文件写入').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    receiptResponse = { file_receipt: { file_id: file.id, review_id: review.id, commits: [{ imported: [], skipped: [] }] } };
    catalogFiles = [];
    await openSessionSettings(host);
    await act(async () => { button('检查在线会话')?.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { button('检查当前会话')?.click(); await new Promise(resolve => setTimeout(resolve, 25)); });
    await act(async () => { host.querySelector('button[aria-label="投资终端"]')?.click(); await new Promise(resolve => setTimeout(resolve, 25)); });
    assert.ok(calls.some(([grant, action]) => grant === 'confirm-new-4' && action === 'file_receipt'));
    assert.ok(calls.some(([grant, action]) => grant === 'confirm-new-4' && action === 'file_source'), 'a paged-out archive is read by exact ID');
    assert.match(flow().textContent, /文件已确认/);
    assert.equal(flow().querySelector('[aria-label="文件确认预览"]'), null);
    assert.equal(calls.filter(([, action]) => action === 'file_confirm').length, 2, 'a receipt reread never retries confirmation');
    assert.ok(receiptReads >= 4);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a network-error recheck retains the draft but cannot reopen protected finance', async () => {
  const profile = { authority: 'local-fixture', user_id: '99999999999999999999999999999999', username: '网络验收', email: 'network@local.invalid', device_id: 'device-9', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-9', finance: null };
  let checks = 0, financeCalls = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') { financeCalls++; return { ...boot, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null, market_tool_notes: [],
    } }; }
    if (command === 'identity_action' && args.request.action === 'check') {
      checks++;
      return checks === 1 ? { ...boot, error: 'NETWORK_UNAVAILABLE', message: '网络暂时不可用。' }
        : { ...boot, message: '在线会话与设备仍有效。' };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    await act(async () => { const evidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(evidence, '待保存的网络草稿');
      evidence.dispatchEvent(new Event('input', { bubbles: true })); });
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(host.querySelector('.investment-workspace:not(.is-guest)'), 'a network error must not revoke the current identity');
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.equal(Boolean(host.querySelector('.workspace-ledger')), false, 'an unsuccessful session check must remove the cached private ledger');
    assert.equal(Boolean(host.querySelector('.ledger-entry-card form input[maxlength="100"]')), false, 'the draft stays only in recovery memory until the identity is verified');
    assert.match(host.querySelector('[aria-label="当前身份状态"]')?.textContent ?? '', /状态待核验/);
    const before = financeCalls;
    await act(async () => { host.querySelector('button[aria-label="市场观察台"]')?.click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(financeCalls, before, 'an unverified session cannot issue protected finance requests');
    await openSessionSettings(host);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查在线会话')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(checks, 2);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    const retainedEvidence = host.querySelector('.ledger-entry-card form input[maxlength="100"]');
    assert.equal(retainedEvidence?.value, '待保存的网络草稿');
    assert.equal([...host.querySelectorAll('button')].find(button => button.textContent.includes('刷新账本'))?.disabled, true, 'unsaved draft must still guard a destructive refresh');
    await act(async () => { host.querySelector('button[aria-label="市场观察台"]')?.click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.ok(financeCalls > before, 'successful recheck permits a fresh current-identity read without discarding the draft');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a lost current-device revoke receipt suspends finance until a fresh session check', async () => {
  const profile = { authority: 'local-fixture', user_id: '77777777777777777777777777777777', username: '当前设备', email: 'current@local.invalid', device_id: 'device-current', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [{ id: 'device-current', label: '本机', revoked: 0, active: true }], message: '', error: null, access_id: 'access-current', finance: null };
  let rejectRevoke, checks = 0, financeCalls = 0;
  const pendingRevoke = new Promise((_, reject) => { rejectRevoke = reject; });
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') { financeCalls++; return { ...boot, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } }; }
    if (command === 'identity_action' && args.request.action === 'revoke') return pendingRevoke;
    if (command === 'identity_action' && args.request.action === 'check') { checks++; return { ...boot, message: '在线会话与设备仍有效。' }; }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await openSessionSettings(host);
    const currentRow = [...host.querySelectorAll('.session-device-list > li')].find(row => row.textContent.includes('当前设备'));
    assert.ok(currentRow);
    await act(async () => { currentRow.querySelector('button').click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.match(host.querySelector('[aria-label="当前身份状态"]')?.textContent ?? '', /状态待核验/);
    const beforePendingRead = financeCalls;
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('刷新账本')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(financeCalls, beforePendingRead, 'revocation in progress must block protected finance requests');
    await act(async () => { rejectRevoke(new Error('当前设备撤销回执中断')); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.match(host.textContent, /财务访问尚未就绪/);
    assert.match(host.textContent, /当前设备撤销回执中断/);
    const beforeRecovery = financeCalls;
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('检查当前会话')).click();
      await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(checks, 1);
    assert.doesNotMatch(host.textContent, /财务访问尚未就绪/);
    assert.ok(financeCalls > beforeRecovery);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a lost other-device revoke receipt leaves current finance available', async () => {
  const profile = { authority: 'local-fixture', user_id: '88888888888888888888888888888888', username: '其他设备', email: 'other@local.invalid', device_id: 'device-current', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [{ id: 'device-other', label: '另一台', revoked: 0, active: true }], message: '', error: null, access_id: 'access-current', finance: null };
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') return { ...boot, finance: {
      readonly: false, unlocked: true, location: 'fixture-vault', accounts: [], securities: [], files: [], receipt: null, snapshot: null,
    } };
    if (command === 'identity_action' && args.request.action === 'revoke') throw new Error('其他设备撤销回执中断');
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await enterPrivateWorkspace(host);
    await openSessionSettings(host);
    const otherRow = [...host.querySelectorAll('.session-device-list > li')].find(row => row.textContent.includes('另一台'));
    assert.ok(otherRow);
    await act(async () => { otherRow.querySelector('button').click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.match(host.textContent, /其他设备撤销回执中断/);
    await act(async () => host.querySelector('button[aria-label="投资终端"]')?.click());
    assert.doesNotMatch(host.textContent, /财务访问尚未就绪/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('offline entry remains visibly unverified and offers an online recheck', async () => {
  const profile = { authority: 'local-fixture', user_id: '44444444444444444444444444444444', username: '离线验收', email: 'offline@local.invalid', device_id: 'device-4', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'offline', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '离线使用：尚未检查远端撤销；本地解锁不代表在线认证。', error: null, access_id: 'access-4', finance: null };
  const calls = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'offline';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'check') { calls.push('check'); return { ...boot, mode: 'online', message: '在线会话与设备仍有效。' }; }
    if (command === 'identity_action' && args.request.action === 'finance') throw new Error('隔离财务通道未接入');
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
  assert.match(host.querySelector('[aria-label="当前身份状态"]')?.textContent ?? '', /离线.*未核验撤销/);
  assert.equal(host.querySelector('[aria-label="当前身份状态"]').hidden, true, 'normal result pages do not display account diagnostics');
  await openPersonalCenter(host);
  await act(async()=>host.querySelector('.personal-center-page .personal-identity-card').click());
  assert.equal(host.querySelector('[aria-label="当前身份状态"]').hidden, false, 'the existing account page retains actionable session diagnostics');
  const recheck = [...host.querySelectorAll('button')].find(button => button.textContent.includes('重新验证在线会话'));
  assert.ok(recheck);
  await act(async () => { recheck.click(); await new Promise(resolve => setTimeout(resolve, 10)); });
  assert.deepEqual(calls, ['check']);
  assert.equal(host.querySelector('[aria-label="当前身份状态"]'), null, 'successful recheck removes the actionable offline warning');
  await act(async () => { root.unmount(); }); host.remove();
});

test('normal product build does not expose engineering probes in signed-in settings', async () => {
  const profile = { authority: 'local-fixture', user_id: '55555555555555555555555555555555', username: '正式入口', email: 'product@local.invalid', device_id: 'device-5', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences: null,
    devices: [], message: '', error: null, access_id: 'access-5', finance: null };
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, foundationProbe: false, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') throw new Error('隔离财务通道未接入');
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(Identity, { bridge, engineering: h('span', null, '工程探针入口') })); await new Promise(resolve => setTimeout(resolve, 40)); });
  await openSessionSettings(host);
  assert.ok(host.querySelector('.investment-workspace'));
  assert.equal(host.querySelector('.workspace-engineering-access'), null);
  assert.doesNotMatch(host.textContent, /工程探针入口/);
  assert.doesNotMatch(host.textContent, /工程验证工具/);
  assert.equal(host.querySelector('.settings-sample'), null);
  await act(async () => { root.unmount(); }); host.remove();
});

test('signed-in report currency rejects a wrong native receipt before changing workspace state', async () => {
  const profile = { authority: 'local-fixture', user_id: '66666666666666666666666666666666', username: '报告币验收', email: 'currency@local.invalid', device_id: 'device-6', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const preferences = { revision: 4, feature_review: {}, hide_financial_data: false, report_currency: null, ai_execution_enabled: false };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences,
    devices: [], message: '', error: null, access_id: 'access-6', finance: null };
  const requests = [];
  let returned = { ...preferences, revision: 5, report_currency: 'USD' };
  let saveError = null;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') throw new Error('隔离财务通道未接入');
    if (command === 'identity_action' && args.request.action === 'save_preferences') {
      requests.push(args.request);
      return { ...boot, preferences: returned, message: saveError ? '设置保存失败。' : '已保存设置。', error: saveError };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await openSessionSettings(host);
    const card = host.querySelector('[aria-label="工作区与报表口径"]');
    const select = card.querySelector('[aria-label="默认报告币"]');
    await act(async () => {
      Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set.call(select, 'CNY');
      select.dispatchEvent(new Event('change', { bubbles: true }));
    });
    const save = () => [...card.querySelectorAll('button')].find(button => button.textContent.includes('保存报告币偏好'));
    await act(async () => { save().click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(requests[0]?.expected_revision, 4);
    assert.equal(requests[0]?.report_currency, 'CNY');
    assert.equal(select.value, 'CNY', 'a wrong receipt must not replace the user choice');
    assert.match(card.querySelector('[role="alert"]')?.textContent ?? '', /未确认|重读/);
    assert.doesNotMatch(card.querySelector('[role="status"]')?.textContent ?? '', /已保存/);

    saveError = 'PREFERENCES_CONFLICT';
    returned = { ...preferences, revision: 6, report_currency: 'USD' };
    await act(async () => { save().click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(select.value, 'CNY', 'an error response must not replace the unsaved user choice');
    assert.doesNotMatch(card.querySelector('[role="status"]')?.textContent ?? '', /已保存/);

    saveError = null;
    returned = { ...preferences, revision: 5, report_currency: 'CNY' };
    await act(async () => { save().click(); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.equal(requests[2]?.expected_revision, 4);
    assert.equal(select.value, 'CNY');
    assert.match(card.querySelector('[role="status"]')?.textContent ?? '', /已保存默认报告币/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('signed-in AI permission stays enabled when a disable receipt omits the choice', async () => {
  const profile = { authority: 'local-fixture', user_id: '77777777777777777777777777777777', username: 'AI权限验收', email: 'ai-permission@local.invalid', device_id: 'device-7', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const preferences = { revision: 4, feature_review: {}, hide_financial_data: false, report_currency: null, ai_execution_enabled: true };
  const boot = { mode: 'online', profile, profiles: [], sample: null, preferences,
    devices: [], message: '', error: null, access_id: 'access-7', finance: null };
  const requests = [];
  let returned = { revision: 5, feature_review: {}, hide_financial_data: false, report_currency: null };
  let saveError = null;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return boot;
    if (command === 'identity_action' && args.request.action === 'finance') throw new Error('隔离财务通道未接入');
    if (command === 'identity_action' && args.request.action === 'save_preferences') {
      requests.push(args.request);
      return { ...boot, preferences: returned, message: saveError ? '设置保存失败。' : '已保存设置。', error: saveError };
    }
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge:withBlankEconomicCheckpoint(bridge) })); await new Promise(resolve => setTimeout(resolve, 40)); });
    await openSessionSettings(host);
    await act(async()=>host.querySelector('.investment-settings').click());
    const aiEntry=host.querySelector('[data-settings-entry="ai"]');
    assert.ok(aiEntry, 'AI settings have their own current group entry');
    await act(async()=>aiEntry.click());
    const card = host.querySelector('[aria-label="AI 服务与模型"]');
    const clickChoice = async () => act(async () => {
      card.querySelector('[role="switch"][aria-label="允许 AI 分析"]').click();
      await new Promise(resolve => setTimeout(resolve, 10));
    });
    await clickChoice();
    assert.equal(requests[0]?.expected_revision, 4);
    assert.equal(requests[0]?.ai_execution_enabled, false);
    assert.equal(card.querySelector('[role="switch"]').getAttribute('aria-checked'), 'true');
    assert.match(card.querySelector('[role="alert"]')?.textContent ?? '', /回执|未确认|重读/);
    assert.doesNotMatch(card.querySelector('[role="status"]')?.textContent ?? '', /已关闭/);

    saveError = 'PREFERENCES_CONFLICT';
    returned = { ...preferences, revision: 6, ai_execution_enabled: false };
    await clickChoice();
    assert.equal(requests[1]?.expected_revision, 4);
    assert.equal(card.querySelector('[role="switch"]').getAttribute('aria-checked'), 'true');
    assert.doesNotMatch(card.querySelector('[role="status"]')?.textContent ?? '', /已关闭/);

    saveError = null;
    returned = { ...preferences, revision: 5, ai_execution_enabled: false };
    await clickChoice();
    assert.equal(requests[2]?.expected_revision, 4);
    assert.equal(card.querySelector('[role="switch"]').getAttribute('aria-checked'), 'false', 'only the verified native choice changes AI permission');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

for(const broken of ['missing','foreign'])test(`an ${broken} automatic account reply stops and permits one explicit retry`,async()=>{
 const profile={authority:'fixture',user_id:'12345678901234567890123456789012',username:'账本重试',email:'retry@local.invalid',device_id:'retry-device',verified_ms:1,expires_ms:Date.now()+60000};
 const boot={mode:'online',profile,profiles:[],preferences:null,devices:[],access_id:'retry-grant',finance:null,sample:null,message:'',error:null};
 const account={id:'retry-account',label:'隔离账户',currency:'CNY',opening:'10',opening_ms:1,evidence:'fixture'};
 const snapshot={account,as_of_ms:2,securities:[],trade_sources:{},view:{cash:'10',cash_fact_balance:'10',positions:[]},reversible_cash_ids:[],reversible_trade_ids:[],cash_events:[],trades:[]};
 let valid=false,reads=0;const operations=[];
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {identity:true};if(command==='identity_service_status')return 'ready';
  if(command==='identity_action'&&args.request.action==='boot')return boot;
  if(command==='identity_action'&&args.request.action==='finance'){
   const op=args.request.operation;operations.push(op.action);if(op.action==='read')reads++;
   return {...boot,finance:{unlocked:true,readonly:false,location:'retry-vault',accounts:[account],securities:[],files:[],receipt:null,snapshot:op.action==='read'?(valid?snapshot:broken==='foreign'?{...snapshot,account:{...account,id:'foreign-account'}}:null):null}};
  }
  throw Error('Unexpected isolated request');
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(Identity,{bridge:withBlankEconomicCheckpoint(bridge)}));await new Promise(resolve=>setTimeout(resolve,40));});
  await enterPrivateWorkspace(host);assert.ok(reads>=1&&reads<=2,'automatic reads must be bounded');const failed=reads;
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,100));});assert.equal(reads,failed,'busy/error renders must not restart the failed automatic read');
  assert.match(host.textContent,/账户账本回包.*不一致/);
  await chooseFixtureAccount(host,account.id);const selected=reads;
  valid=true;await act(async()=>{buttonIn(host,'刷新账本').click();await new Promise(resolve=>setTimeout(resolve,30));});
  assert.equal(reads,selected+1);assert.equal(host.querySelector('select[aria-label="当前账户"]')?.value,account.id,'retry retains the selected account');assert.doesNotMatch(host.textContent,/账户账本回包.*不一致/);
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,60));});assert.equal(reads,selected+1);
  assert.ok(operations.every(action=>['open','broker_holding_close_sources','fund_view','read','summary_scope_view','portfolio_return_history_page','summary_read','term_deposit_read'].includes(action)),'retry must not write financial records: '+operations.join(','));
 }finally{await act(async()=>root.unmount());host.remove();}
});
