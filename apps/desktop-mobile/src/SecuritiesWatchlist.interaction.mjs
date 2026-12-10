import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({ url: 'http://fixture.local.invalid', settings: { enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true, disableCSSFileLoading: true, enableImageFileLoading: false } });
for (const key of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'Event', 'MouseEvent', 'Node']) globalThis[key] = key === 'window' ? window : window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null, hmr: false }, appType: 'custom' });
const { SecuritiesWatchlist } = await server.ssrLoadModule('/src/SecuritiesWatchlist.tsx');
const { useSecuritiesWatchlist } = await server.ssrLoadModule('/src/useSecuritiesWatchlist.ts');
const { MobileHome } = await server.ssrLoadModule('/src/MobileHome.tsx');
const { HomeMarketSignals, HomeAiSignals } = await server.ssrLoadModule('/src/HomeSourceSignals.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });
const securities = ['US', 'HK'].map(venue => ({ catalog: 'catalog', listing: venue, instrument: `entity-${venue}`, symbol: 'SAME', name: `公司${venue}`, venue, currency: venue === 'US' ? 'USD' : 'HKD' }));
function Harness({ request, scope = 'owner-1', readonly = false }) {
  const w = useSecuritiesWatchlist(scope, true, true, request);
  return h('div', {}, h(SecuritiesWatchlist, { state: w.state, securities, readonly, onRefresh: w.refresh, onSet: w.setFollowed, onResearch() {} }), h(MobileHome, { locked: false, watchlist: w.state }));
}
async function fixture(props, run, component = Harness) {
  const host = document.createElement('div'); document.body.append(host); const root = createRoot(host);
  try { await act(async () => root.render(h(component, props))); await run(host, root); }
  finally { await act(async () => root.unmount()); host.remove(); }
}
async function press(button) { assert.ok(button); await act(async () => button.click()); }
async function search(host) { await act(async () => { const input = host.querySelector('input'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, 'SAME'); input.dispatchEvent(new window.Event('input', { bubbles: true })); }); }
test('search preserves market identities; add/remove receipts feed the same home summary', async () => {
  let view = { revision: 0, entries: [] }; const calls = [];
  const request = async op => { calls.push(op); if (op.action === 'watchlist_set') { assert.equal(op.expected_revision, view.revision); const security = securities.find(s => s.listing === op.listing); view = { revision: view.revision + 1, entries: op.followed ? [...view.entries, { ...security, security, changed_ms: 1 }] : view.entries.filter(e => e.listing !== op.listing) }; } return { watchlist_view: view }; };
  await fixture({ request }, async host => {
    await search(host); const results = host.querySelector('[aria-label="证券搜索结果"]'); assert.equal(results.querySelectorAll('article').length, 2);
    await press(results.querySelectorAll('button')[1]);
    assert.equal(calls.at(-1).listing, 'HK');
    assert.match(host.querySelector('[aria-label="已关注证券"]').textContent, /HKD/);
    assert.match(host.querySelector('[aria-label="我的关注"]').textContent, /已关注 1 个证券/);
    assert.equal(results.querySelectorAll('button')[1].disabled, true);
    await press(host.querySelector('[aria-label="已关注证券"] button:last-child'));
    assert.equal(host.querySelector('[aria-label="已关注证券"]').querySelectorAll('article').length, 0);
    assert.match(host.querySelector('[aria-label="我的关注"]').textContent, /已关注 0 个证券/);
  });
});
test('unknown save result blocks another mutation until an explicit read receipt', async () => {
  let view = { revision: 0, entries: [] }, writes = 0;
  await fixture({ request: async op => { if (op.action === 'watchlist_set') { writes++; view = { revision: 1, entries: [{ ...securities[0], security: securities[0], changed_ms: 1 }] }; throw Error('fixture lost receipt'); } return { watchlist_view: view }; } }, async host => {
    await search(host); await press(host.querySelector('[aria-label="证券搜索结果"] button'));
    assert.match(host.querySelector('[role="alert"]').textContent, /结果未核实/);
    assert.equal(host.querySelector('[aria-label="证券搜索结果"] button').disabled, true);
    assert.equal(writes, 1);
    await press([...host.querySelectorAll('button')].find(b => b.getAttribute('aria-label') === '刷新自选'));
    assert.equal(host.querySelector('[role="alert"]'), null);
    assert.match(host.querySelector('[aria-label="我的关注"]').textContent, /已关注 1 个证券/);
  });
});
test('a late previous-owner read cannot populate the new owner screen', async () => {
  let resolveOld;
  const old = () => new Promise(resolve => { resolveOld = resolve; });
  await fixture({ request: old }, async (host, root) => {
    await act(async () => root.render(h(Harness, { scope: 'owner-2', request: async () => ({ watchlist_view: { revision: 0, entries: [] } }) })));
    await act(async () => resolveOld({ watchlist_view: { revision: 9, entries: [{ ...securities[0], security: securities[0], changed_ms: 1 }] } }));
    assert.match(host.querySelector('[aria-label="我的关注"]').textContent, /已关注 0 个证券/);
    assert.doesNotMatch(host.querySelector('[aria-label="已关注证券"]').textContent, /公司US/);
  });
});
test('missing read receipt remains unknown and readonly search cannot write', async () => {
  await fixture({ readonly: true, request: async () => ({}) }, async host => {
    assert.match(host.querySelector('[role="alert"]').textContent, /未读取不等于没有关注/);
    await search(host); assert.equal(host.querySelector('[aria-label="证券搜索结果"] button').disabled, true);
  });
});
test('home shows archived market evidence and AI candidate states without a formal judgment', async () => {
  const insight = { owner: 'owner-1', draft: { id: 'insight-1', title: '已归档产业线索', source_url: 'https://fixture.invalid/source', observed_ms: 1 }, status: 'verifying', recorded_ms: 2 };
  await fixture({ owner: 'owner-1', request: async () => ({ market_insights: [insight] }) }, async host => {
    assert.match(host.textContent, /已归档产业线索/); assert.match(host.textContent, /验证中/); assert.match(host.textContent, /人工线索，非市场风险结论/); assert.match(host.textContent, /fixture.invalid/);
  }, HomeMarketSignals);
  await fixture({ owner: 'owner-1', request: async () => ({ ai_view: { tasks: [{ task: { id: 'task-1', scope: { owner: 'owner-1' }, purpose: '核对研究反证', privacy: { local_only: true } }, state: 'awaiting_human_review' }], facts: [] } }) }, async host => {
    assert.match(host.textContent, /核对研究反证/); assert.match(host.textContent, /待本人审阅候选/); assert.match(host.textContent, /本地合成/); assert.match(host.textContent, /候选不等于正式判断/);
  }, HomeAiSignals);
});
test('home rejects foreign-owner receipts and distinguishes empty from failed reads', async () => {
  await fixture({ owner: 'owner-1', request: async () => ({ market_insights: [{ owner: 'other', draft: { id: 'foreign' }, status: 'observing' }] }) }, async host => {
    assert.match(host.textContent, /读取失败/); assert.doesNotMatch(host.textContent, /foreign/);
  }, HomeMarketSignals);
  await fixture({ owner: 'owner-1', request: async () => ({ ai_view: { tasks: [{ task: { id: 'foreign', scope: { owner: 'other' } }, state: 'queued' }], facts: [] } }) }, async host => {
    assert.match(host.textContent, /读取失败/); assert.doesNotMatch(host.textContent, /foreign/);
  }, HomeAiSignals);
  await fixture({ owner: 'owner-1', request: async () => ({ market_insights: [] }) }, async host => assert.match(host.textContent, /没有已归档市场线索/), HomeMarketSignals);
});
test('inconsistent watchlist security identities fail closed', async () => {
  await fixture({ request: async () => ({ watchlist_view: { revision: 1, entries: [{ ...securities[0], changed_ms: 1, security: securities[1] }] } }) }, async host => {
    assert.match(host.querySelector('[role="alert"]').textContent, /读取失败/); assert.equal(host.querySelector('[aria-label="已关注证券"]').textContent, '');
  });
});
