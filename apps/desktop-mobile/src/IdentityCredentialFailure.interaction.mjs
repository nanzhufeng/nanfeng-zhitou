import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node']) {
  globalThis[name] = name === 'window' ? window : window[name];
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { Identity } = await server.ssrLoadModule('/src/Identity.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('secure storage failure stays visible in Settings without unlocking finance or claiming login', async () => {
  const feedback = '系统安全存储资源错误（Windows 8）：本地密钥操作未完成。请保留数据目录，排查系统凭据存储后重试；此错误不代表密码错误或凭据容量已满。';
  let financeCalls = 0;
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, foundationProbe: false };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') throw feedback;
    if (command === 'identity_action' && args.request.action === 'finance') financeCalls++;
    throw new Error('unexpected fixture operation');
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge })); await new Promise(resolve => setTimeout(resolve, 30)); });
    assert.ok(host.querySelector('.investment-workspace.is-guest'));
    assert.equal(host.querySelector('.workspace-ledger'), null);
    const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(b=>!b.closest('[hidden],[inert]')&&(b.textContent===label||b.getAttribute('aria-label')===label||[...b.querySelectorAll('span')].some(s=>s.textContent===label)));assert.ok(button,label);button.click();});
    await click('打开个人中心');await click('设置');await click('账号与安全');await click('登录设备');await click('登录与账号管理');
    assert.ok([...host.querySelectorAll('[role="alert"]')].some(el => el.textContent === feedback));
    assert.ok(host.querySelector('#identity-entry'));
    assert.ok(host.querySelector('input[autocomplete="username"]'));
    assert.equal(financeCalls, 0);
    assert.doesNotMatch(host.textContent, /已登录|登录成功/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
