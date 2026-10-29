import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: { enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true, disableCSSFileLoading: true, enableImageFileLoading: false } });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node']) globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { InvestmentWorkspace } = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('public home keeps original private ledger slots out of the confirmed layout', async () => {
  const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
  const props = { profile: { username: 'home-fixture', email: 'fixture@local.invalid', device_id: 'fixture' }, busy: false, devices: [], sample: '', sampleEnabled: true, onCheck() {}, onDevices() {}, onLogout() {}, onRevoke() {}, onSampleChange() {}, onSaveSample() {} };
  let failed = false, pending = false;
  const ledger = (page, navigate, draft, renderHome) => {
    if (page !== 'overview') return null;
    const slots = { locked: pending, marketSignals: h('p', null, '原市场线索已读取'), aiSignals: h('p', null, '原AI任务已读取'), reminders: h('section', { 'aria-label': '首页真实待办' }, failed ? '来源未核对，不推断没有待办' : '当前没有待办。') };
    return renderHome ? renderHome(pending ? { locked: true } : slots) : h('section', null, slots.marketSignals, slots.aiSignals, slots.reminders);
  };
  const render = async extra => { await act(async () => { root.render(h(InvestmentWorkspace, { ...props, ledger, ...extra })); await new Promise(resolve => setTimeout(resolve, 25)); }); };
  try {
    await render();
    assert.equal(host.querySelectorAll('.mobile-home').length, 1);
    assert.equal(host.querySelector('.mobile-home [aria-label="市场温度"]'),null);
    assert.equal(host.querySelector('.mobile-home [aria-label="AI今日重点"]'),null);
    assert.equal(host.querySelector('.mobile-home [aria-label="首页真实待办"]'),null);
    assert.equal(Boolean(host.querySelector('[aria-label="本周重要事件"]')), false);
    failed = true; await render();
    assert.ok(!host.querySelector('.mobile-home').textContent.includes('原市场线索已读取'));
    assert.ok(!host.querySelector('.mobile-home').textContent.includes('原AI任务已读取'));
    assert.ok(!host.querySelector('.mobile-home').textContent.includes('当前没有待办。'));
    pending = true; await render();
    assert.equal(Boolean(host.querySelector('[aria-label="首页真实待办"]')), false);
    assert.ok(!host.querySelector('.mobile-home').textContent.includes('私人资料未解锁'));
    assert.ok(host.querySelector('.mobile-bottom-nav button[aria-label="自选"]'));
    assert.ok(host.querySelector('.mobile-bottom-nav button[aria-label="研究"]'));
    pending = false; await render({ guest: true, ledger: undefined });
    assert.equal(Boolean(host.querySelector('[aria-label="首页真实待办"]')), false);
    await render({ preferences: { revision: 1, feature_review: {}, hide_financial_data: true } });
    assert.equal(Boolean(host.querySelector('[aria-label="首页真实待办"]')), false);
    assert.equal(host.querySelectorAll('.mobile-home').length, 1);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
