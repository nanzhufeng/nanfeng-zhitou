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
const { MeetingWorkflow } = await server.ssrLoadModule('/src/MeetingWorkflow.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('older exact return is reusable only when it matches the meeting period and scope', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const period = { index: 0, label: '2026-08', from_ms: 10, to_ms: 20 };
  const plan = { id: 'plan-1', draft: { scope_id: 'scope-1', currency: 'USD', calendar: { offset_minutes: 0 } }, scope: { label: 'Account scope' } };
  const frozen = { id: 'return-old', created_ms: 30, report: { draft: { query: { from_ms: 10,
    summary: { at_ms: 20, known_ms: 25, currency: 'USD', fund_scope: { id: 'scope-1', nav_max_age_ms: 604800000 }, valuation_policy: 'fund_assets_v3', market_max_age: 300000, fx_max_age: 300000 } } },
    result: { money_pnl: null, external_total: null, twr: { status: 'not_available' }, xirr: { status: { status: 'not_available' } }, approximate: null, issues: [] },
    sources: { flows: [], issues: [], fingerprint: 'return-source-old', opening: { total: null }, closing: { total: null } } } };
  const calls = [];let exits=0;
  let result = { ...frozen, report: { ...frozen.report, draft: { query: { ...frozen.report.draft.query,
    summary: { ...frozen.report.draft.query.summary, fund_scope: { id: 'other' } } } } } };
  const request = async operation => { calls.push(operation); return { portfolio_return_frozen: result }; };
  await act(async () => root.render(createElement(MeetingWorkflow, { plan, period, securities: [], request,
    onReview: () => {}, onExit: async () => {exits++;} })));
  const input = host.querySelector('input[aria-label="更早本期收益冻结 ID"]');
  assert.ok(input, 'older frozen returns must be reachable by exact ID');
  const click = async label => act(async () => host.querySelector(`button[aria-label="${label}"]`).click());
  await act(async () => { Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, frozen.id); input.dispatchEvent(new Event('input', { bubbles: true })); });
  await click('按精确 ID 读取本期收益');
  assert.deepEqual(calls.at(-1), { action: 'portfolio_return_by_id', id: frozen.id });
  assert.equal(host.querySelector('select[aria-label="已有本期收益"] option[value="return-old"]'), null,
    'a return from another scope must not be offered');
  assert.match(host.textContent, /不匹配/);
  result = { ...frozen, report: { ...frozen.report, draft: { query: { ...frozen.report.draft.query, from_ms: 11 } } } };
  await click('按精确 ID 读取本期收益');
  assert.equal(host.querySelector('select[aria-label="已有本期收益"] option[value="return-old"]'), null,
    'a return from another period must not be offered');
  result = { ...frozen, id: 'return-other' };
  await click('按精确 ID 读取本期收益');
  assert.equal(host.querySelector('select[aria-label="已有本期收益"] option[value="return-other"]'), null,
    'the reply must contain the exact ID the user requested');
  result = frozen;
  await click('按精确 ID 读取本期收益');
  assert.ok(host.querySelector('select[aria-label="已有本期收益"] option[value="return-old"]'));
  await act(async () => [...host.querySelectorAll('button')].find(button => button.textContent === '使用这份收益继续复盘').click());
  assert.match(host.querySelector('[aria-label="会议连续复盘流程"]')?.textContent ?? '', /复用本期已确认复盘/);
  assert.match(host.querySelector('[aria-label="会议连续复盘流程"]')?.textContent ?? '', /return-old/);
  const title=host.querySelector('[aria-label="复盘标题"]');assert.ok(title);
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'本期未保存复盘');title.dispatchEvent(new Event('input',{bubbles:true}));});
  const textClick=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);b.click();});
  await textClick('退出本期复盘流程');assert.equal(exits,0);assert.ok([...host.querySelectorAll('button')].find(b=>b.textContent==='继续编辑本期复盘'));
  await textClick('继续编辑本期复盘');assert.equal(title.value,'本期未保存复盘');
  await textClick('退出本期复盘流程');await textClick('丢弃本期未保存复盘并退出流程');assert.equal(exits,1);
  await act(async () => root.unmount()); host.remove();
});
