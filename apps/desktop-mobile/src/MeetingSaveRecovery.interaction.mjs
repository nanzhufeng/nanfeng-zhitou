import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { MeetingCalendarPanel } = await server.ssrLoadModule('/src/MeetingCalendarPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

const scope = { id: 'scope-1', label: '合成组合', confirmed_ms: 1, cash_accounts: [], groups: [] };
const draft = { label: '月度核对', scope_id: scope.id, currency: 'CNY',
  calendar: { frequency: 'monthly', start_month: '2026-01', offset_minutes: 480 }, reason: '本人计划' };
const preview = { token: 'exact-token-1', prepared_ms: 100, prepared: { kind: 'plan', value: { draft, scope } } };
function setInput(input, value) {
  if (input.tagName === 'TEXTAREA') input.value = value;
  else Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, value);
  input.dispatchEvent(new window.Event('input', { bubbles: true }));
  input.dispatchEvent(new window.Event('change', { bubbles: true }));
}
function click(host, label) {
  const button = [...host.querySelectorAll('button')].find(x => x.textContent === label);
  assert.ok(button, label);
  button.click();
}

test('lost meeting save response requires exact persisted token before unlocking', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  let stored = false, failRead = false, writes = 0;
  const request = async operation => {
    if (operation.action === 'meeting_view') {
      if (failRead) throw new Error('history unavailable');
      return { meeting_view: { now_ms: 200, plans: stored ? [{ id: 'plan-1', preview_token: preview.token,
        created_ms: 150, algorithm: 'calendar', draft, scope }] : [], archives: [], cancellations: [],
        plan_states: [], selection: null } };
    }
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { scopes: [scope] } };
    if (operation.action === 'meeting_plan_prepare') return { meeting_preview: preview };
    if (operation.action === 'meeting_finish' && operation.publish) {
      writes++; stored = true; throw new Error('reply lost after commit');
    }
    throw new Error(`unexpected ${operation.action}`);
  };
  try {
    await act(async () => root.render(createElement(MeetingCalendarPanel, { readonly: false, securities: [], request })));
    await act(async () => click(host, '读取会议日历'));
    await act(async () => click(host, '读取会议组合范围'));
    await act(async () => setInput(host.querySelector('[aria-label="会议计划名称"]'), draft.label));
    await act(async () => { const select = [...host.querySelectorAll('select')].find(x => x.closest('label')?.textContent.includes('精确组合范围')); assert.ok(select); select.value = scope.id; select.dispatchEvent(new window.Event('change', { bubbles: true })); });
    await act(async () => setInput(host.querySelector('[aria-label="会议起始年月"]'), draft.calendar.start_month));
    await act(async () => setInput(host.querySelector('[aria-label="会议固定时差"]'), '480'));
    await act(async () => setInput(host.querySelector('[aria-label="会议计划说明"]'), draft.reason));
    assert.equal([...host.querySelectorAll('button')].find(x => x.textContent === '预览会议日历计划').disabled, false, JSON.stringify({select:[...host.querySelectorAll('select')].map(x=>x.value),offset:host.querySelector('[aria-label="会议固定时差"]').value}));
    await act(async () => click(host, '预览会议日历计划'));
    assert.ok(host.querySelector('[aria-label="确认会议记录"]'), host.textContent.slice(-500));
    await act(async () => host.querySelector('[aria-label="确认会议记录"]').click());
    await act(async () => click(host, '确认保存会议记录'));
    assert.match(host.textContent, /原令牌 exact-token-1 的会议写入结果未确定/);
    assert.equal(writes, 1);
    assert.equal(host.querySelector('[aria-label="会议计划名称"]').value, draft.label);
    assert.equal([...host.querySelectorAll('button')].find(x => x.textContent === '确认保存会议记录').disabled, true);

    failRead = true;
    const recovery = [...host.querySelectorAll('button')].find(button => button.textContent === '按原令牌核对会议历史');
    assert.ok(recovery);
    assert.equal(recovery.closest('[hidden]'), null, 'recovery remains visible while original preview is retained');
    await act(async () => click(host, '按原令牌核对会议历史'));
    assert.match(host.textContent, /仍禁止再次写入/);
    assert.equal(writes, 1);
    failRead = false;
    await act(async () => click(host, '按原令牌核对会议历史'));
    assert.match(host.textContent, /已核对原令牌 exact-token-1/);
    assert.equal(writes, 1);
    assert.equal(host.querySelector('[aria-label="会议计划名称"]').value, '');
  } finally { await act(async () => root.unmount()); host.remove(); }
});
