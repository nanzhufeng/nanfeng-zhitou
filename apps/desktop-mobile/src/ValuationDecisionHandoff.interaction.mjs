import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node', 'MutationObserver'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ optimizeDeps: { noDiscovery: true, include: [] }, server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { InvestmentWorkspace } = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const { Ledger } = await server.ssrLoadModule('/src/Ledger.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('a formal valuation hands off its exact version without replacing an unsaved decision until confirmed', async () => {
  const account = { id: 'account-1', label: '隔离账户', currency: 'USD', opening: '1000', opening_ms: 1, evidence: 'fixture' };
  const security = { catalog: 'catalog-1', instrument: 'stock-1', symbol: 'TEST', currency: 'USD' };
  const scope = { owner: 'owner-1', catalog: security.catalog, entity: security.instrument };
  const publication = { id: 'valuation-version-1', version: 1, confirmed_ms: 1000,
    frozen_candidate: { id: 'candidate-1', scope, valuation_id: 'valuation-root-1' },
    calculation: { formula_version: 'fixture-v1', status: { status: 'unknown', details: ['fixture only'] } } };
  const newerPublication = { ...publication, id: 'valuation-version-2', version: 2,
    frozen_candidate: { ...publication.frozen_candidate, id: 'candidate-2' } };
  const base = { unlocked: true, readonly: false, location: 'fixture-vault', accounts: [account],
    securities: [security], files: [], snapshot: null };
  let publicationAvailable = true;
  let publicationScope = scope;
  let reportAvailable = true;
  const observation = { id: 'opportunity-observation-1', scope, observed_ms: 1000, valid_until_ms: 2000, assessment_reason: 'Synthetic unknown price' };
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'valuation_view') return { ...base, valuation_view: {
      scope, research: [], facts: publicationAvailable ? [{ kind: 'publication', value: {
        ...publication, frozen_candidate: { ...publication.frozen_candidate, scope: publicationScope },
      } }, { kind: 'publication', value: newerPublication }] : [],
      calculations: [], reports: reportAvailable ? [{ observation, valuation: { id: publication.id }, thesis: { id: 'thesis-1' }, status: 'unknown',
        gates: [], input_fingerprint: 'time-dependent-report', request: { as_of_ms: 1200 } }] : [], price_comparisons: [],
    } };
    if (operation.action === 'typed_decision_view') return { ...base, typed_decision_view: {
      decisions: [], links: [], summaries: [], coverage: [],
    } };
    if (operation.action === 'typed_decision_listings') return { ...base, typed_decision_listings: [
      { id: 'listing-1', catalog: security.catalog, instrument: security.instrument,
        revision: 1, currency: 'USD', timezone: 'America/New_York', venue: 'XNAS', periods: [{ symbol: 'TEST' }] },
    ] };
    if (operation.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if (operation.action === 'summary_read') return { ...base, summary: { query: operation.query, fingerprint: 'fixture', total: null, status: 'unknown', rows: [] } };
    return base;
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const click = async label => {
    const privatePanel=host.querySelector('.workspace-private-research-entry');
    const button = [...privatePanel?.querySelectorAll('button')??[]].find(item=>item.getAttribute('aria-label')===label||item.textContent.trim()===label) ?? host.querySelector(`button[aria-label="${label}"]`) ?? [...host.querySelectorAll('button')].find(item => item.textContent.trim() === label);
    assert.ok(button, `button exists: ${label}`);
    await act(async () => button.click());
  };
  const choose = async (selector, value) => {
    const element = host.querySelector('.workspace-private-research-entry')?.querySelector(selector)??host.querySelector(selector);
    assert.ok(element, selector);
    await act(async () => {
      Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set.call(element, value);
      element.dispatchEvent(new window.Event('change', { bubbles: true }));
    });
  };
  try {
    await act(async () => root.render(h(InvestmentWorkspace, {
      profile: { username: '隔离身份', email: 'fixture@local.invalid', device_id: 'device-1' },
      busy: false, devices: [], sample: '', sampleEnabled: false,
      onCheck() {}, onDevices() {}, onLogout() {}, onRevoke() {}, onSampleChange() {}, onSaveSample() {},
      ledger: (page, navigate, onDraftStateChange) => h(Ledger, {
        key: 'vault-1', identity: '隔离身份', page, onNavigate: navigate, onDraftStateChange, transport: request,
      }),
    })));
    await click('投资日志与会议');
    await click('读取决定与执行关联');
    const title = host.querySelector('textarea[aria-label="决定标题"]');
    assert.ok(title);
    await act(async () => {
      Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value').set.call(title, '保留中的原草稿');
      title.dispatchEvent(new window.Event('input', { bubbles: true }));
    });
    await click('估值');
    const privateValuation=host.querySelector('details[aria-label="身份私有估值档案"]');
    assert.equal(Boolean(privateValuation.querySelector('[aria-label="账户与录入管理"]')),false, 'research valuation does not duplicate account management');
    assert.ok(privateValuation.querySelector('.valuation-confirmed-page'), 'private valuation shares the confirmed overview');
    assert.equal(privateValuation.querySelector('.valuation-workbench-page').hidden,true, 'editing is a separate detail level');
    await choose('select[aria-label="估值证券"]', security.instrument);
    await click('读取估值与机会');
    await click('引用此正式估值写入投资日志');
    assert.equal(host.querySelector('button[aria-label="投资日志与会议"]').getAttribute('aria-current'), 'page');
    assert.equal(title.value, '保留中的原草稿');
    assert.match(host.textContent, /valuation-version-1/);
    publicationAvailable = false;
    await click('放弃当前未提交草稿并引用此估值');
    assert.equal(title.value, '保留中的原草稿', 'unreadable valuation must not replace an unsaved decision');
    assert.match(host.textContent, /指定正式估值已不可读或范围不符/);
    publicationAvailable = true;
    publicationScope = { ...scope, owner: 'other-owner' };
    await click('放弃当前未提交草稿并引用此估值');
    assert.equal(title.value, '保留中的原草稿', 'a valuation owned by another identity must not replace the draft');
    publicationScope = scope;
    await click('放弃当前未提交草稿并引用此估值');
    assert.equal(title.value, '');
    assert.equal(host.querySelector('select[aria-label="决定证券"]').value, security.instrument);
    assert.equal(host.querySelector('input[aria-label="决定引用估值 valuation-version-1"]').checked, true);
    assert.equal(host.querySelector('input[aria-label="决定引用估值 valuation-version-2"]').checked, false,
      'a newer valuation must not silently replace the exact selected version');
    assert.ok(calls.some(call => call.action === 'valuation_view' && call.selection.entity === security.instrument));
    assert.equal(calls.some(call => call.action === 'typed_decision_prepare'), false, 'handoff is not a write');
    await click('估值');
    await click('读取估值与机会');
    await click('以机会观察 opportunity-observation-1 建立决定');
    assert.equal(host.querySelector('button[aria-label="投资日志与会议"]').getAttribute('aria-current'), 'page');
    reportAvailable = false;
    await click('放弃当前未提交草稿并引用此机会');
    assert.match(host.textContent, /精确机会观察已不可读/);
    assert.doesNotMatch(host.textContent, /精确机会观察 opportunity-observation-1 已选/);
    reportAvailable = true;
    await click('放弃当前未提交草稿并引用此机会');
    assert.match(host.textContent, /精确机会观察 opportunity-observation-1 已选/);
    assert.equal(host.querySelector('input[aria-label="决定引用估值 valuation-version-1"]').checked, true);
    assert.equal(calls.some(call => call.action === 'typed_decision_prepare'), false, 'opportunity handoff still needs human preview and confirmation');
  } finally { await act(async () => root.unmount()); host.remove(); }
});
