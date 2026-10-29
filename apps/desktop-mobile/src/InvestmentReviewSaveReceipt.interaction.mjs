import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLTextAreaElement', 'HTMLInputElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { InvestmentReviewPanel } = await server.ssrLoadModule('/src/InvestmentReviewPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

const frozenReturn = {
  id: 'return-1', created_ms: 10,
  report: {
    draft: { query: { from_ms: 0, summary: { at_ms: 100, known_ms: 100, currency: 'USD' } } },
    result: { money_pnl: '0', external_total: '0', twr: { status: 'not_available' },
      xirr: { status: { status: 'not_available' } }, issues: [] },
    sources: { opening: { total: '0' }, closing: { total: '0' }, flows: [], issues: [], fingerprint: 'return-source-1' },
  },
};

test('missing or wrong frozen review receipt keeps the human draft and never claims a save', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  let saved;
  let finishResponse;
  let finishCalls = 0;
  let lastPreview;
  let historyForRead = [];
  const request = async operation => {
    if (operation.action === 'investment_review_prepare') {
      lastPreview = {
        token: 'preview-1', owner: 'owner-1', prepared_ms: 100, draft: operation.draft,
        sources: { returns: frozenReturn, research: [], valuations: [], decisions: [], fingerprint: 'source-1' },
      };
      return { investment_review_preview: lastPreview };
    }
    if (operation.action === 'investment_review_finish') { finishCalls++; return finishResponse; }
    if (operation.action === 'investment_review_view') return {
      investment_review_view: { returns: [frozenReturn], history: historyForRead },
    };
    throw Error(`unexpected action ${operation.action}`);
  };
  const click = async label => {
    const button = [...host.querySelectorAll('button')].find(item => item.textContent.trim() === label);
    assert.ok(button, `button exists: ${label}`);
    await act(async () => button.click());
  };
  const typeTitle = async value => {
    const title = host.querySelector('textarea[aria-label="复盘标题"]');
    await act(async () => {
      Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value').set.call(title, value);
      title.dispatchEvent(new window.Event('input', { bubbles: true }));
    });
  };
  const confirm = async () => {
    await click('预览人工复盘');
    const box = host.querySelector('input[aria-label="确认人工复盘"]');
    await act(async () => box.click());
    await click('确认保存复盘版本');
  };
  try {
    await act(async () => root.render(h(InvestmentReviewPanel, {
      readonly: false, securities: [], request, contextReturn: frozenReturn,
      onSaved: value => { saved = value; },
    })));
    await typeTitle('本人待核的计划复盘');
    finishResponse = { investment_review_view: { returns: [frozenReturn], history: [] } };
    await confirm();
    assert.equal(finishCalls, 1, 'the publish request must actually reach the seam');
    assert.equal(host.querySelector('textarea[aria-label="复盘标题"]').value, '本人待核的计划复盘');
    assert.doesNotMatch(host.textContent, /人工复盘版本已保存/);
    assert.equal(saved, undefined);
    assert.equal([...host.querySelectorAll('button')].find(item => item.textContent.trim() === '预览人工复盘')?.closest('fieldset')?.disabled, true);
    await click('重新读取复盘历史核对结果');
    assert.match(host.textContent, /历史未见本次版本/);

    const wrong = { id: 'review-wrong', owner: 'owner-2', author: 'human', root: 'review-wrong', version: 1, created_ms: 101,
      draft: lastPreview.draft, sources: lastPreview.sources };
    finishResponse = { investment_review_frozen: wrong,
      investment_review_view: { returns: [frozenReturn], history: [wrong] } };
    await confirm();
    assert.equal(finishCalls, 2);
    assert.equal(host.querySelector('textarea[aria-label="复盘标题"]').value, '本人待核的计划复盘');
    assert.doesNotMatch(host.textContent, /人工复盘版本已保存/);
    assert.equal(saved, undefined);
    await click('重新读取复盘历史核对结果');
    assert.match(host.textContent, /历史未见本次版本/);

    const correct = { id: 'review-correct', owner: 'owner-1', author: 'human', root: 'review-correct', version: 1, created_ms: 102,
      draft: lastPreview.draft, sources: lastPreview.sources };
    finishResponse = { investment_review_frozen: correct,
      investment_review_view: { returns: [frozenReturn], history: [correct] } };
    historyForRead = [correct];
    await confirm();
    assert.equal(finishCalls, 3);
    assert.equal(saved?.id, 'review-correct');
    assert.equal(host.querySelector('textarea[aria-label="复盘标题"]').value, '');
    assert.match(host.textContent, /人工复盘版本已保存/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a lost save receipt can be reconciled against the exact frozen review in current history', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  let prepared;
  let saved;
  let history = [];
  const request = async operation => {
    if (operation.action === 'investment_review_prepare') {
      prepared = { token: 'preview-2', owner: 'owner-1', prepared_ms: 100, draft: operation.draft,
        sources: { returns: frozenReturn, research: [], valuations: [], decisions: [], fingerprint: 'source-2' } };
      return { investment_review_preview: prepared };
    }
    if (operation.action === 'investment_review_finish') return {};
    if (operation.action === 'investment_review_view') return {
      investment_review_view: { returns: [frozenReturn], history },
    };
    throw Error(`unexpected action ${operation.action}`);
  };
  const click = async label => {
    const button = [...host.querySelectorAll('button')].find(item => item.textContent.trim() === label);
    assert.ok(button, `button exists: ${label}`);
    await act(async () => button.click());
  };
  try {
    await act(async () => root.render(h(InvestmentReviewPanel, {
      readonly: false, securities: [], request, contextReturn: frozenReturn,
      onSaved: value => { saved = value; },
    })));
    await click('预览人工复盘');
    await act(async () => host.querySelector('input[aria-label="确认人工复盘"]').click());
    await click('确认保存复盘版本');
    assert.equal(saved, undefined);
    history = [{ id: 'review-recovered', owner: 'owner-1', author: 'human', root: 'review-recovered', version: 1,
      created_ms: 102, draft: prepared.draft, sources: prepared.sources }];
    await click('重新读取复盘历史核对结果');
    assert.equal(saved?.id, 'review-recovered');
    assert.match(host.textContent, /无需重复提交/);
    assert.equal(host.querySelector('[aria-label="复盘保存待核对"]'), null);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
