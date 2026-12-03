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
after(async () => { await server.close(); await window.happyDOM.close(); });

test('frozen review opens only its exact cited formal research version', async () => {
  const { ReviewResearchSources } = await server.ssrLoadModule('/src/ReviewResearchSources.tsx');
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const publication = { kind: 'publication', fact: {
    id: 'publication-v1', confirmed_ms: 1000, frozen_candidate: {
      scope: { catalog: 'catalog-1', entity: 'stock-1' }, thesis_id: 'a'.repeat(32), branch: 'base',
    },
  } };
  const incomplete = { kind: 'publication', fact: { id: 'publication-broken', confirmed_ms: 1000 } };
  const decision = { kind: 'decision', fact: { id: 'decision-1', recorded_ms: 1000 } };
  const opened = [];
  await act(async () => root.render(createElement(ReviewResearchSources, {
    sources: [publication, incomplete, decision], periodEndMs: 2000, knowledgeMs: 2000,
    onOpenResearch: target => opened.push(target),
  })));
  assert.equal(host.querySelectorAll('button[aria-label^="打开冻结研究版本"]').length, 1);
  await act(async () => host.querySelector('button[aria-label="打开冻结研究版本 publication-v1"]').click());
  assert.deepEqual(opened, [{ catalog: 'catalog-1', entity: 'stock-1',
    thesisId: 'a'.repeat(32), branch: 'base', publicationId: 'publication-v1' }]);
  assert.match(host.textContent, /publication-broken/);
  assert.match(host.textContent, /不能用当前版本替代/);
  await act(async () => root.unmount()); host.remove();
});

test('review preview passes its frozen research citation through the normal journal panel', async () => {
  const { InvestmentReviewPanel } = await server.ssrLoadModule('/src/InvestmentReviewPanel.tsx');
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const report = { draft: { query: { from_ms: 100, summary: {
    at_ms: 2000, known_ms: 2000, currency: 'USD', fund_scope: { id: 'scope-1' },
  } } }, sources: { opening: { total: '100' }, closing: { total: '101' }, flows: [], issues: [], fingerprint: 'synthetic-review-return-source' },
    result: { money_pnl: '1', external_total: '0', twr: { status: 'unavailable' },
      xirr: { status: { status: 'unavailable' } }, issues: [] } };
  const frozenReturn = { id: 'return-1', created_ms: 2100, report };
  const publication = { kind: 'publication', fact: { id: 'publication-v1', confirmed_ms: 1000,
    frozen_candidate: { scope: { catalog: 'catalog-1', entity: 'stock-1' },
      thesis_id: 'a'.repeat(32), branch: 'base' } } };
  const opened = [];
  const request = async operation => operation.action === 'investment_review_prepare'
    ? { investment_review_preview: { token: 'preview-1', prepared_ms: 2200,
      draft: { body: { title: 'Review', original_judgment: '', observed_result: '',
        discipline_and_risks: '', alternative_explanation: '', data_gaps: '', revision_reason: '', actions: [] } },
      sources: { returns: frozenReturn, research: [publication], valuations: [], decisions: [] } } }
    : {};
  await act(async () => root.render(createElement(InvestmentReviewPanel, {
    readonly: false, securities: [], request, contextReturn: frozenReturn,
    onOpenResearch: target => opened.push(target),
  })));
  await act(async () => [...host.querySelectorAll('button')].find(button => button.textContent.includes('预览人工复盘')).click());
  const open = host.querySelector('button[aria-label="打开冻结研究版本 publication-v1"]');
  assert.ok(open, 'normal review preview must expose the exact research citation');
  await act(async () => open.click());
  assert.deepEqual(opened, [{ catalog: 'catalog-1', entity: 'stock-1',
    thesisId: 'a'.repeat(32), branch: 'base', publicationId: 'publication-v1' }]);
  await act(async () => root.unmount());
  const historyRoot = createRoot(host);
  const frozenReview = { id: 'review-1', root: 'review-root', version: 1, created_ms: 2300,
    draft: { body: { title: 'Saved review', original_judgment: '', observed_result: '',
      discipline_and_risks: '', alternative_explanation: '', data_gaps: '', revision_reason: '', actions: [] } },
    sources: { returns: frozenReturn, research: [publication], valuations: [], decisions: [] } };
  await act(async () => historyRoot.render(createElement(InvestmentReviewPanel, {
    readonly: false, securities: [], request: async () => ({ investment_review_view: {
      returns: [frozenReturn], history: [frozenReview],
    } }), onOpenResearch: target => opened.push(target),
  })));
  await act(async () => host.querySelector('details[aria-label="区间投资复盘"] > summary').click());
  await act(async () => [...host.querySelectorAll('button')].find(button => button.textContent.includes('读取复盘与收益来源')).click());
  await act(async () => host.querySelector('details[aria-label="复盘版本 review-1"] > summary').click());
  const historicalOpen = host.querySelector('details[aria-label="复盘版本 review-1"] button[aria-label="打开冻结研究版本 publication-v1"]');
  assert.ok(historicalOpen, 'saved review history must preserve its exact research navigation');
  await act(async () => historicalOpen.click());
  assert.equal(opened.length, 2);
  assert.equal(opened[1].publicationId, 'publication-v1');
  await act(async () => historyRoot.unmount()); host.remove();
});
