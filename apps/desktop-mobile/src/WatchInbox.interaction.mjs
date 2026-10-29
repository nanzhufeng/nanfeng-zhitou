import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'Event', 'MouseEvent', 'Node']) {
  globalThis[name] = name === 'window' ? window : window[name];
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { WatchPanel } = await server.ssrLoadModule('/src/WatchPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('alerts route reads a real local inbox and opens the exact notification job', async () => {
  const calls = [];
  const report = (id, created) => ({
    job: { id, task_key: id, roots: [], scope: { owner: 'owner', catalog: 'catalog', entity: 'instrument' } },
    state: 'ready', runs: [], known_cost: '0', unknown_cost_attempts: [], remaining_budget: '3', next_due_ms: null,
    notifications: [{ id: `notice-${id}`, job_id: id, title: `提醒 ${id}`, kind: 'source_changed', created_ms: created, data_cutoff_ms: created, dedup_key: id, action: { kind: 'inspect_job', id } }],
  });
  const view = { reports: [report('watch-1', 100), report('watch-2', 200)], facts: [] };
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  await act(async () => {
    root.render(h(WatchPanel, { readonly: true, securities: [], inbox: true, request: async operation => { calls.push(operation.action); return { watch_view: view }; } }));
    await new Promise(resolve => setTimeout(resolve, 0));
  });
  assert.deepEqual(calls, ['watch_view']);
  const inbox = host.querySelector('[aria-label="本地提醒收件箱"]');
  assert.ok(inbox);
  assert.match(inbox.textContent, /提醒 watch-2.*提醒 watch-1/s);
  const open = [...inbox.querySelectorAll('article')].find(article => article.textContent.includes('提醒 watch-2'))?.querySelector('button');
  assert.ok(open);
  await act(async () => { open.click(); });
  assert.equal(host.querySelector('[aria-label="观察任务选择"]').value, 'watch-2');
  assert.equal(host.querySelector('[aria-label="本地观察与提醒"]').open, true);
  await act(async () => { root.unmount(); });
  host.remove();
});

test('handling a notice needs preview confirmation, then refreshes its persisted local state', async () => {
  const calls = [];
  let saved = false;
  const report = { job: { id: 'watch-1', task_key: '观察任务', roots: [], scope: { owner: 'owner', catalog: 'catalog', entity: 'instrument' } },
    state: 'ready', runs: [], known_cost: '0', unknown_cost_attempts: [], remaining_budget: '3', next_due_ms: null,
    notifications: [{ id: 'notice-1', job_id: 'watch-1', title: '来源变化', created_ms: 100, data_cutoff_ms: 100, dedup_key: 'notice-1', action: { kind: 'inspect_job', id: 'watch-1' } }] };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'watch_view') return { watch_view: { reports: [report], facts: [], handling: saved ? [{ id: 'handling-1', notification_id: 'notice-1', kind: 'acknowledge' }] : [] } };
    if (operation.action === 'watch_prepare') return { watch_preview: { token: 'token-1', command: operation.command, report, calendar: null } };
    if (operation.action === 'watch_confirm') { saved = true; return {}; }
    throw new Error('unexpected operation');
  };
  await act(async () => { root.render(h(WatchPanel, { readonly: false, securities: [], inbox: true, request })); await new Promise(resolve => setTimeout(resolve, 0)); });
  const inbox = host.querySelector('[aria-label="本地提醒收件箱"]');
  assert.match(inbox.textContent, /未读/);
  const acknowledge = [...inbox.querySelectorAll('button')].find(button => button.textContent.includes('预览确认'));
  await act(async () => { acknowledge.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
  assert.equal(calls.at(-1).command.notification_id, 'notice-1');
  assert.equal(calls.at(-1).command.handling_kind, 'acknowledge');
  assert.match(inbox.textContent, /未读/);
  const checkbox = host.querySelector('[aria-label="确认冻结提醒处理"]');
  await act(async () => { checkbox.click(); });
  const confirm = [...host.querySelectorAll('button')].find(button => button.textContent === '确认本地提醒处理');
  await act(async () => { confirm.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
  assert.deepEqual(calls.slice(-2).map(call => call.action), ['watch_confirm', 'watch_view']);
  assert.match(inbox.textContent, /已确认/);
  await act(async () => { root.unmount(); }); host.remove();
});

test('failed inbox refresh removes stale notices and offers a retry', async () => {
  let reads = 0;
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  const request = async () => {
    reads += 1;
    if (reads === 1) return { watch_view: { reports: [{ job: { id: 'watch-1', task_key: 'watch-1' }, notifications: [{ id: 'notice-1', title: '旧提醒', created_ms: 100 }] }], facts: [] } };
    throw new Error('隔离库暂时不可读');
  };
  await act(async () => { root.render(h(WatchPanel, { readonly: true, securities: [], inbox: true, request })); await new Promise(resolve => setTimeout(resolve, 0)); });
  assert.match(host.querySelector('[aria-label="本地提醒收件箱"]').textContent, /旧提醒/);
  const refresh = [...host.querySelectorAll('[aria-label="本地提醒收件箱"] button')].find(button => button.textContent.includes('刷新提醒'));
  assert.ok(refresh);
  await act(async () => { refresh.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
  const inbox = host.querySelector('[aria-label="本地提醒收件箱"]');
  assert.doesNotMatch(inbox.textContent, /旧提醒/);
  assert.match(inbox.textContent, /隔离库暂时不可读/);
  assert.match(inbox.textContent, /重新读取提醒/);
  await act(async () => { root.unmount(); });
  host.remove();
});
