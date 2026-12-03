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
const { TermDepositPanel } = await server.ssrLoadModule('/src/TermDepositPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

for(const fault of ['missing-history','foreign-history','foreign-account','missing-inventory','malformed-inventory','duplicate-history','duplicate-inventory','missing-snapshot','missing-confirmation'])test('correction receipt '+fault+' retains original preview until exact token recovery', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const account = { id: 'a'.repeat(32), label: 'Synthetic account', currency: 'USD' };
  const deposit = 'c'.repeat(32), cashRoot = 'b'.repeat(32), replacement = 'd'.repeat(32);
  const opened = Date.UTC(2026, 8, 1), corrected = Date.UTC(2026, 8, 2);
  const before = { terms: { id: deposit, principal: '100', opened_ms: String(opened), maturity_ms: String(Date.UTC(2026, 9, 1)), funding_cash_root: cashRoot, evidence: { source: 'synthetic', natural_key: 'original' } },
    funding_revisions: [], maturity_revisions: [], settlement: null, settlement_revisions: [],
    projection: { status: 'active', outstanding_principal: '100', actual_interest: null, net_interest: null },
    funding_cash: { id: cashRoot, amount: '-100', effective_ms: String(opened) }, receipt_cash: null };
  const after = { ...before, terms: { ...before.terms, principal: '120', opened_ms: String(corrected), funding_cash_root: replacement },
    funding_cash: { id: replacement, amount: '-120', effective_ms: String(corrected) },
    projection: { ...before.projection, outstanding_principal: '120' }, funding_revisions: [{ id: 'e'.repeat(32), previous_revision: deposit,
      previous_principal: '100', previous_opened_ms: String(opened), previous_cash_root: cashRoot,
      principal: '120', opened_ms: String(corrected), funding_cash_root: replacement, recorded_ms: String(Date.UTC(2026, 8, 3)), evidence: { source: 'synthetic', natural_key: 'correction', raw: [...Buffer.from('corrected bank statement')] } }] };
  const snapshot = { account, cash_events: [], reversible_cash_ids: [cashRoot], view: { cash: '900' } };
  const calls = [];let currentFault=fault;
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'term_deposit_read') return { term_deposits: [before], snapshot };
    if (operation.action === 'term_deposit_funding_preview') return { term_funding_preview: { token: 'e'.repeat(32), before, after, cash_before: snapshot, cash_after: { ...snapshot, view: { cash: '880' } } } };
    if (operation.action === 'term_deposit_funding_confirm') {
      const view=structuredClone(after),snap={...snapshot,view:{cash:'880'}};
      if(currentFault==='missing-history')view.funding_revisions=[];
      if(currentFault==='foreign-history')view.funding_revisions[0].principal='999';
      if(currentFault==='foreign-account')snap.account={...account,id:'f'.repeat(32)};
      const response={term_funding_confirmation:{already_confirmed:true,view,snapshot:snap},term_deposits:[view],snapshot:snap};
      if(currentFault==='missing-inventory')delete response.term_deposits;
      if(currentFault==='malformed-inventory')response.term_deposits=[{}];
      if(currentFault==='duplicate-history')view.funding_revisions.push(structuredClone(view.funding_revisions[0]));
      if(currentFault==='duplicate-inventory')response.term_deposits.push(structuredClone(view));
      if(currentFault==='missing-snapshot')delete response.snapshot;
      if(currentFault==='missing-confirmation')delete response.term_funding_confirmation;
      return response;
    }
    throw Error(`unexpected operation ${operation.action}`);
  };
  const set = async (input, value, eventType = 'input') => act(async () => {
    const owner = input.tagName === 'SELECT' ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(owner, 'value').set.call(input, value);
    input.dispatchEvent(new Event(eventType, { bubbles: true }));
  });
  try {
    await act(async () => root.render(createElement(TermDepositPanel, { account, readonly: false, request })));
    const panel = host.querySelector('[aria-label="更正定存开户本金与人工现金"]');
    assert.ok(panel);
    await act(async () => panel.querySelector('summary').click());
    await set(panel.querySelector('select'), deposit, 'change');
    await set(panel.querySelector('[aria-label="更正后本金"]'), '120');
    await set(panel.querySelector('[aria-label="更正后 UTC 开户时间"]'), '2026-09-02T00:00');
    await set(panel.querySelector('[aria-label="开户纠错依据"]'), 'corrected bank statement');
    assert.equal(calls.filter(call => call.action === 'term_deposit_funding_confirm').length, 0);
    await act(async () => [...panel.querySelectorAll('button')].find(button => button.textContent === '预览开户与现金更正').click());
    const draft = calls.find(call => call.action === 'term_deposit_funding_preview')?.draft;
    assert.equal(draft.expected_revision, deposit);
    assert.equal(draft.opened_ms, corrected);
    assert.match(panel.textContent, /原本金 100 → 新本金 120/);
    assert.equal(panel.querySelector('[aria-label="本人确认开户现金更正"]').checked, false);
    await act(async () => panel.querySelector('[aria-label="本人确认开户现金更正"]').click());
    await act(async () => [...panel.querySelectorAll('button')].find(button => button.textContent === '确认开户与现金更正').click());
    assert.ok(panel.querySelector('[aria-label="开户与现金更正预览"]'),'foreign or malformed receipt must preserve original correction');
    assert.equal(host.querySelectorAll('.term-deposit-record').length,1,'invalid inventory must not replace original read model');
    assert.equal(panel.querySelector('[aria-label="更正后本金"]').value,'120');
    currentFault='none';await act(async()=>[...panel.querySelectorAll('button')].find(button=>button.textContent==='按同一令牌核对确认回执').click());
    assert.equal(panel.querySelector('[aria-label="开户与现金更正预览"]'),null);
    assert.deepEqual(calls.filter(call=>call.action==='term_deposit_funding_confirm').map(call=>call.token),['e'.repeat(32),'e'.repeat(32)]);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
