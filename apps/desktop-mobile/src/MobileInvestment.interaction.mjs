import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({ url: 'http://fixture.local.invalid', settings: { enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true, disableCSSFileLoading: true, enableImageFileLoading: false } });
for (const key of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'Event', 'MouseEvent', 'KeyboardEvent', 'Node']) globalThis[key] = key === 'window' ? window : window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act, useState } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { InvestmentWorkspace } = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const { AssetOverview } = await server.ssrLoadModule('/src/AssetOverview.tsx');
const { workspaceNavigation } = await server.ssrLoadModule('/src/workspaceNavigation.ts');
after(async () => { await server.close(); await window.happyDOM.close(); });
const props = { guest: true, profile: { username: 'fixture', email: 'fixture@local.invalid', device_id: 'fixture' }, busy: false, devices: [], sample: '', sampleEnabled: false, onCheck() {}, onDevices() {}, onLogout() {}, onRevoke() {}, onSampleChange() {}, onSaveSample() {} };
async function fixture(component, run) {
  const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
  try { await act(async () => root.render(component)); await run(host, root); }
  finally { await act(async () => root.unmount()); host.remove(); }
}
async function press(button) { assert.ok(button); await act(async () => { button.focus(); button.click(); }); }
test('phone and inner screen share exactly five bottom routes', async () => fixture(h(InvestmentWorkspace, props), async host => {
  const nav = host.querySelector('[aria-label="常用功能导航"]');
  assert.deepEqual([...nav.querySelectorAll('button')].map(b => b.textContent), ['首页', '市场', '自选', '研究', '资产']);
  assert.equal(nav.querySelector('[aria-current="page"]').textContent, '首页');
  await press([...nav.querySelectorAll('button')].find(b => b.textContent === '资产'));
  assert.equal(host.querySelector('main').dataset.page, 'portfolio');
  assert.equal(nav.querySelector('[aria-current="page"]').textContent, '资产');
  await press([...nav.querySelectorAll('button')].find(b => b.textContent === '自选'));
  assert.equal(host.querySelector('main').dataset.page, 'watchlist');
  assert.ok(host.querySelector('[aria-label="证券自选"]'));
}));
test('home contains market/change signals but no asset number or chart', async () => fixture(h(InvestmentWorkspace, props), async host => {
  const home = host.querySelector('.mobile-home');
  assert.ok(home.textContent.includes('市场温度'));
  assert.ok(home.textContent.includes('我的关注'));
  assert.doesNotMatch(home.textContent, /总资产|净资产|净值与基准|1,286,540/);
}));
test('avatar opens all eleven original routes and direct settings without login', async () => fixture(h(InvestmentWorkspace, props), async host => {
  await press(host.querySelector('[aria-label="打开个人菜单"]'));
  let menu = host.querySelector('[role="dialog"]');
  assert.equal(menu.getAttribute('aria-label'), '个人菜单');
  assert.ok(menu.textContent.includes('访客'));
  await press([...menu.querySelectorAll('button')].find(b => b.textContent.startsWith('全部功能')));
  menu = host.querySelector('[role="dialog"]');
  assert.deepEqual([...menu.querySelectorAll('.all-functions-grid button')].map(b => b.textContent), workspaceNavigation.map(item => item.label));
  await press([...menu.querySelectorAll('button')].find(b => b.textContent === '设置'));
  assert.equal(host.querySelector('[role="dialog"]'), null);
  assert.equal(host.querySelector('main').dataset.page, 'settings');
}));
test('closing personal menu restores avatar focus without changing route', async () => fixture(h(InvestmentWorkspace, props), async host => {
  const avatar = host.querySelector('[aria-label="打开个人菜单"]'); avatar.focus();
  await press(avatar);
  await act(async () => host.querySelector('[role="dialog"]').dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  assert.equal(document.activeElement, avatar);
  assert.equal(host.querySelector('main').dataset.page, 'overview');
}));
test('opening menus and resizing do not unmount the identity-owned draft', async () => {
  let mounts = 0;
  function Draft() { const [value, setValue] = useState(() => { mounts++; return ''; }); return h('input', { 'aria-label': 'fixture draft', value, onChange: e => setValue(e.target.value) }); }
  await fixture(h(InvestmentWorkspace, { ...props, guest: false, ledger: () => h(Draft) }), async host => {
    const input = host.querySelector('[aria-label="fixture draft"]');
    const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    await act(async () => { setter.call(input, '保留草稿'); input.dispatchEvent(new window.Event('input', { bubbles: true })); });
    await press(host.querySelector('[aria-label="打开个人菜单"]'));
    await act(async () => window.dispatchEvent(new window.Event('resize')));
    await press(host.querySelector('[aria-label="关闭个人菜单"]'));
    assert.equal(host.querySelector('[aria-label="fixture draft"]'), input);
    assert.equal(input.value, '保留草稿'); assert.equal(mounts, 1);
  });
});
test('asset figures and visualization are separate, with working category and period controls', async () => fixture(h(AssetOverview, { currency: 'USD', assets: '125.50', netAssets: null, liabilities: null, sourceStatus: '来源不完整' }), async host => {
  assert.match(host.querySelector('[aria-label="资产数据概览"]').textContent, /125\.50/);
  assert.equal(host.querySelector('[aria-label="资产可视化"]'), null);
  await press(host.querySelector('.asset-visual-entry'));
  const dialog = host.querySelector('[aria-label="资产可视化"]');
  assert.ok(dialog); assert.doesNotMatch(dialog.textContent, /125\.50/);
  await press([...dialog.querySelectorAll('button')].find(b => b.textContent === '个股盈亏'));
  await press([...dialog.querySelectorAll('button')].find(b => b.textContent === '近3月'));
  assert.match(dialog.querySelector('.asset-analysis-canvas').textContent, /个股盈亏 · 近3月/);
  assert.ok(dialog.querySelector('[role="status"]'), 'missing asset source has an explicit state');
  assert.equal(dialog.querySelector('canvas, svg, [data-reading-source]'),null,'unread assets do not invent a curve or frozen result');
  await press([...dialog.querySelectorAll('button')].find(b => b.textContent === '返回资产'));
  assert.equal(host.querySelector('[aria-label="资产可视化"]'), null);
  assert.ok(document.activeElement === host.querySelector('.asset-visual-entry'), 'focus returns to the visualization entry');
}));
