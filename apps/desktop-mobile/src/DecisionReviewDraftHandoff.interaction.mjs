import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { ResearchPanel } = await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('an exact frozen decision starts a review draft only after human confirmation and a fresh read', async () => {
  const id = 'a'.repeat(32);
  const decision = {
    id, root: 'b'.repeat(32), version: 1, created_ms: 100, author: 'owner-1',
    draft: { parent: null, account: 'account-1', catalog: 'catalog-1', instrument: 'stock-1', decision_ms: null,
      research_ids: [], valuation_ids: [], snapshot_policy: { market_offset: 0, market_max_age: 0, fx_max_age: 0 },
      body: { title: 'Frozen decision A', currency: 'USD', listing: 'listing-1', listing_revision: 1,
        stage: 'decision', action: 'buy', planned_price: null, planned_quantity: null, planned_amount: null,
        target_weight: null, missing_values: 'fixture', reason: 'fixture', assumptions: 'fixture', risks: 'fixture',
        invalidation: 'fixture', alternatives: 'fixture', opportunity_cost: 'fixture', validation_ms: 200,
        validation_metric: 'fixture', confidence: 50, revision_reason: 'fixture' } },
    sources: { financial: { query: { at_ms: 100, known_ms: 100, market_offset: 0,
      market_max_age: 0, fx_max_age: 0 }, rows: [] },
      listing: { id: 'listing-1', venue: 'XNAS', currency: 'USD', revision: 1, timezone: 'America/New_York' },
      position: null, trades: [], research: [], valuations: [], fingerprint: 'fixture' },
  };
  const newer = { ...decision, id: 'c'.repeat(32), version: 2,
    draft: { ...decision.draft, body: { ...decision.draft.body, title: 'Newer decision B' } } };
  const base = { unlocked: true, readonly: false, location: 'fixture-vault', accounts: [
    { id: 'account-1', label: '隔离账户', currency: 'USD' },
  ] };
  let available = true;
  let reviewReadable = true;
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'typed_decision_view') return { ...base, typed_decision_view: {
      decisions: available ? [decision, newer] : [newer], links: [], summaries: [], coverage: [],
    } };
    if (operation.action === 'investment_review_view') {
      if (!reviewReadable) throw Error('review read unavailable');
      return { ...base, investment_review_view: { returns: [], history: [] } };
    }
    return base;
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const click = async label => {
    const button = [...host.querySelectorAll('button')].find(item => item.textContent.trim() === label);
    assert.ok(button, `button exists: ${label}`);
    await act(async () => button.click());
  };
  try {
    await act(async () => root.render(h(ResearchPanel, { readonly: false, securities: [], request, journal: true })));
    await click('读取复盘与收益来源');
    await click('读取决定与执行关联');
    const title = host.querySelector('textarea[aria-label="复盘标题"]');
    assert.ok(title);
    await act(async () => {
      Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value').set.call(title, '未保存的原复盘草稿');
      title.dispatchEvent(new window.Event('input', { bubbles: true }));
    });
    const exactButton = [...host.querySelectorAll(`details[aria-label="决定版本 ${id}"] button`)]
      .find(button => button.textContent.trim() === '以此决定开始复盘');
    assert.ok(exactButton);
    await act(async () => exactButton.click());
    assert.equal(title.value, '未保存的原复盘草稿');
    assert.match(host.querySelector('[aria-label="冻结计划或决定进入复盘"]')?.textContent ?? '', new RegExp(id));
    available = false;
    await click('放弃当前未保存复盘草稿并引用此版本');
    assert.equal(title.value, '未保存的原复盘草稿', 'an unreadable decision must not replace the review draft');
    available = true;
    reviewReadable = false;
    await click('放弃当前未保存复盘草稿并引用此版本');
    assert.equal(title.value, '未保存的原复盘草稿', 'a failed review read must not replace the draft');
    reviewReadable = true;
    await click('放弃当前未保存复盘草稿并引用此版本');
    assert.equal(title.value, '');
    assert.equal(host.querySelector(`input[aria-label="引用投资决定 ${id}"]`)?.checked, true);
    assert.equal(host.querySelector(`input[aria-label="引用投资决定 ${newer.id}"]`)?.checked, false,
      'a newer decision must not silently replace the exact selected version');
    assert.equal(calls.some(call => call.action === 'investment_review_prepare'), false,
      'handoff must never save or preview a formal review automatically');
  } finally { await act(async () => root.unmount()); host.remove(); }
});
