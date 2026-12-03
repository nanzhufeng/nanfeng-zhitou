import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node', 'MutationObserver', 'ResizeObserver'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
globalThis.requestAnimationFrame = window.requestAnimationFrame.bind(window);
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { FeatureReviewPanel } = await server.ssrLoadModule('/src/FeatureReviewPanel.tsx');
const { Identity } = await server.ssrLoadModule('/src/Identity.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });
const choice = host => host.querySelector('select[aria-label="基金的审阅决定"]');
const click = async (host, label) => act(async () => {
  const button = [...host.querySelectorAll('button')].find(el => !el.closest('[hidden],[inert]') && (el.textContent === label || el.getAttribute('aria-label') === label || [...el.querySelectorAll('span')].some(span => span.textContent === label)));
  assert.ok(button, label); assert.equal(button.disabled, false); button.click();
});
const visible=element=>!element.closest('[hidden],[inert]');
async function settingsGroup(host,id){
 const state=()=>host.querySelector('.investment-workspace')?.dataset;
 if(state()?.page!=='settings'){await click(host,'资产');await click(host,'打开个人中心');await click(host,'设置');}
 if([...host.querySelectorAll('button')].some(b=>visible(b)&&b.getAttribute('aria-label')==='返回关于与功能审阅'))await click(host,'返回关于与功能审阅');
 for(let i=0;state()?.settingsGroup!=='index'&&i<8;i++)await act(async()=>{const back=[...host.querySelectorAll('.settings-detail-heading > button')].find(visible);assert.ok(back,'current visible settings back');back.click()});
 assert.equal(state()?.settingsGroup,'index');
 if(id==='review'){await click(host,'关于与功能审阅');await click(host,'功能审阅');}
 if(id==='currency'){await click(host,'外观与显示');await click(host,'报表币种');}
 if(id==='ai')await click(host,'AI与服务');
 if(id==='privacy'){await click(host,'账号与安全');await click(host,'隐私与授权');}
}
const choose = async (host, value) => act(async () => {
  assert.ok(visible(choice(host)),'decision must be reached through its visible entry');assert.equal(choice(host).disabled,false);choice(host).value = value; choice(host).dispatchEvent(new window.Event('change', { bubbles: true }));
});

test('feature review rejects a changed decision and preserves the user draft until an exact receipt', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  let exact = false;
  try {
    await act(async () => root.render(h(FeatureReviewPanel, {
      preferences: { revision: 4, feature_review: { accounts_import: 'keep' } }, disabled: false,
      onSave: async value => ({ ...value, revision: 5, feature_review: exact ? Object.fromEntries(Object.entries(value.feature_review).reverse()) : { accounts_import: 'keep', funds: 'defer' } }),
    })));
    await choose(host, 'adjust_entry'); await click(host, '保存功能审阅');
    assert.equal(choice(host).value, 'adjust_entry', 'wrong receipt must not replace the draft');
    assert.match(host.querySelector('[role="alert"]')?.textContent ?? '', /回执.*不一致|未确认/);
    assert.equal(host.querySelector('[role="status"]'), null);
    exact = true; await click(host, '保存功能审阅');
    assert.match(host.querySelector('[role="status"]')?.textContent ?? '', /已保存.*版本 5/);
    assert.equal(choice(host).value, 'adjust_entry');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('feature review refuses omitted, extra, malformed and stale receipts while explicit deletion succeeds', async () => {
  const changes = [
    value => ({ ...value, feature_review: {} }),
    value => ({ ...value, feature_review: { ...value.feature_review, funds: 'keep' } }),
    value => ({ ...value, feature_review: { ...value.feature_review, research: 'defer' } }),
    value => ({ ...value, feature_review: undefined }),
    value => ({ ...value, feature_review: null }),
    value => ({ ...value, feature_review: [] }),
    value => ({ ...value, feature_review: { accounts_import: 'unknown' } }),
    () => null,
    value => ({ ...value, revision: undefined }),
    value => ({ ...value, revision: 4 }),
    value => ({ ...value, revision: 4.5 }),
    value => ({ ...value, revision: Number.MAX_SAFE_INTEGER + 1 }),
  ];
  for (const change of changes) {
    const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
    try {
      await act(async () => root.render(h(FeatureReviewPanel, {
        preferences: { revision: 4, feature_review: { accounts_import: 'keep', funds: 'defer' } }, disabled: false,
        onSave: async value => change({ ...value, revision: 5 }),
      })));
      await choose(host, ''); await click(host, '保存功能审阅');
      assert.equal(choice(host).value, '');
      assert.ok(host.querySelector('[role="alert"]'));
      assert.equal(host.querySelector('[role="status"]'), null);
    } finally { await act(async () => root.unmount()); host.remove(); }
  }
  const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
  try {
    await act(async () => root.render(h(FeatureReviewPanel, {
      preferences: { revision: 4, feature_review: { funds: 'defer' } }, disabled: false,
      onSave: async value => ({ ...value, revision: 5 }),
    })));
    await choose(host, ''); await click(host, '保存功能审阅');
    assert.match(host.querySelector('[role="status"]')?.textContent ?? '', /已保存/);
    assert.equal(choice(host).value, '');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('the real Identity save path rejects a coherent but wrong feature map before adopting the revision', async () => {
  const profile = { authority: 'fixture', user_id: 'fixture-owner', username: '回执核对', email: 'receipt@local.invalid', device_id: 'fixture-device', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const preferences = { revision: 4, feature_review: { accounts_import: 'keep' }, hide_financial_data: false, report_currency: null, ai_execution_enabled: false };
  const result = { profile, preferences, profiles: [], devices: [], access_id: '', finance: null, sample: null, mode: 'online', message: '', error: null };
  let exact = false; const requests = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, foundationProbe: false };
    if (command === 'identity_service_status') return 'ready';
    assert.equal(command, 'identity_action'); const request = args.request; requests.push(request);
    if (request.action === 'boot') return result;
    assert.equal(request.action, 'save_preferences');
    return { ...result, preferences: { ...preferences, revision: 5,
      feature_review: exact ? request.feature_review : { accounts_import: 'defer' } } };
  } };
  const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge })); await new Promise(resolve => setTimeout(resolve, 30)); });
    await settingsGroup(host,'review'); await choose(host, 'adjust_entry'); await click(host, '保存功能审阅');
    assert.equal(choice(host).value, 'adjust_entry');
    assert.ok([...host.querySelectorAll('[role="alert"]')].some(el => /回执.*不一致|未确认/.test(el.textContent)));
    assert.doesNotMatch(host.textContent, /功能审阅已保存/);
    exact = true; await click(host, '保存功能审阅');
    assert.equal(requests.at(-1).expected_revision, 4, 'rejected receipt must not become the current revision');
    assert.deepEqual(requests.at(-1).feature_review, { accounts_import: 'keep', funds: 'adjust_entry' });
    assert.match(host.textContent, /功能审阅已保存.*版本 5/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('Identity privacy, report currency and AI saves retain the full existing decision map', {timeout:10000}, async () => {
  const profile = { authority: 'fixture', user_id: 'settings-owner', username: '设置核对', email: 'settings@local.invalid', device_id: 'settings-device', verified_ms: 1000, expires_ms: Date.now() + 60000 };
  const decisions = { accounts_import: 'keep', funds: 'adjust_entry', research: 'defer' };
  let preferences = { revision: 4, feature_review: decisions, hide_financial_data: false, report_currency: null, ai_execution_enabled: false };
  const requests = [];
  const response = () => ({ profile, preferences, profiles: [], devices: [], access_id: '', finance: null, sample: null, mode: 'online', message: '', error: null });
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    if (command === 'build_capabilities') return { identity: true, foundationProbe: false };
    if (command === 'identity_service_status') return 'ready';
    assert.equal(command, 'identity_action'); const request = args.request;
    if (request.action === 'boot') return response();
    assert.equal(request.action, 'save_preferences');
    assert.deepEqual(request.feature_review, decisions);
    assert.equal(request.expected_revision, preferences.revision);
    requests.push(request);
    preferences = { revision: preferences.revision + 1, feature_review: { ...request.feature_review },
      hide_financial_data: request.hide_financial_data, report_currency: request.report_currency, ai_execution_enabled: request.ai_execution_enabled };
    return response();
  } };
  const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge })); await new Promise(resolve => setTimeout(resolve, 30)); });
    await settingsGroup(host,'currency');
    await act(async () => { const select = host.querySelector('[aria-label="默认报告币"]'); select.value = 'CNY'; select.dispatchEvent(new window.Event('change', { bubbles: true })); });
    await click(host, '保存报告币偏好');
    assert.equal(preferences.report_currency, 'CNY');
    await settingsGroup(host,'ai');
    await click(host, '允许 AI 分析');
    assert.equal(preferences.ai_execution_enabled, true);
    await settingsGroup(host,'privacy');
    await act(async () => host.querySelector('[aria-label="确认隐藏会丢弃未保存草稿"]').click());
    await click(host, '隐藏财务内容');
    assert.equal(preferences.hide_financial_data, true);
    await click(host, '显示财务内容');
    assert.equal(preferences.hide_financial_data, false);
    assert.deepEqual(requests.map(request => request.expected_revision), [4, 5, 6, 7]);
    assert.deepEqual(preferences.feature_review, decisions);
    // Hidden, retained backup panels can report browser capability gaps; inspect the current page only.
    // Compare text, never a Happy DOM element whose assertion formatting expands the entire document.
    assert.deepEqual([...host.querySelectorAll('[role="alert"]')].filter(el=>!el.closest('[hidden],[inert]')).map(el=>el.textContent), []);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
