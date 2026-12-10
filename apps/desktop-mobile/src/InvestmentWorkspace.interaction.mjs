import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

// A DOM-only test process: no visible browser, native IPC, account or filesystem writes.
const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node', 'MutationObserver']) {
  globalThis[name] = name === 'window' ? window : window[name];
}
globalThis.requestAnimationFrame = window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame = window.cancelAnimationFrame.bind(window);
globalThis.getComputedStyle = window.getComputedStyle.bind(window);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { InvestmentWorkspace } = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const { Ledger } = await server.ssrLoadModule('/src/Ledger.tsx');
const { RecoveryPanel } = await server.ssrLoadModule('/src/RecoveryPanel.tsx');
const { FundOrderPanel } = await server.ssrLoadModule('/src/FundOrderPanel.tsx');
const { FundPanel } = await server.ssrLoadModule('/src/FundPanel.tsx');
const { CurrencySummaryPanel } = await server.ssrLoadModule('/src/CurrencySummaryPanel.tsx');
const { TerminalPanel } = await server.ssrLoadModule('/src/TerminalPanel.tsx');
const { createIdentityFinanceQueue } = await server.ssrLoadModule('/src/identityFinanceQueue.ts');
const { FeatureReviewPanel } = await server.ssrLoadModule('/src/FeatureReviewPanel.tsx');
const { SourceSettingsPanel } = await server.ssrLoadModule('/src/SourceSettingsPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('identity finance requests stay ordered and queued work is cancelled after identity switch', async () => {
  const queue = createIdentityFinanceQueue();
  const calls = [];
  let release;
  const first = queue.enqueue(() => new Promise(resolve => { calls.push('first'); release = resolve; }));
  const second = queue.enqueue(async () => { calls.push('second'); return 'second-result'; });
  await Promise.resolve();
  assert.deepEqual(calls, ['first']);
  release('first-result');
  assert.equal(await first, 'first-result');
  assert.equal(await second, 'second-result');
  assert.deepEqual(calls, ['first', 'second']);

  let finish;
  const pending = queue.enqueue(() => new Promise(resolve => { calls.push('pending'); finish = resolve; }));
  const stale = queue.enqueue(async () => { calls.push('stale'); return 'unsafe'; });
  await Promise.resolve();
  queue.invalidate();
  finish('pending-result');
  assert.equal(await pending, 'pending-result');
  await assert.rejects(stale, /身份已切换/);
  assert.ok(!calls.includes('stale'));
  assert.equal(await queue.enqueue(async () => 'new-identity'), 'new-identity');
});

const props = {
  profile: { username: '隔离交互验收', email: 'test@local.invalid', device_id: 'fixture' },
  busy: false, devices: [], sample: '', sampleEnabled: true,
  onCheck() {}, onDevices() {}, onLogout() {}, onRevoke() {}, onSampleChange() {}, onSaveSample() {},
};
const account = { id: 'fixture-account', currency: 'USD', label: '隔离账户', opening: '150.25', opening_ms: 1000, evidence: 'independent fixture' };
const snapshot = {
  securities: [], account, as_of_ms: 2000, trade_sources: {},
  view: { cash: '150.25', cash_fact_balance: '150.25', positions: [] },
  reversible_cash_ids: [], reversible_trade_ids: [], cash_events: [], trades: [],
};
const response = (accounts = []) => ({
  readonly: false, unlocked: true, location: 'fixture-vault', accounts,
  securities: [], files: [], receipt: null, snapshot: null,
});
function portfolioRead(request, base) {
  if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: base.accounts, groups: [], scopes: [] } };
  if (request.action === 'summary_read') return { ...base, summary: { query: request.query, fingerprint: 'background-fixture', total: null, status: 'partial', rows: [] } };
  return null;
}
const homeDueReadActions = new Set(['investment_review_view', 'review_alert_view',
  'typed_decision_view', 'decision_alert_view', 'sell_followup_view', 'sell_alert_view',
  'meeting_view', 'meeting_alert_view', 'watch_view']);
test('watch scheduler read survives an in-flight inbox read after navigating from settings', async () => {
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const base=response();
  const view={reports:[{job:{id:'job',task_key:'local',roots:[],scope:{owner:'owner',catalog:'catalog',entity:'instrument'}},state:'ready',runs:[],known_cost:'0',unknown_cost_attempts:[],remaining_budget:'3',next_due_ms:null,notifications:[]}],facts:[]};
  const result={...base,watch_view:view,watch_scheduler:{session_only:true,jobs:{job:{enabled:false,authorized_ms:1,checked_ms:2,error:null}}}};
  const pending=[];let hold=false,reads=0;
  const transport=async operation=>{
    if(operation.action==='watch_view'){reads++;if(hold)return new Promise(resolve=>pending.push(()=>resolve(result)));return result;}
    return base;
  };
  const render=page=>root.render(h(Ledger,{identity:'identity',identityOwner:'owner',page,transport}));
  try{
    await act(async()=>{render('market');await new Promise(resolve=>setTimeout(resolve,0));});
    await click(host,'读取观察与本地来源');
    await input(host.querySelector('select[aria-label="观察任务选择"]'),'job');
    await act(async()=>render('settings'));
    hold=true;const before=reads;
    await act(async()=>render('alerts'));
    assert.equal(reads,before+1,'navigation starts the normal inbox read');
    await click(host,'读取调度状态与运行历史');
    assert.equal(reads,before+2,'manual read is submitted while inbox is pending');
    await act(async()=>{for(const finish of pending)finish();});
    const control=host.querySelector('[aria-label="本次会话本地调度"]');
    assert.match(control.textContent,/本次会话未开启或已停止/);
    assert.equal(control.querySelector('[role="alert"]'),null);
    assert.equal(control.querySelector('input').disabled,false);
  }finally{for(const finish of pending)finish();await act(async()=>root.unmount());host.remove();}
});
function button(container, label) {
  const found = container.querySelector(`button[aria-label="${label}"]`) ??
    [...container.querySelectorAll('button')].find(item => item.textContent.trim() === label);
  assert.ok(found, `button is available: ${label}`);
  return found;
}
async function click(container, label) { await act(async () => button(container, label).click()); }
async function openPortfolioSources(container) {
  await click(container, '资产');
  await click(container, '更多');
  await click(container, '身份多币种汇总与历史审阅');
}
async function input(element, value) {
  assert.ok(element, 'input must be available');
  await act(async () => {
    const prototype = element.tagName === 'SELECT' ? window.HTMLSelectElement.prototype
      : element.tagName === 'TEXTAREA' ? window.HTMLTextAreaElement.prototype : window.HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(prototype, 'value').set.call(element, value);
    element.dispatchEvent(new window.Event(element.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true }));
  });
}
async function mount(transport, overrides = {}) {
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(h(InvestmentWorkspace, {
    ...props, ...overrides, ledger: (page, navigate, onDraftStateChange) => h(Ledger, { key: 'identity-vault', identity: props.profile.username, page, onNavigate: navigate, onDraftStateChange, transport }),
  })));
  return { container, async close() { await act(async () => root.unmount()); container.remove(); } };
}

test('actual Runtime workspace keeps home portfolio terminal and account facts consistent after reopen', async () => {
  const { readFileSync } = await import('node:fs');
  const { stages: actual, inputs } = JSON.parse(readFileSync(new URL('../../../.runtime/g01-workspace-actual-02.json', import.meta.url), 'utf8'));
  const now = Date.now;
  Date.now = () => inputs.current_summary.query.at_ms;
  const calls = [], unsupported = [];
  let app;
  async function transport(stage, operation) {
    calls.push(operation);
    const names = { open: 'open', read: `${stage}_read`, terminal: `${stage}_terminal`, summary_read: `${stage}_summary`, summary_scope_view: 'scope', term_deposit_read: `${stage}_deposits`, portfolio_return_history_page: `${stage}_returns` };
    const name = names[operation.action];
    if (!name) { unsupported.push(operation.action); throw new Error(`本同源验收未录制其他领域：${operation.action}`); }
    assert.deepEqual(operation, inputs[name], 'normal UI sends the entire original Runtime input');
    return actual[name];
  }
  try {
    app = await mount(async operation => {
      if (operation.action === 'open') { assert.deepEqual(operation, inputs.empty); return actual.empty; }
      if (operation.action === 'summary_scope_view') throw new Error('空库范围未录制，不能伪造范围');
      throw new Error(`空库不应读取金融结果：${operation.action}`);
    });
    assert.match(app.container.querySelector('[aria-label="真实账户概览"]').textContent, /还没有账户/);
    assert.equal(app.container.querySelector('[aria-label="当前账本"]'), null);
    await app.close(); app = null;
    for (const stage of ['current', 'reopened']) {
      app = await mount(operation => transport(stage, operation));
      const account = actual[`${stage}_read`].snapshot.account;
      const figures = app.container.querySelector('[aria-label="当前账本"]');
      assert.ok(figures, 'the unique actual account is opened normally');
      assert.match(figures.textContent, /799/);
      assert.match(figures.textContent, /201/);
      assert.match(figures.textContent, /CONS/);
      const home = app.container.querySelector('[aria-label="身份多币种汇总"]');
      assert.match(home.textContent, /799/);
      assert.match(home.textContent, /Unknown/);
      assert.equal(actual[`${stage}_summary`].summary.rows[0].holdings, null);
      assert.equal(actual[`${stage}_summary`].summary.total, null);
      await click(app.container, '资产');
      assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /799/);
      await click(app.container, '投资终端');
      assert.equal(app.container.querySelector('[aria-label="终端账户"]').value, account.id);
      await click(app.container, '读取账户持仓与行情状态');
      const terminal = app.container.querySelector('[aria-label="终端只读结果"]');
      assert.match(terminal.textContent, /现金 799 USD/);
      assert.match(terminal.textContent, /数量 2/);
      assert.match(terminal.textContent, /账面成本 201/);
      assert.match(terminal.textContent, /估算市值：Unknown/);
      await click(app.container, '首页');
      assert.equal(app.container.querySelector('[aria-label="当前账本"]'), figures, 'navigation retains the same canonical account component');
      await app.close(); app = null;
    }
    assert.equal(calls.filter(operation => operation.action === 'terminal').length, 2);
    assert.ok(unsupported.every(action => homeDueReadActions.has(action) || action === 'portfolio_return_sources'), `unrecorded domains are explicitly rejected: ${unsupported}`);
  } finally { if (app) await app.close(); Date.now = now; }
});

test('actual Runtime normal account and cash confirmation refresh canonical pages and survive reopen', async () => {
  const { readFileSync } = await import('node:fs');
  const { stages: actual, inputs } = JSON.parse(readFileSync(new URL('../../../.runtime/g01-normal-write-actual-02.json', import.meta.url), 'utf8'));
  const savedNow = Date.now;
  Date.now = () => inputs.current_summary.query.at_ms;
  let phase = 'empty', cashAttempts = 0, app;
  const calls = [], unsupported = [];
  const transport = async operation => {
    let name;
    if (operation.action === 'preview') name = operation.input.kind === 'account' ? 'account_preview' : 'cash_preview';
    else if (operation.action === 'confirm') {
      if (operation.token === inputs.account_confirm.token) { name = 'account_confirm'; phase = 'account'; }
      else { name = cashAttempts++ === 0 ? 'cash_confirm' : 'cash_retry'; phase = 'current'; }
    } else if (operation.action === 'receipt') name = 'receipt';
    else if (operation.action === 'open') name = phase === 'empty' ? 'empty' : `${phase}_open`;
    else {
      const suffix = { read:'read', summary_scope_view:'scope', summary_read:'summary', terminal:'terminal', term_deposit_read:'deposits', portfolio_return_history_page:'returns' }[operation.action];
      if (suffix) name = `${phase}_${suffix}`;
    }
    if (!name || !inputs[name]) { unsupported.push(operation.action); throw Error(`本写入链未录制该领域：${operation.action}`); }
    assert.deepEqual(operation, inputs[name], `entire normal input equals actual Runtime ${name}`);
    calls.push(name);
    if (name === 'cash_confirm') throw Error('合成断线：实际提交已完成，回包未送达');
    return actual[name];
  };
  const fill = async (prefix, value) => {
    const label = [...app.container.querySelectorAll('label')].find(item => item.textContent.startsWith(prefix));
    await input(label?.querySelector('input'), value);
  };
  const local = ms => { const d = new Date(ms); return `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}T${String(d.getHours()).padStart(2,'0')}:${String(d.getMinutes()).padStart(2,'0')}`; };
  const review = async () => {
    const panel = app.container.querySelector('[aria-label="确认预览"]');
    assert.ok(panel);
    assert.equal(panel.querySelector('input[type="checkbox"]').checked, false);
    assert.equal(button(app.container, '确认写入').disabled, true);
    await act(async () => panel.querySelector('input[type="checkbox"]').click());
    await click(app.container, '确认写入');
  };
  try {
    app = await mount(transport);
    await click(app.container, '建立账户并导入来源');
    const draft = inputs.account_preview.input;
    await fill('账户名称', draft.label);
    await fill('明确期初现金', draft.opening);
    await fill('期初时点', local(draft.opening_ms));
    await fill('来源依据', draft.evidence);
    await click(app.container, '生成预览');
    assert.equal(calls.includes('account_confirm'), false);
    assert.equal(actual.account_preview.accounts.length, 0);
    await review();
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /1000/);
    await click(app.container, '首页');
    assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /1000/);
    await click(app.container, '查看账户与导入来源');
    const cash = inputs.cash_preview.input;
    await fill('现金变化', cash.amount);
    await fill('事件时点', local(cash.effective_ms));
    await fill('同一时点的明确顺序', String(cash.order));
    await fill('来源依据', cash.evidence);
    await click(app.container, '生成预览');
    assert.equal(calls.includes('cash_confirm'), false);
    assert.equal(actual.before_cash_read.snapshot.cash_events.length, 0);
    await review();
    assert.match(app.container.querySelector('[aria-label="确认预览"]').textContent, /确认结果待核对/);
    assert.ok(!app.container.querySelector('[aria-label="当前账本"]'), 'uncertain write is not presented as confirmed');
    await click(app.container, '锁定工作区');
    assert.match(app.container.textContent, /账务确认结果尚不确定/);
    assert.equal(app.container.querySelector('[aria-label="丢弃草稿确认"]'), null);
    assert.equal(button(app.container, '取消预览').disabled, true, 'a possibly committed event cannot be described as cancelled');
    assert.equal(button(app.container, '读取上次确认回执').disabled, false, 'the original receipt remains readable after lost confirmation');
    await click(app.container, '读取上次确认回执');
    assert.equal(cashAttempts, 1, 'receipt recovery never resends a financial write');
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /1025\.5/);
    await click(app.container, '读取上次确认回执');
    assert.match(app.container.textContent, /没有重复记账/);
    for (const stage of ['current', 'reopened']) {
      if (stage === 'reopened') { await app.close(); app = null; phase = stage; app = await mount(transport); }
      await click(app.container, '首页');
      assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /1025\.5/);
      assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /1025\.5/);
      await click(app.container, '资产');
      assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /1025\.5/);
      await click(app.container, '投资终端');
      assert.equal(app.container.querySelector('[aria-label="终端账户"]').value, actual.current_read.snapshot.account.id);
      await click(app.container, '读取账户持仓与行情状态');
      assert.match(app.container.querySelector('[aria-label="终端只读结果"]').textContent, /现金 1025\.5 USD/);
      await click(app.container, '首页');
      await click(app.container, '查看账户与导入来源');
      assert.match(app.container.querySelector('.ledger-holdings-inspector').textContent, /已确认现金记录1 条/);
    }
    assert.equal(calls.filter(name => name === 'account_confirm').length, 1);
    assert.equal(calls.filter(name => name === 'cash_retry').length, 0);
    assert.ok(unsupported.every(action => homeDueReadActions.has(action) || action === 'portfolio_return_sources'), `explicitly rejected unrecorded domains: ${unsupported}`);
  } finally { if (app) await app.close(); Date.now = savedNow; }
});

test('a signed-in file receipt leads to the actual account ledger and portfolio read',async()=>{
  const file={id:'confirmed-source',name:'confirmed.csv',raw_sha256:'synthetic-hash',parser:'nanfeng-exchange-csv-v2',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
  const base={...response([account]),files:[file]};
  const calls=[];
  const mounted=await mount(async operation=>{
    calls.push(operation);
    if(operation.action==='read')return {...base,snapshot};
    if(operation.action==='file_receipt')return {...base,file_receipt:{file_id:file.id,review_id:'confirmed-review',commits:[{imported:[{id:'confirmed-trade',account:account.id}],skipped:[]}]}};
    return portfolioRead(operation,base)??base;
  });
  try{
    await click(mounted.container,'投资终端');
    await input(mounted.container.querySelector('[aria-label="已保存来源"]'),file.id);
    assert.ok(mounted.container.querySelector(`[aria-label="查看已确认账户持仓 ${account.id}"]`));
    const readsBefore=calls.filter(operation=>operation.action==='read').length;
    await click(mounted.container,`查看已确认账户持仓 ${account.id}`);
    assert.equal(calls.filter(operation=>operation.action==='read').length,readsBefore+1);
    assert.ok(mounted.container.querySelector('[aria-label="当前账本"]'));
    const summariesBefore=calls.filter(operation=>operation.action==='summary_read').length;
    await openPortfolioSources(mounted.container);
    assert.equal(mounted.container.querySelector('button[aria-label="资产"]').getAttribute('aria-current'),'page');
    assert.ok(calls.filter(operation=>operation.action==='summary_read').length>summariesBefore,'portfolio route must reread its current estimate');
    assert.deepEqual(calls.filter(operation=>operation.action==='file_confirm'),[],'navigation never recommits the source');
  }finally{await mounted.close();}
});

test('backup recovery requires exact readonly state when confirming, reopening and returning', async () => {
  const preview = { token: 'review-restore', authority: 'local-fixture', principal: 'fixture-user',
    target: 'C:\\isolated\\recovered\\review-restore',
    manifest: { schema_version: 1, data_version: 1, algorithm_version: 1 }, accounts: [],
    source_files: 0, cash_checks: 0, holding_checks: 0, liability_events: 0 };
  let confirmCalls = 0, recoveredOpenCalls = 0, returnCalls = 0;
  const container = window.document.createElement('div'); window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(RecoveryPanel, { blocked: false, candidate: null, request: async operation => {
      if (operation.action === 'recovery_cancel') return {};
      if (operation.action === 'recovery_prepare') return { recovery_preview: preview };
      if (operation.action === 'recovery_confirm') {
        confirmCalls++;
        return confirmCalls === 1
          ? { unlocked: true, readonly: false, location: 'C:\\isolated\\active' }
          : { unlocked: true, readonly: true, location: preview.target };
      }
      if (operation.action === 'recovery_list') return { recovery_workspaces: [{ id: 'review-restore', location: preview.target }] };
      if (operation.action === 'recovery_open') {
        if (operation.workspace === 'review-restore') {
          recoveredOpenCalls++;
          return recoveredOpenCalls === 1
            ? { unlocked: true, readonly: false, location: 'C:\\isolated\\active' }
            : { unlocked: true, readonly: true, location: preview.target };
        }
        returnCalls++;
        return returnCalls === 1
          ? { unlocked: true, readonly: true, location: preview.target }
          : { unlocked: true, readonly: false, location: 'C:\\isolated\\active' };
      }
      throw new Error(`unexpected recovery action: ${operation.action}`);
    } })));
    const fileInput = container.querySelector('input[aria-label="选择已有加密备份"]');
    Object.defineProperty(fileInput, 'files', { configurable: true, value: [new window.File(['fixture'], 'backup.nfzbkp')] });
    await act(async () => fileInput.dispatchEvent(new window.Event('change', { bubbles: true })));
    await input(container.querySelector('input[aria-label="单独保管的恢复码"]'), 'synthetic-code');
    await click(container, '验证备份并预览');
    assert.ok(container.querySelector('[aria-label="恢复确认预览"]'));
    await act(async () => container.querySelector('[aria-label="恢复确认预览"] input[type="checkbox"]').click());
    await click(container, '确认恢复并打开只读工作区');
    assert.ok(container.querySelector('[aria-label="恢复确认预览"]'), 'wrong target or writable response must preserve the preview');
    assert.match(container.querySelector('[role="alert"]').textContent, /恢复回执与预览目标不一致/);
    assert.equal(button(container, '确认恢复并打开只读工作区').disabled, true, 'a mismatched receipt cannot be immediately resubmitted');
    await act(async () => container.querySelector('[aria-label="恢复确认预览"] input[type="checkbox"]').click());
    await click(container, '确认恢复并打开只读工作区');
    assert.equal(container.querySelector('[aria-label="恢复确认预览"]'), null);
    assert.equal(confirmCalls, 2);
    await click(container, '列出已恢复工作区');
    await click(container, '打开恢复工作区 review-r');
    assert.match(container.querySelector('[role="alert"]').textContent, /恢复工作区回执与选择不一致/);
    await click(container, '打开恢复工作区 review-r');
    assert.equal(container.querySelector('[role="alert"]'), null);
    await click(container, '返回当前账本');
    assert.match(container.querySelector('[role="alert"]').textContent, /当前账本尚未恢复/);
    await click(container, '返回当前账本');
    assert.equal(container.querySelector('[role="alert"]'), null);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('lost local fund confirmation receipt is reconciled from the exact persisted candidate without resubmitting', async () => {
  const candidate = { id: 'fund-preview-one', prepared_ms: 100,
    draft: { statement_id: 'fund-statement-one', kind: 'subscribe', currency: 'CNY', amount: '100', shares: null,
      order_ms: 100, estimate: null, estimate_ms: null, reason: 'synthetic fund request' },
    order: { id: 'fund-order-one', currency: 'CNY', source_fingerprint: 'fixture-fingerprint' },
    anchor: { statement: { id: 'fund-statement-one', fund: 'fund-one', profile_id: 'profile-one' } } };
  const emptyView = { at_ms: 200, rows: [], facts: [] };
  const savedView = { at_ms: 200, rows: [{ candidate, confirmation: null, lifecycle: { state: 'pending' },
    projection: { state: 'unknown', reason: 'no_confirmed_order' },
    reconciliation: { result: { unknown: { reason: 'projection_not_ready' } } } }], facts: [{ kind: 'candidate' }] };
  let committed = false, finishCalls = 0, recoveryReads = 0;
  const container = window.document.createElement('div'); window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(FundOrderPanel, { readonly: false, request: async operation => {
      if (operation.action === 'fund_view') return { fund_view: { accounts: [], platforms: [], files: [{
        file: { id: 'fund-statement-one', parsed: { status: 'confirmed', fund_code: '000001', currency: 'CNY' } }, receipt: { id: 'receipt-one' },
      }] } };
      if (operation.action === 'fund_orders_view') {
        recoveryReads++;
        return { fund_orders_view: committed ? savedView : emptyView };
      }
      if (operation.action === 'fund_order_prepare') return { fund_order_preview: { kind: 'candidate', value: candidate } };
      if (operation.action === 'fund_order_finish') { finishCalls++; committed = true; throw new Error('基金确认回执传输中断'); }
      throw new Error(`unexpected fund action: ${operation.action}`);
    } })));
    const panel = container.querySelector('[aria-label="本地基金候选与独立确认"]');
    panel.open = true;
    await click(container, '读取基金候选与投影');
    await input(container.querySelector('select[aria-label="基金订单身份来源"]'), 'fund-statement-one');
    await input(container.querySelector('input[aria-label="基金申请币种"]'), 'CNY');
    await input(container.querySelector('input[aria-label="基金申请数值"]'), '100');
    await input(container.querySelector('input[aria-label="基金申请理由"]'), 'synthetic fund request');
    await click(container, '预览本地基金候选');
    await act(async () => container.querySelector('[aria-label="基金订单发布预览"] input[type="checkbox"]').click());
    await click(container, '明确保存基金本地记录');
    assert.ok(container.querySelector('[aria-label="基金订单发布预览"]'), 'a lost receipt must not discard the original preview');
    assert.equal(button(container, '明确保存基金本地记录').disabled, true, 'uncertain write must not be blindly retried');
    await click(container, '核对基金本地记录');
    assert.equal(container.querySelector('[aria-label="基金订单发布预览"]'), null);
    assert.match(container.textContent, /已从本地订单视图核实/);
    assert.equal(finishCalls, 1);
    assert.equal(recoveryReads, 2);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('a fund finish response without the matching persisted candidate keeps confirmation uncertain', async () => {
  const candidate = { id: 'candidate-unmatched', prepared_ms: 100,
    draft: { statement_id: 'statement-unmatched', kind: 'subscribe', currency: 'CNY', amount: '100', shares: null,
      order_ms: 100, estimate: null, estimate_ms: null, reason: 'synthetic review' },
    order: { id: 'order-unmatched', currency: 'CNY', source_fingerprint: 'fixture' },
    anchor: { statement: { id: 'statement-unmatched', fund: 'fund-one', profile_id: 'profile-one' } } };
  const container = window.document.createElement('div'); window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(FundOrderPanel, { readonly: false, request: async operation => {
      if (operation.action === 'fund_view') return { fund_view: { accounts: [], platforms: [], files: [{
        file: { id: 'statement-unmatched', parsed: { status: 'confirmed', fund_code: '000001', currency: 'CNY' } }, receipt: { id: 'receipt' },
      }] } };
      if (operation.action === 'fund_orders_view') return { fund_orders_view: { at_ms: 200, rows: [], facts: [] } };
      if (operation.action === 'fund_order_prepare') return { fund_order_preview: { kind: 'candidate', value: candidate } };
      if (operation.action === 'fund_order_finish') return { fund_orders_view: { at_ms: 201, rows: [], facts: [] } };
      throw new Error(`unexpected fund action: ${operation.action}`);
    } })));
    container.querySelector('[aria-label="本地基金候选与独立确认"]').open = true;
    await click(container, '读取基金候选与投影');
    await input(container.querySelector('select[aria-label="基金订单身份来源"]'), 'statement-unmatched');
    await input(container.querySelector('input[aria-label="基金申请币种"]'), 'CNY');
    await input(container.querySelector('input[aria-label="基金申请数值"]'), '100');
    await input(container.querySelector('input[aria-label="基金申请理由"]'), 'synthetic review');
    await click(container, '预览本地基金候选');
    await act(async () => container.querySelector('[aria-label="基金订单发布预览"] input[type="checkbox"]').click());
    await click(container, '明确保存基金本地记录');
    assert.ok(container.querySelector('[aria-label="基金订单发布预览"]'));
    assert.equal(button(container, '明确保存基金本地记录').disabled, true);
    assert.doesNotMatch(container.textContent, /本地记录已确认/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('five primary navigation routes and research subpages keep the active route in sync', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(InvestmentWorkspace, {
      ...props, ledger: page => h('section', { 'aria-label': '当前模块' }, page),
    })));
    const navigation = container.querySelector('nav[aria-label="常用功能导航"]');
    assert.ok(navigation, 'five primary routes remain accessible');
    assert.deepEqual([...navigation.querySelectorAll('button')].map(item => item.textContent.trim()), ['首页', '市场', '自选', '研究', '资产']);
    for (const label of ['市场', '自选', '研究', '资产', '首页']) {
      await click(navigation, label);
      assert.equal(button(navigation, label).getAttribute('aria-current'), 'page');
      assert.equal(navigation.querySelectorAll('[aria-current="page"]').length, 1);
    }
    await click(navigation, '研究');
    for (const [label, route] of [['估值', 'valuation'], ['机会观察', 'opportunities'], ['日志与会议', 'journal'], ['公司研究', 'research']]) {
      await click(container.querySelector('[aria-label="研究分类"]'), label);
      assert.equal(container.querySelector('[aria-label="当前模块"]').textContent, route);
      assert.equal(button(navigation, '研究').getAttribute('aria-current'), 'page');
    }
    assert.equal(container.querySelector('select[aria-label="切换功能模块"]'), null, 'retired duplicate selector is not restored');
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('module navigation retains an unsaved account draft and does not reopen the identity vault', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    assert.ok(['open', 'fund_view', 'fund_orders_view', 'summary_scope_view', 'portfolio_return_history_page'].includes(request.action) ||
      homeDueReadActions.has(request.action), 'navigation must not issue financial mutations');
    if (request.action === 'fund_view') return { ...response(), fund_view: { accounts: [], platforms: [], files: [] } };
    const background = portfolioRead(request, response());
    if (background) return background;
    return response();
  });
  try {
    await click(app.container, '投资终端');
    const name = [...app.container.querySelectorAll('label')].find(label => label.textContent === '账户名称')?.querySelector('input');
    await input(name, '尚未提交的账户名称');
    await click(app.container, '基金');
    assert.ok(name.closest('[hidden]'), 'the draft panel is retained but not visible in another module');
    await click(app.container, '设置');
    await click(app.container, '投资终端');
    const restored = [...app.container.querySelectorAll('label')].find(label => label.textContent === '账户名称')?.querySelector('input');
    assert.equal(restored.value, '尚未提交的账户名称');
    assert.equal(restored, name, 'navigation must retain the original form, not recreate it');
    assert.equal(calls.filter(action=>action==='open').length,1,'navigation must not reopen the identity vault');
    assert.equal(calls.includes('summary_read'),false,'an empty vault must not present a financial estimate');
    assert.ok(calls.includes('fund_orders_view'),'asset fund holdings use the existing read projection');
  } finally { await app.close(); }
});

test('fund uncertainty reaches native close and logout guards and returns to the original fund draft',async()=>{
 let closeHandler,logoutCalls=0,destroyed=0,writes=0;
 const lifecycle={async onCloseRequested(handler){closeHandler=handler;return()=>{}},async destroy(){destroyed++}};
 const app=await mount(async operation=>{
  const base=response();
  if(operation.action==='fund_view')return {...base,fund_view:{accounts:[],platforms:[],files:[]}};
  if(operation.action==='fund_account_configure'){writes++;throw new Error('lost configuration response')}
  return portfolioRead(operation,base)??base;
 },{onLogout:()=>logoutCalls++,windowLifecycle:lifecycle});
 try{
  await click(app.container,'基金');
    await click(app.container.querySelector('[aria-label="基金资产与操作"]'), '更多');
    await click(app.container, '平台与对账');
  await input(app.container.querySelector('[aria-label="基金账户本地别名"]'),'隔离基金账户');
  await input(app.container.querySelector('[aria-label="基金配置理由"]'),'原配置草稿');
  await act(async()=>[...app.container.querySelectorAll('label')].find(e=>e.textContent.includes('明确追加本地配置版本')).querySelector('input').click());
  await click(app.container,'确认保存基金平台配置');
  const previousWidth=window.innerWidth,previousHeight=window.innerHeight;
  try{
   for(const [width,height] of [[797,150],[360,697],[412,797]]){
    await act(async()=>{Object.defineProperty(window,'innerWidth',{configurable:true,value:width});Object.defineProperty(window,'innerHeight',{configurable:true,value:height});window.dispatchEvent(new Event('resize'));await new Promise(resolve=>setTimeout(resolve,20));});
    assert.equal(app.container.querySelector('[aria-label="基金账户本地别名"]').value,'隔离基金账户');
    assert.equal(app.container.querySelector('[aria-label="基金配置理由"]').value,'原配置草稿');
    assert.equal(writes,1,'viewport changes must never resend the result-unknown write');
   }
  }finally{Object.defineProperty(window,'innerWidth',{configurable:true,value:previousWidth});Object.defineProperty(window,'innerHeight',{configurable:true,value:previousHeight});}
  await click(app.container,'设置');await click(app.container,'注销当前身份');
  assert.equal(logoutCalls,0);assert.match(app.container.textContent,/基金写入结果可能已保存/);
  await click(app.container,'先核对基金保存结果');assert.equal(app.container.querySelector('button[aria-label="基金"]').getAttribute('aria-current'),'page');
  assert.equal(app.container.querySelector('[aria-label="基金配置理由"]').value,'原配置草稿');
  let prevented=false;await act(async()=>closeHandler({preventDefault(){prevented=true}}));assert.equal(prevented,true);assert.equal(destroyed,0);assert.match(app.container.textContent,/基金写入结果可能已保存/);
  await click(app.container,'返回核对回执');assert.equal(app.container.querySelector('button[aria-label="基金"]').getAttribute('aria-current'),'page');assert.equal(writes,1);
 }finally{await app.close()}
});

test('mixed foundation uncertainty returns close and logout to its explicit domain instead of another dirty form',async()=>{
 let closeHandler,reportDraft,shown;
 const lifecycle={async onCloseRequested(handler){closeHandler=handler;return()=>{}},async destroy(){throw Error('unexpected exit')}};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(h(InvestmentWorkspace,{...props,windowLifecycle:lifecycle,ledger:(page,_navigate,sink)=>{shown=page;reportDraft=sink;return null}})));
  await act(async()=>reportDraft({dirty:true,uncertain:true,label:'基金草稿及行情快照草稿',recoveryLabel:'行情快照草稿',recoveryPage:'journal'}));
  await act(async()=>closeHandler({preventDefault(){}}));assert.match(container.textContent,/行情快照草稿结果尚未核实/);await click(container,'返回核对回执');assert.equal(shown,'journal');
  await click(container,'设置');await click(container,'注销当前身份');await click(container,'先核对行情快照草稿结果');assert.equal(shown,'journal');
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('closing the native workspace protects an unfinished financial draft until explicitly discarded', async () => {
  let closeHandler, reportDraft, destroyed = 0;
  const lifecycle = {
    async onCloseRequested(handler) { closeHandler = handler; return () => {}; },
    async destroy() { destroyed += 1; },
  };
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(InvestmentWorkspace, {
      ...props, windowLifecycle: lifecycle,
      ledger: (_page, _navigate, onDraftStateChange) => { reportDraft = onDraftStateChange; return null; },
    })));
    assert.equal(typeof closeHandler, 'function', 'the normal native workspace must register its close request');
    await act(async () => reportDraft({ dirty: true, uncertain: false, label: '账户草稿' }));
    let prevented = false;
    await act(async () => closeHandler({ preventDefault() { prevented = true; } }));
    assert.equal(prevented, true);
    assert.equal(destroyed, 0);
    assert.match(container.textContent, /账户草稿尚未保存/);
    await click(container, '继续编辑');
    assert.equal(destroyed, 0);
    await act(async () => closeHandler({ preventDefault() {} }));
    await click(container, '确认退出');
    assert.equal(destroyed, 1);
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('a lost file confirmation receipt blocks silent native exit and points back to its exact receipt', async () => {
  let closeHandler, reportDraft, destroyed = 0;
  const lifecycle = {
    async onCloseRequested(handler) { closeHandler = handler; return () => {}; },
    async destroy() { destroyed += 1; },
  };
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(InvestmentWorkspace, {
      ...props, windowLifecycle: lifecycle,
      ledger: (_page, _navigate, onDraftStateChange) => { reportDraft = onDraftStateChange; return null; },
    })));
    let emptyPrevented = false;
    await act(async () => closeHandler({ preventDefault() { emptyPrevented = true; } }));
    assert.equal(emptyPrevented, false, 'clean workspace follows the normal native close path');
    await act(async () => reportDraft({ dirty: false, uncertain: true, label: '文件确认回执' }));
    let uncertainPrevented = false;
    await act(async () => closeHandler({ preventDefault() { uncertainPrevented = true; } }));
    assert.equal(uncertainPrevented, true);
    assert.equal(destroyed, 0);
    assert.match(container.querySelector('[role="dialog"]').textContent, /重新登录后须先核对原回执/);
    await click(container, '返回核对回执');
    assert.equal(container.querySelector('[role="dialog"]'), null);
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('switching accounts does not silently discard an unsaved term deposit draft', async () => {
  const other = { ...account, id: 'other-account', label: '另一账户' };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    const base = response([account, other]);
    if (request.action === 'read') return { ...base, snapshot: { ...snapshot, account: request.account === other.id ? other : account } };
    if (request.action === 'term_deposit_read') return { ...base, snapshot: { ...snapshot, account: request.account === other.id ? other : account }, term_deposits: [] };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '资产');
    const selector = app.container.querySelector('select[aria-label="当前账户"]');
    await input(selector, account.id);
    const panel = app.container.querySelector('[aria-label="定期存款"]');
    assert.ok(panel);
    await act(async () => panel.querySelector('summary').click());
    const evidence = [...panel.querySelectorAll('label')].find(label => label.textContent.startsWith('存款凭证或来源依据'))?.querySelector('input');
    await input(evidence, '尚未保存的合同凭证');
    await input(selector, other.id);
    assert.equal(selector.value, account.id, 'switching must wait for an explicit draft decision');
    assert.equal(evidence.value, '尚未保存的合同凭证');
    assert.match(app.container.textContent, /定存草稿尚未保存/);
    await click(app.container, '继续编辑当前账户');
    assert.equal(selector.value, account.id);
    assert.equal(evidence.value, '尚未保存的合同凭证');
    await input(selector, other.id);
    await click(app.container, '丢弃定存草稿并切换账户');
    assert.equal(selector.value, other.id);
    assert.equal(app.container.querySelector('[aria-label="定期存款"] input[value="尚未保存的合同凭证"]'), null);
    assert.ok(!calls.includes('term_deposit_open'), 'discarding a draft must not write a deposit');
  } finally { await app.close(); }
});

test('liability draft account replacement waits for explicit discard and cancel preserves the original account',async()=>{
 const other={...account,id:'liability-other',label:'另一负债账户'},calls=[];
 const app=await mount(async request=>{calls.push(request.action);const base=response([account,other]);if(request.action==='read')return {...base,snapshot:{...snapshot,account:request.account===other.id?other:account}};return portfolioRead(request,base)??base});
 try{
  await click(app.container,'资产');const selector=app.container.querySelector('[aria-label="当前账户"]');await input(selector,account.id);
  await click(app.container, '负债');
  const basis=[...app.container.querySelector('[aria-label="负债事实与只读计算"]').querySelectorAll('label')].find(label=>label.textContent==='单行起点依据').querySelector('input');await input(basis,'保留负债起点依据');
  await input(selector,other.id);assert.equal(selector.value,account.id);await click(app.container,'继续编辑当前账户');assert.equal(basis.value,'保留负债起点依据');
  await input(selector,other.id);await click(app.container,'丢弃负债草稿并切换账户');assert.equal(selector.value,other.id);assert.equal(app.container.querySelector('[aria-label="负债事实与只读计算"] input[value="保留负债起点依据"]'),null);assert.ok(!calls.includes('liability_history_confirm'));
 }finally{await app.close()}
});

test('cash draft cannot be carried into another account when the account changes', async () => {
  const other = { ...account, id: 'cash-other-account', label: '第二现金账户' };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account, other]);
    if (request.action === 'read') return { ...base, snapshot: { ...snapshot, account: request.account === other.id ? other : account } };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    const selector = app.container.querySelector('select[aria-label="当前账户"]');
    await input(selector, account.id);
    const form = [...app.container.querySelectorAll('form')].find(item => item.textContent.includes('现金变化'));
    assert.ok(form);
    const amount = [...form.querySelectorAll('label')].find(item => item.textContent.startsWith('现金变化'))?.querySelector('input');
    const evidence = [...form.querySelectorAll('label')].find(item => item.textContent.startsWith('来源依据'))?.querySelector('input');
    await input(amount, '25.75');
    await input(evidence, '只属于隔离账户的人工现金依据');
    await input(selector, other.id);
    assert.equal(selector.value, account.id, 'the draft belongs to its original account');
    assert.equal(amount.value, '25.75');
    assert.equal(evidence.value, '只属于隔离账户的人工现金依据');
    assert.ok(!calls.some(item => item.action === 'preview'));
    await click(app.container, '丢弃账务草稿并切换账户');
    assert.equal(selector.value, other.id);
    assert.equal(amount.value, '', 'discarding must clear the old account amount');
    assert.equal(evidence.value, '', 'discarding must clear the old account evidence');
  } finally { await app.close(); }
});

test('an edited cash date alone remains bound to its original account', async () => {
  const other = { ...account, id: 'date-other-account', label: '另一日期账户' };
  const app = await mount(async request => {
    const base = response([account, other]);
    if (request.action === 'read') return { ...base, snapshot: { ...snapshot, account: request.account === other.id ? other : account } };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    const selector = app.container.querySelector('select[aria-label="当前账户"]');
    await input(selector, account.id);
    const eventTime = [...app.container.querySelectorAll('label')].find(item => item.textContent.startsWith('事件时点'))?.querySelector('input');
    await input(eventTime, '2026-08-20T12:34');
    await input(selector, other.id);
    assert.equal(selector.value, account.id);
    assert.equal(eventTime.value, '2026-08-20T12:34');
  } finally { await app.close(); }
});

test('asset maintenance new account opens its visible editor without writing', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'read') return { ...base, snapshot };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '资产');
    const maintenance = app.container.querySelector('details[aria-label="账户与录入管理"]');
    assert.ok(maintenance);
    maintenance.open = true;
    await click(app.container, '新建账户');
    const editor = [...app.container.querySelectorAll('form')].find(form =>
      [...form.querySelectorAll('label')].some(label => label.textContent === '账户名称'));
    assert.ok(editor, 'normal account action must provide its original editor');
    assert.equal(Boolean(editor.closest('[hidden]')), false, 'the editor must be visible from the asset action');
    assert.ok(!calls.some(request => ['preview', 'confirm'].includes(request.action)), 'opening the editor does not create financial facts');
  } finally { await app.close(); }
});

test('asset maintenance existing new account editor retains the empty-workspace draft', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([]);
    assert.ok(calls.length <= 32, 'bounded empty-account fixture must not repeat requests');
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    const label = [...app.container.querySelectorAll('label')].find(item => item.textContent === '账户名称')?.querySelector('input');
    await input(label, '隔离待确认账户草稿');
    await click(app.container, '资产');
    assert.equal(app.container.querySelector('.investment-workspace')?.dataset.page, 'portfolio', 'the fixture must use an allowed navigation before inspecting asset controls');
    const maintenance = app.container.querySelector('details[aria-label="账户与录入管理"]');
    assert.ok(maintenance);maintenance.open = true;
    await click(app.container, '新建账户');
    const editor = [...app.container.querySelectorAll('form')].find(form =>
      [...form.querySelectorAll('label')].some(item => item.textContent === '账户名称'));
    assert.ok(editor, 'an already-active new-account state must still reveal its editor');
    assert.equal(Boolean(editor.closest('[hidden]')), false);
    assert.equal([...editor.querySelectorAll('label')].find(item => item.textContent === '账户名称').querySelector('input').value, '隔离待确认账户草稿');
    assert.ok(!calls.some(request => ['preview', 'confirm'].includes(request.action)));
  } finally { await app.close(); }
});

test('asset maintenance readonly workspace cannot create an account', async () => {
  const calls=[];
  const app=await mount(async request=>{
    calls.push(request);assert.ok(calls.length<=32,'readonly fixture request bound');
    const base={...response([]),readonly:true};
    return portfolioRead(request,base)??base;
  });
  try{
    await click(app.container,'资产');
    const maintenance=app.container.querySelector('details[aria-label="账户与录入管理"]');
    assert.ok(maintenance);maintenance.open=true;
    assert.equal(button(maintenance,'新建账户').disabled,true);
    assert.ok(!calls.some(request=>['preview','confirm'].includes(request.action)));
  }finally{await app.close();}
});

test('asset maintenance locking the empty workspace removes account editing', async () => {
  const calls=[];
  const app=await mount(async request=>{
    calls.push(request);assert.ok(calls.length<=32,'locked fixture request bound');
    if(request.action==='close')return {...response([]),unlocked:false,location:''};
    const base=response([]);return portfolioRead(request,base)??base;
  });
  try{
    await click(app.container,'投资终端');
    await click(app.container,'锁定工作区');
    assert.equal([...app.container.querySelectorAll('button')].some(item=>item.textContent.trim()==='新建账户'),false);
    assert.equal([...app.container.querySelectorAll('label')].some(item=>item.textContent==='账户名称'),false);
    assert.ok(!calls.some(request=>['preview','confirm'].includes(request.action)));
  }finally{await app.close();}
});

test('starting a new account cannot silently replace a cash draft', async () => {
  const app = await mount(async request => {
    const base = response([account]);
    if (request.action === 'read') return { ...base, snapshot };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    const form = [...app.container.querySelectorAll('form')].find(item => item.textContent.includes('现金变化'));
    const evidence = [...form.querySelectorAll('label')].find(item => item.textContent.startsWith('来源依据'))?.querySelector('input');
    await input(evidence, '原账户的未提交现金依据');
    await click(app.container, '新建账户');
    assert.equal(evidence.value, '原账户的未提交现金依据');
    assert.ok(form.textContent.includes('现金变化'), 'the original event editor must remain active');
    await click(app.container, '丢弃账务草稿并新建账户');
    assert.ok([...app.container.querySelectorAll('label')].some(item => item.textContent === '账户名称'));
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, '');
  } finally { await app.close(); }
});

test('locking a vault with a term deposit draft requires an explicit discard', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    const base = response([account]);
    if (request.action === 'read' || request.action === 'term_deposit_read')
      return { ...base, snapshot, term_deposits: [] };
    if (request.action === 'close') return { ...base, unlocked: false };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '资产');
    const panel = app.container.querySelector('[aria-label="定期存款"]');
    await act(async () => panel.querySelector('summary').click());
    const evidence = [...panel.querySelectorAll('label')].find(label => label.textContent.startsWith('存款凭证或来源依据'))?.querySelector('input');
    await input(evidence, '待核对的结清依据');
    await click(app.container, '锁定工作区');
    assert.ok(!calls.includes('close'), 'a draft must not be silently removed by locking');
    assert.equal(evidence.value, '待核对的结清依据');
    await click(app.container, '继续编辑当前账户');
    assert.ok(!calls.includes('close'));
    await click(app.container, '设置');
    await click(app.container, '锁定当前资料库');
    assert.ok(!calls.includes('close'), 'the settings lock must honor the retained portfolio draft');
    await click(app.container, '丢弃定存草稿并锁定工作区');
    assert.ok(calls.includes('close'));
    assert.equal(app.container.querySelector('[aria-label="定期存款"]'), null);
  } finally { await app.close(); }
});

test('locking the vault protects an unfinished file mapping and returns to the same source', async () => {
  const file = { id: 'file-lock-draft', name: 'mapping.csv', parser: 'nanfeng-exchange-csv-v2', raw_sha256: 'mapping-hash',
    groups: [{ id: 'group-lock', source_account: 'broker-1', symbol: 'ABC', venue: 'XHKG', currency: 'USD', lines: [2] }],
    document: { rows: [{}], issues: [], subtotal_lines: [], balances: [] } };
  const security = { listing: 'listing-lock', symbol: 'ABC', name: 'ABC', currency: 'USD', venue: 'XHKG', kind: 'stock' };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    const base = { ...response([account]), securities: [security], files: [file] };
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'file_receipt') return { ...base, file_receipt: null };
    if (request.action === 'close') return { ...base, unlocked: false, location: '' };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await input(app.container.querySelector('select[aria-label="账户映射 ABC"]'), account.id);
    await click(app.container, '设置');
    await click(app.container, '锁定当前资料库');
    assert.ok(!calls.includes('close'), 'mapping draft must not disappear through settings lock');
    assert.match(app.container.textContent, /文件草稿尚未保存/);
    await click(app.container, '继续审阅文件');
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, file.id);
    assert.equal(app.container.querySelector('select[aria-label="账户映射 ABC"]').value, account.id);
    await click(app.container, '设置');
    await click(app.container, '锁定当前资料库');
    await click(app.container, '丢弃文件草稿并锁定工作区');
    assert.equal(calls.filter(action => action === 'close').length, 1);
  } finally { await app.close(); }
});

test('signing out with a file mapping draft requires an explicit choice and cancel keeps the source', async () => {
  const file = { id: 'file-logout-draft', name: 'logout.csv', parser: 'nanfeng-exchange-csv-v2', raw_sha256: 'logout-hash',
    groups: [{ id: 'group-logout', source_account: 'broker-1', symbol: 'ABC', venue: 'XHKG', currency: 'USD', lines: [2] }],
    document: { rows: [{}], issues: [], subtotal_lines: [], balances: [] } };
  let logoutCalls = 0;
  const app = await mount(async request => {
    const base = { ...response([account]), files: [file] };
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'file_receipt') return { ...base, file_receipt: null };
    return portfolioRead(request, base) ?? base;
  }, { onLogout: () => { logoutCalls++; } });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await input(app.container.querySelector('select[aria-label="账户映射 ABC"]'), account.id);
    await click(app.container, '设置');
    await click(app.container, '注销当前身份');
    assert.equal(logoutCalls, 0, 'identity must remain mounted while the user decides what to do with the file draft');
    assert.match(app.container.textContent, /文件草稿.*注销/);
    await click(app.container, '继续审阅文件');
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, file.id);
    assert.equal(app.container.querySelector('select[aria-label="账户映射 ABC"]').value, account.id);
    await click(app.container, '设置');
    await click(app.container, '注销当前身份');
    await click(app.container, '仍要注销并丢弃未保存输入');
    assert.equal(logoutCalls, 1);
  } finally { await app.close(); }
});

test('an uncertain file confirmation cannot be discarded by locking before its exact receipt is checked', async () => {
  const file = { id: 'file-uncertain-lock', name: 'uncertain.csv', parser: 'nanfeng-exchange-csv-v2', raw_sha256: 'uncertain-hash',
    groups: [{ id: 'group-uncertain', source_account: 'broker-1', symbol: 'ABC', venue: 'XHKG', currency: 'USD', lines: [2] }],
    document: { rows: [{}], issues: [], subtotal_lines: [], balances: [] } };
  const security = { listing: 'listing-uncertain', symbol: 'ABC', name: 'ABC', currency: 'USD', venue: 'XHKG', kind: 'stock' };
  const review = { id: 'review-uncertain', file, groups: [{ mapping: { group: 'group-uncertain', account: account.id, listing: security.listing },
    batch_id: 'batch-uncertain', source_lines: [2], preview: { issues: [], rows: [{ row: { id: 'candidate-uncertain', line: 2,
      value: { side: 'buy', quantity: '1', execution_price: '10', fee: '0', tax: '0', currency: 'USD', trade_ms: 2000, settlement_ms: 3000 }, issues: [] }, status: 'new' }] } }] };
  const calls = [];
  let committed = false;
  const app = await mount(async request => {
    calls.push(request.action);
    const base = { ...response([account]), securities: [security], files: [file] };
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'file_receipt') return { ...base, file_receipt: committed ? {
      file_id: file.id, review_id: review.id, commits: [{ imported: [], skipped: [] }],
    } : null };
    if (request.action === 'file_prepare') return { ...base, file_review: review };
    if (request.action === 'file_confirm') { committed = true; throw new Error('确认回执传输中断'); }
    if (request.action === 'close') return { ...base, unlocked: false, location: '' };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await input(app.container.querySelector('select[aria-label="账户映射 ABC"]'), account.id);
    await input(app.container.querySelector('select[aria-label="证券映射 ABC"]'), security.listing);
    await click(app.container, '生成整文件预览');
    await click(app.container, '设置');
    await click(app.container, '锁定当前资料库');
    assert.ok([...app.container.querySelectorAll('button')].some(item => item.textContent.includes('丢弃文件草稿并锁定工作区')));
    await click(app.container, '投资终端');
    await input(app.container.querySelector('input[aria-label="文件审阅理由"]'), '核对合成来源');
    await act(async () => app.container.querySelector('[aria-label="文件确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认整文件写入');
    assert.ok(![...app.container.querySelectorAll('button')].some(item => item.textContent.includes('丢弃文件草稿并锁定工作区')),
      'an earlier discard prompt must not survive an uncertain write result');
    await click(app.container, '设置');
    await click(app.container, '锁定当前资料库');
    assert.equal(calls.filter(action => action === 'close').length, 0);
    assert.match(app.container.textContent, /文件确认结果尚不确定.*读取当前文件的确认回执/);
    assert.ok(app.container.querySelector('[aria-label="文件导入与对账"]'), 'recovery stays on the exact source');
    await click(app.container, '读取文件确认回执');
    assert.match(app.container.textContent, /文件已确认/);
    await click(app.container, '设置');
    await click(app.container, '锁定当前资料库');
    assert.equal(calls.filter(action => action === 'close').length, 1, 'an authoritative receipt resolves uncertainty without a false draft warning');
  } finally { await app.close(); }
});

test('an empty vault opens the normal account creation form without a sample balance', async () => {
  const calls = [];
  const app = await mount(async request => { calls.push(request); return portfolioRead(request, response()) ?? response(); });
  try {
    assert.equal(app.container.querySelector('[aria-label="当前账本"]'), null);
    await click(app.container, '投资终端');
    await click(app.container, '新建账户');
    assert.equal(button(app.container, '投资终端').getAttribute('aria-current'), 'page');
    assert.ok([...app.container.querySelectorAll('label')].some(label => label.textContent === '账户名称'));
    assert.equal(calls.filter(call => call.action === 'open').length, 1);
    assert.equal(calls.some(call => ['preview', 'confirm'].includes(call.action)), false, 'opening the form must not write or create a sample balance');
    assert.equal(app.container.querySelector('[aria-label="当前账本"]'), null);
  } finally { await app.close(); }
});

test('one HKD ledger defaults the asset summary to its real currency without inventing FX', async () => {
  const hkd = { ...account, id: 'hkd-account', currency: 'HKD', label: '港币账户' };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([hkd]);
    if (request.action === 'open') return base;
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [hkd], groups: [], scopes: [] } };
    if (request.action === 'summary_read') return { ...base, summary: {
      query: request.query, fingerprint: 'hkd-source', total: request.query.currency === 'HKD' ? '150.25' : null,
      status: request.query.currency === 'HKD' ? 'complete_estimate' : 'partial_unknown',
      rows: [{ account: hkd.id, label: hkd.label, currency: 'HKD', cash: '150.25', holdings: '0',
        converted_cash: null, converted_holdings: null, issues: request.query.currency === 'HKD' ? [] : ['missing_fx'] }],
    } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [] };
    throw Error(`unexpected ${request.action}`);
  });
  try {
    await openPortfolioSources(app.container);
    assert.equal(calls.find(call => call.action === 'summary_read')?.query.currency, 'HKD');
    const home=app.container.querySelector('[aria-label="当前资产报表"]').textContent;
    assert.match(home, /150\.25 HKD/);
    await click(app.container, '返回更多');
    await click(app.container, '净资产与负债来源');
    assert.match(app.container.querySelector('[aria-label="范围净资产与负债来源"]').textContent, /范围净资产估算 未知/);
    await click(app.container, '返回更多');
    await click(app.container, '身份多币种汇总与历史审阅');
    await input(app.container.querySelector('[aria-label="报告币"]'), 'USD');
    await click(app.container, '读取跨币汇总');
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.currency, 'USD', 'explicit report currency must win over the single-account default');
  } finally { await app.close(); }
});

test('saving a new fund account selects the exact returned profile for the next source step', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const profile = { id:'new-profile', account_reference:'new-account', enabled:true,
    platform:'southern', consent_version:'identity-local-fund-account-v3',
    capabilities:['import_file','manual_confirmation'], recorded_ms:100, source_summary:'独立本地账户' };
  const accountState = { account:{id:'new-account',platform:'southern',label:'新基金账户',created_ms:100},profile };
  let created = false;
  const inventory = () => ({ accounts: created?[accountState]:[], platforms:[{platform:'southern',configured:false,enabled:false,connected:false,verified:false,profile:null}], files:[] });
  const request = async operation => {
    if(operation.action==='fund_view')return {fund_view:inventory()};
    if(operation.action==='fund_account_configure'){
      assert.equal(operation.reason,profile.source_summary);
      assert.equal(operation.label,accountState.account.label);
      assert.equal(operation.account_id,null);
      assert.equal(operation.enabled,true);
      assert.equal(operation.confirmed,true);
      created=true;return {fund_profile:profile,fund_view:inventory()};
    }
    throw Error(`unexpected ${operation.action}`);
  };
  try {
    await act(async()=>root.render(h(FundPanel,{readonly:false,request})));
    await input(container.querySelector('[aria-label="基金账户本地别名"]'),'新基金账户');
    await input(container.querySelector('[aria-label="基金配置理由"]'),'独立本地账户');
    await act(async()=>{[...container.querySelectorAll('label')].find(x=>x.textContent.includes('启用本地文件导入及本人手工抄录权限')).querySelector('input').click();[...container.querySelectorAll('label')].find(x=>x.textContent.includes('明确追加本地配置版本')).querySelector('input').click();});
    await click(container,'确认保存基金平台配置');
    assert.equal(container.querySelector('[aria-label="本地基金账户"]').value,'new-account');
    assert.doesNotMatch(container.querySelector('[aria-label="手工抄录基金对账单"]').textContent,/当前账户未启用手工抄录/);
  } finally { await act(async()=>root.unmount()); container.remove(); }
});

test('fund statement transcription archives a distinct manual source then requires preview confirmation', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const profile = { id: 'fund-profile-1', account_reference: 'fund-account-1', enabled: true,
    capabilities: ['import_file', 'manual_confirmation'], recorded_ms: 100, source_summary: 'local use' };
  const accountState = { account: { id: 'fund-account-1', platform: 'southern', label: '南方基金账户', created_ms: 100 }, profile };
  let file = null, confirmed = false, archived = null;
  const calls = [];
  const request = async operation => {
    calls.push(operation.action);
    if(operation.action === 'fund_view')return { fund_view: { accounts: [accountState], platforms: [{platform:'southern',configured:true,enabled:true,connected:false,verified:false,profile}], files: file ? [{ account_reference: 'fund-account-1', account_label: '南方基金账户', account_legacy_unverified:false, file, receipt:confirmed?{file_id:file.id,confirmed_ms:200,report:{result:{unknown:{reason:'projection_not_ready'}},input_fingerprint:'fixture'}}:null, current:null, valuation:null }] : [] } };
    if(operation.action === 'fund_cancel')return {};
    if(operation.action === 'fund_archive'){
      archived = operation;
      const parsed = JSON.parse(new TextDecoder().decode(new Uint8Array(operation.raw)));
      file = { id:'fund-file-1', profile_id:operation.profile_id, name:operation.name, raw:operation.raw, raw_sha256:'a'.repeat(64), received_ms:200, parsed, issues:[] };
      return { fund_file:file };
    }
    if(operation.action === 'fund_prepare')return { fund_preview:{token:'fund-preview-1',file} };
    if(operation.action === 'fund_file_match'||operation.action === 'fund_file_by_id'){
      if(operation.action==='fund_file_match'){assert.equal(operation.profile_id,profile.id);assert.deepEqual(operation.raw,file.raw)}else assert.equal(operation.file_id,file.id);
      return {fund_lookup:{complete:true,item:{account_reference:'fund-account-1',account_label:'南方基金账户',account_legacy_unverified:false,file,receipt:confirmed?{file_id:file.id,confirmed_ms:200,report:{result:{unknown:{reason:'projection_not_ready'}},input_fingerprint:'fixture'}}:null}}};
    }
    if(operation.action === 'fund_confirm'){confirmed=true;return { fund_receipt:{file_id:file.id,confirmed_ms:200,report:{result:{unknown:{reason:'projection_not_ready'}},input_fingerprint:'fixture'}} }};
    throw Error(`unexpected ${operation.action}`);
  };
  try {
    await act(async () => root.render(h(FundPanel,{readonly:false,request})));
    await input(container.querySelector('[aria-label="本地基金账户"]'),'fund-account-1');
    await input(container.querySelector('[aria-label="抄录基金标识"]'),'SYN001');
    await input(container.querySelector('[aria-label="抄录基金份额"]'),'10');
    await input(container.querySelector('[aria-label="抄录基金净值"]'),'2');
    await input(container.querySelector('[aria-label="抄录份额截止"]'),'2026-09-20');
    await input(container.querySelector('[aria-label="抄录净值日期"]'),'2026-09-19');
    await input(container.querySelector('[aria-label="抄录披露日期"]'),'2026-09-21');
    await input(container.querySelector('[aria-label="抄录净值状态"]'),'confirmed');
    await input(container.querySelector('[aria-label="抄录原件来源"]'),'南方基金9月对账单第2页');
    const manual = container.querySelector('[aria-label="手工抄录基金对账单"]');
    await act(async () => { const checks=manual.querySelectorAll('input[type="checkbox"]');checks[checks.length-2].click();checks[checks.length-1].click(); });
    await click(manual,'归档并预览手工抄录');
    assert.equal(archived.profile_id,'fund-profile-1');
    const wire = JSON.parse(new TextDecoder().decode(new Uint8Array(archived.raw)));
    assert.equal(wire.version,2);
    assert.equal(wire.source_method,'manual_transcription');
    assert.equal(wire.as_of_ms,Date.UTC(2026,8,20));
    assert.equal(wire.nav_date_ms,Date.UTC(2026,8,19));
    assert.equal(wire.disclosure_date_ms,Date.UTC(2026,8,21));
    assert.equal(wire.source,'本人抄录：南方基金9月对账单第2页');
    assert.deepEqual(calls.slice(-4),['fund_archive','fund_view','fund_file_match','fund_prepare']);
    assert.equal(calls.filter(action=>action==='fund_archive').length,1);
    assert.equal(confirmed,false,'archiving and previewing must not confirm the statement');
    assert.match(container.querySelector('[aria-label="基金声明确认预览"]').textContent,/本人抄录，原对账单未归档/);
    await act(async () => container.querySelector('[aria-label="基金声明确认预览"] input[type="checkbox"]').click());
    await click(container,'明确确认基金声明');
    assert.equal(confirmed,true);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('home identifies exact account source gaps and routes to existing verification workflows', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const opened = [];
  const request = async operation => {
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [{ id: 'account-1', currency: 'USD' }], groups: [], scopes: [] } };
    if (operation.action !== 'summary_read') throw Error(`unexpected ${operation.action}`);
    const summary = { query: operation.query, fingerprint: 'exact-summary', total: null, status: 'partial_unknown', rows: [{
      account: 'account-1', label: '原币账户', currency: 'USD', cash: '100', holdings: null,
      converted_cash: null, converted_holdings: null, issues: ['market_quote_missing'],
    }] };
    return { summary, net_worth: { currency: 'USD', at_ms: operation.query.at_ms, known_ms: operation.query.at_ms,
      asset_fingerprint: 'exact-summary', asset_total: null, liability_total: null, net_assets: null, status: 'unknown',
      rows: [{ account: 'account-1', label: '原币账户', currency: 'USD', outstanding_principal: null,
        accrued_interest: null, liability_balance: null, converted_liability: null,
        history_event_id: null, liability_event_ids: [], issue: 'liability_history_missing' }],
    } };
  };
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, { accounts: [{ id: 'account-1', currency: 'USD' }],
      readonly: false, request, revision: 0, autoRead: true, home: true,
      onOpenAccount: id => opened.push(['account', id]), onOpenMarket: id => opened.push(['market', id]),
      onOpenPortfolio: id => opened.push(['portfolio', id]),
    })));
    const quality = container.querySelector('[aria-label="首页数据质量"]');
    assert.match(quality.textContent, /原币账户.*持仓估值缺少可核对结果.*负债.*liability_history_missing/);
    const original = JSON.parse(container.querySelector('[aria-label="当前资产报表"] pre').textContent);
    assert.deepEqual(original.rows[0].issues, ['market_quote_missing']);
    await click(quality, '核对原币账户行情证据');
    await click(quality, '核对原币账户组合与负债');
    assert.deepEqual(opened, [['market', 'account-1'], ['portfolio', 'account-1']]);
    assert.match(container.querySelector('[aria-label="首页资产汇总"]').textContent, /范围净资产估算 未知/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('home keeps a missing account liability row visible as an unresolved source', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const request = async operation => {
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [{ id: 'account-1', currency: 'USD' }], groups: [], scopes: [] } };
    if (operation.action === 'summary_read') return {
      summary: { query: operation.query, fingerprint: 'same-source', total: '100', status: 'complete_estimate', rows: [{
        account: 'account-1', label: '原币账户', currency: 'USD', cash: '100', holdings: '0',
        converted_cash: null, converted_holdings: null, issues: [],
      }] },
      net_worth: { currency: 'USD', at_ms: operation.query.at_ms, known_ms: operation.query.at_ms,
        asset_fingerprint: 'same-source', asset_total: '100', liability_total: null, net_assets: null,
        status: 'unknown', rows: [] },
    };
    throw Error(`unexpected ${operation.action}`);
  };
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, { accounts: [{ id: 'account-1', currency: 'USD' }],
      readonly: false, request, revision: 0, autoRead: true, home: true })));
    assert.match(container.querySelector('[aria-label="首页数据质量"]').textContent, /原币账户.*缺少该账户负债行/);
    assert.match(container.querySelector('[aria-label="首页资产汇总"]').textContent, /范围净资产估算 未知/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('home shows included fund valuation gaps and routes to fund and scope review', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const opened = [];
  const group = { id: 'fund-group', account: 'fund-account', catalog: 'catalog', fund: 'fund', label: '基金持仓', fund_code: '000001', anchor: 'anchor', explicit_account: true };
  const scope = { id: 'scope-1', owner: 'identity', label: '本人基金范围', cash_accounts: ['cash-account'], groups: [group], reason: '本人核对', confirmed_ms: 1 };
  const request = async operation => {
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [{ id: 'cash-account', currency: 'USD' }], groups: [{ group, sources: ['source-1'] }], scopes: [scope] } };
    if (operation.action === 'summary_read') return { summary: { query: operation.query, fingerprint: 'fund-source', total: null, status: 'partial_unknown', rows: [],
      fund_portfolio: { scope, excluded_cash: [], excluded_groups: [], nav_max_age_ms: 604800000, rows: [{ group, sources: ['source-1'], currency: 'CNY', confirmed_shares: '10', value: null,
        nav: { state: 'unknown', reason: 'missing_nav' }, converted: null, issues: [{ code: 'missing_nav', order: null, known_amount: null }] }] } } };
    if (operation.action === 'portfolio_return_history') return { portfolio_return_history: [] };
    throw Error(`unexpected ${operation.action}`);
  };
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, { accounts: [{ id: 'cash-account', currency: 'USD' }],
      readonly: false, request, revision: 0, autoRead: true, home: true,
      onOpenFunds: () => opened.push('funds'), onOpenPortfolio: () => opened.push('portfolio') })));
    const quality = container.querySelector('[aria-label="首页数据质量"]');
    assert.match(quality.textContent, /基金：基金持仓.*缺少有效净值/);
    await click(quality, '前往资产中的基金核对来源');
    await click(quality, '核对当前基金组合范围');
    assert.deepEqual(opened, ['funds', 'portfolio']);
    assert.match(container.querySelector('[aria-label="首页资产汇总"]').textContent, /范围净资产估算 未知/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('saved report currency refreshes current summary while a single manual choice stays local', async () => {
  const calls = [];
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [{ id: 'account-hkd', currency: 'HKD' }], groups: [], scopes: [] } };
    if (operation.action === 'summary_read') return { summary: { query: operation.query, fingerprint: 'currency-pref', total: null, status: 'partial_unknown', rows: [] } };
    return {};
  };
  const base = { readonly: false, request, revision: 0, autoRead: true, home: true, accounts: [{ id: 'account-hkd', currency: 'HKD' }] };
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, { ...base, reportCurrency: 'CNY' })));
    assert.equal(calls.findLast(call => call.action === 'summary_read')?.query.currency, 'CNY');
    await act(async () => root.render(h(CurrencySummaryPanel, { ...base, reportCurrency: 'USD' })));
    assert.equal(calls.findLast(call => call.action === 'summary_read')?.query.currency, 'USD');
    assert.equal(container.querySelector('[aria-label="报告币"]').value, 'USD');
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('current FX summary exposes the exact authorized source without showing archived raw JSON', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const summary = query => ({ query, fingerprint: 'fx-source', total: '12.5', status: 'complete_estimate', rows: [{
    account: 'hkd-account', label: '港币账户', currency: 'HKD', cash: '100', holdings: '0', issues: [],
    converted_cash: { amount: '12.5', rate: '0.125', status: 'direct', observation_ids: ['fx-1'], context_ids: ['ctx-1'], issue: null },
    converted_holdings: { amount: '0', rate: '0.125', status: 'direct', observation_ids: ['fx-1'], context_ids: ['ctx-1'], issue: null },
  }] });
  const request = async operation => operation.action === 'summary_scope_view'
    ? { summary_scope_inventory: { cash: [{ id: 'hkd-account', currency: 'HKD' }], groups: [], scopes: [] } }
    : { summary: summary(operation.query), summary_fx_sources: [{ observation_id: 'fx-1', context_id: 'ctx-1', base: 'HKD', quote: 'USD', rate: '0.125', effective_ms: 1000, recorded_ms: 2000, source: 'local fixture', status: 'official_local_declaration', market_date: '1970-01-01', timezone: 'UTC', session: 'trading', raw_sha256: 'a'.repeat(64), local_use_declared: true, reason: 'isolated test' }] };
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, { accounts: [{ id: 'hkd-account', currency: 'HKD' }], readonly: false, request, revision: 0, autoRead: true })));
    const current = container.querySelector('[aria-label="本次换算的FX原始来源"]');
    assert.match(current.textContent, /HKD → USD · local fixture.*汇率0\.125/);
    assert.match(current.textContent, /本地授权已声明.*归档理由isolated test.*原始文件 SHA-256a{64}/);
    assert.match(current.textContent, /不代表外部机构已核验/);
    assert.doesNotMatch(current.textContent, /"base"/);
    await act(async () => root.render(h(CurrencySummaryPanel, { accounts: [{ id: 'hkd-account', currency: 'HKD' }], readonly: false, request, revision: 1, autoRead: false })));
    assert.equal(container.querySelector('[aria-label="本次换算的FX原始来源"]'), null);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('settings saves current identity report currency and keeps old preference on failure', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  let preferences = { revision: 0, feature_review: {}, report_currency: null };
  let fail = false;
  const onSavePreferences = async value => {
    if (fail) throw new Error('隔离写入失败');
    preferences = { ...value, revision: value.revision + 1 };
    return preferences;
  };
  const render = async () => act(async () => root.render(h(InvestmentWorkspace, { ...props, ledger: () => null, preferences, onSavePreferences })));
  try {
    await render(); await click(container, '设置');
    await input(container.querySelector('[aria-label="默认报告币"]'), 'CNY');
    await click(container, '保存报告币偏好'); await render();
    assert.equal(preferences.report_currency, 'CNY');
    assert.equal(container.querySelector('[aria-label="默认报告币"]').value, 'CNY');
    fail = true;
    await input(container.querySelector('[aria-label="默认报告币"]'), 'USD');
    await click(container, '保存报告币偏好');
    assert.equal(preferences.report_currency, 'CNY');
    assert.match(container.querySelector('[aria-label="工作区与报表口径"] [role="alert"]')?.textContent ?? '', /隔离写入失败.*重读/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('settings report currency keeps the chosen draft when a save receipt is wrong or stale', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const preferences = { revision: 4, feature_review: {}, report_currency: null };
  let receipt = { ...preferences, revision: 5, report_currency: 'USD' };
  const onSavePreferences = async () => receipt;
  try {
    await act(async () => root.render(h(InvestmentWorkspace, { ...props, ledger: () => null, preferences, onSavePreferences })));
    await click(container, '设置');
    await input(container.querySelector('[aria-label="默认报告币"]'), 'CNY');
    await click(container, '保存报告币偏好');
    const card = container.querySelector('[aria-label="工作区与报表口径"]');
    assert.equal(container.querySelector('[aria-label="默认报告币"]').value, 'CNY');
    assert.match(card.querySelector('[role="alert"]')?.textContent ?? '', /回执.*不一致|未确认/);
    assert.doesNotMatch(card.querySelector('[role="status"]')?.textContent ?? '', /已保存/);

    receipt = { ...preferences, revision: 4, report_currency: 'CNY' };
    await click(container, '保存报告币偏好');
    assert.equal(container.querySelector('[aria-label="默认报告币"]').value, 'CNY');
    assert.match(card.querySelector('[role="alert"]')?.textContent ?? '', /回执.*不一致|未确认/);
    assert.doesNotMatch(card.querySelector('[role="status"]')?.textContent ?? '', /已保存/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('a late account inventory refreshes the home summary in its real currency', async () => {
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [], groups: [], scopes: [] } };
    if (operation.action === 'summary_read') return { summary: {
      query: operation.query, fingerprint: 'account-inventory', total: null, status: 'partial_unknown', rows: [],
    } };
    return {};
  };
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  const props = { readonly: false, request, revision: 0, autoRead: true, home: true };
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, { ...props, accounts: [] })));
    assert.equal(calls.some(call => call.action === 'summary_read'), false, 'empty vault must not request a misleading asset total');
    assert.match(container.querySelector('[aria-label="首页资产汇总"]').textContent, /尚未建立账户或确认组合范围/);
    await act(async () => root.render(h(CurrencySummaryPanel, { ...props, accounts: [{ currency: 'HKD' }] })));
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.currency, 'HKD', 'late account facts must supersede the empty-vault default');
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('a portfolio row with unknown holdings opens market evidence for that exact account', async () => {
  const opened = [];
  const account = { id: 'market-account', label: '证券账户', currency: 'USD' };
  const request = async operation => {
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if (operation.action === 'summary_read') return { summary: {
      query: operation.query, fingerprint: 'missing-market-evidence', total: null,
      status: 'partial_unknown', rows: [{ ...account, account: account.id, cash: '799', holdings: null,
        converted_cash: null, converted_holdings: null, issues: ['market_quote_missing'] }],
    } };
    return {};
  };
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, {
      accounts: [account], readonly: false, request, revision: 0, autoRead: true,
      onOpenMarket: id => opened.push(id),
    })));
    assert.match(container.querySelector('[aria-label="当前跨币汇总"]').textContent, /账本范围估算总值：未知 USD/);
    await click(container, '核对证券账户行情证据');
    assert.deepEqual(opened, [account.id]);
    await act(async () => root.render(h(CurrencySummaryPanel, {
      accounts: [account], readonly: false, request, revision: 1, autoRead: false,
      onOpenMarket: id => opened.push(id),
    })));
    assert.equal(container.querySelector('button[aria-label="核对证券账户行情证据"]'), null,
      'a stale report must not offer a current-source shortcut');
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('local market evidence pre-fills its effective date and offset for the explicitly selected listing', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const effective = Date.parse('2026-09-27T04:01:00Z');
  const securities = [
    { listing:'ny-listing', symbol:'AAPL', currency:'USD', venue:'XNAS', timezone:'America/New_York' },
    { listing:'cn-listing', symbol:'SYN', currency:'USD', venue:'XSYN', timezone:'Asia/Shanghai' },
  ];
  try {
    await act(async () => root.render(h(TerminalPanel, {
      accounts:[{id:'account',label:'账户',currency:'USD'}], securities, readonly:false,
      request:async () => ({}), accountId:'account', accountBusy:false,
      onSelectAccount:() => {}, revision:0,
    })));
    const fileInput = host.querySelector('input[aria-label="本地行情JSON"]');
    const fixture = new window.File([JSON.stringify({kind:'quote',effective_ms:effective,price:'120',status:'derived_estimate',interval:'tick'})], 'quote.json', {type:'application/json'});
    Object.defineProperty(fileInput, 'files', {configurable:true, value:[fixture]});
    await act(async () => fileInput.dispatchEvent(new window.Event('change', {bubbles:true})));
    assert.equal(host.querySelector('input[aria-label="行情市场日期"]').value, '', 'a file alone must not silently choose the first unrelated listing');
    await input(host.querySelector('select[aria-label="行情证券"]'), 'ny-listing');
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(host.querySelector('input[aria-label="行情市场日期"]').value, '2026-09-27');
    assert.equal(host.querySelector('input[aria-label="终端UTC偏移"]').value, '-240');
    assert.equal(host.querySelector('input[aria-label="行情覆盖起始"]').value, String(effective));
    assert.equal(host.querySelector('input[aria-label="行情覆盖结束"]').value, String(effective));
    await input(host.querySelector('select[aria-label="行情证券"]'), 'cn-listing');
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(host.querySelector('input[aria-label="行情市场日期"]').value, '2026-09-27');
    assert.equal(host.querySelector('input[aria-label="终端UTC偏移"]').value, '480');
    const broken = new window.File(['{invalid'], 'broken.json', {type:'application/json'});
    Object.defineProperty(fileInput, 'files', {configurable:true, value:[broken]});
    await act(async () => fileInput.dispatchEvent(new window.Event('change', {bubbles:true})));
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(host.querySelector('input[aria-label="行情市场日期"]').value, '', 'new invalid evidence cannot inherit metadata from the previous file');
    assert.equal(host.querySelector('input[aria-label="行情覆盖起始"]').value, '');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('choosing a confirmed portfolio scope reads that exact scope without an extra manual refresh', async () => {
  const calls = [];
  const scopes = [
    { id: 'scope-a', label: '现金与基金 A', cash_accounts: [], groups: [], reason: 'fixture', confirmed_ms: 1 },
    { id: 'scope-b', label: '现金与基金 B', cash_accounts: [], groups: [], reason: 'fixture', confirmed_ms: 2 },
  ];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [], groups: [], scopes } };
    if (operation.action === 'summary_read') return { summary: {
      query: operation.query, fingerprint: operation.query.fund_scope?.id ?? 'all-cash',
      total: operation.query.fund_scope?.id === 'scope-b' ? '200' : '100',
      status: 'complete_estimate', rows: [],
    } };
    return {};
  };
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, {
      accounts: [], readonly: false, request, revision: 0, autoRead: true,
    })));
    assert.equal(calls.some(call => call.action === 'summary_read'), false, 'multiple fund scopes without a ledger account need an explicit choice');
    await input(container.querySelector('select[aria-label="已确认统计范围"]'), 'scope-b');
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope?.id, 'scope-b');
    assert.match(container.querySelector('[aria-label="身份多币种汇总"]').textContent, /200 USD/);
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('one confirmed scope becomes the automatic home scope without a duplicate summary read', async () => {
  const reads = [];
  const scope = { id: 'only-scope', label: '本人范围', cash_accounts: [], groups: [], reason: 'fixture', confirmed_ms: 1 };
  const request = async operation => {
    if (operation.action === 'summary_scope_view') return { summary_scope_inventory: { cash: [], groups: [], scopes: [scope] } };
    if (operation.action === 'summary_read') {
      reads.push(operation.query.fund_scope?.id ?? 'unscoped');
      return { summary: { query: operation.query, fingerprint: 'only-scope', total: '120', status: 'complete_estimate', rows: [] } };
    }
    return {};
  };
  const container = window.document.createElement('div');
  window.document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(CurrencySummaryPanel, {
      accounts: [], readonly: false, request, revision: 0, autoRead: true, home: true,
    })));
    assert.deepEqual(reads, ['only-scope']);
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('an explicit all-account choice is not replaced by the only saved portfolio scope', async () => {
  const reads = [];
  const scope = { id:'older-usd-scope', label:'旧范围', cash_accounts:['usd-account'], groups:[], reason:'fixture', confirmed_ms:1 };
  const accounts = [{id:'usd-account',currency:'USD'}, {id:'hkd-account',currency:'HKD'}];
  const request = async operation => {
    if (operation.action === 'summary_scope_view') return {summary_scope_inventory:{cash:accounts,groups:[],scopes:[scope]}};
    if (operation.action === 'summary_read') {
      reads.push(operation.query.fund_scope?.id ?? 'all-accounts');
      return {summary:{query:operation.query,fingerprint:`read-${reads.length}`,total:null,status:'partial_unknown',rows:[]}};
    }
    return {};
  };
  const host=document.createElement('div');document.body.append(host);
  const root=createRoot(host);
  try {
    await act(async()=>root.render(h(CurrencySummaryPanel,{accounts,readonly:false,request,revision:0,autoRead:true})));
    assert.equal(reads.at(-1),'older-usd-scope');
    await input(host.querySelector('select[aria-label="已确认统计范围"]'),'');
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,0))});
    assert.equal(host.querySelector('select[aria-label="已确认统计范围"]').value,'');
    assert.equal(reads.at(-1),'all-accounts');
  } finally {await act(async()=>root.unmount());host.remove()}
});

// Synthetic native account previews bind the allocated account to the token and exact submitted fields.
function accountPreview(request, token) {
  const { kind: _kind, ...fields } = request.input;
  const result = { ...snapshot, account: { ...fields, id: token, currency: request.currency } };
  return { token, input: request.input, result };
}

test('account opening is previewed and confirmed before appearing in the ledger and after reopen', async () => {
  let prepared;
  let committed = false;
  const calls = [];
  const transport = async request => {
    calls.push(request);
    if (request.action === 'open') return response(committed ? [prepared.result.account] : []);
    if (request.action === 'preview') {
      assert.equal(request.input.kind, 'account');
      assert.equal(request.input.opening, account.opening);
      prepared = accountPreview(request, 'account-token');
      return { ...response(), preview: prepared };
    }
    if (request.action === 'confirm') {
      assert.equal(request.token, 'account-token');
      committed = true;
      return { ...response([prepared.result.account]), snapshot: prepared.result, receipt: { token: request.token, committed: true } };
    }
    if (request.action === 'read') return { ...response([prepared.result.account]), snapshot: prepared.result };
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '投资终端');
    await click(app.container, '新建账户');
    const labels = [...app.container.querySelectorAll('label')];
    await input(labels.find(label => label.textContent === '账户名称')?.querySelector('input'), account.label);
    await input(labels.find(label => label.textContent.startsWith('明确期初现金'))?.querySelector('input'), account.opening);
    await input(labels.find(label => label.textContent.startsWith('来源依据'))?.querySelector('input'), '隔离期初依据');
    await click(app.container, '生成预览');
    assert.match(app.container.querySelector('[aria-label="确认预览"]')?.textContent ?? '', /尚未写入/);
    assert.equal(calls.some(call => call.action === 'confirm'), false);
    await act(async () => app.container.querySelector('[aria-label="确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认写入');
    assert.ok(app.container.querySelector('[aria-label="当前账本"]').textContent.includes(account.opening));
    await click(app.container, '首页');
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('select[aria-label="终端账户"]').value, prepared.result.account.id, 'newly confirmed account is the same terminal account');
  } finally { await app.close(); }
  const reopened = await mount(transport);
  try {
    await click(reopened.container, '投资终端');
    assert.ok(reopened.container.querySelector('[aria-label="当前账本"]').textContent.includes(account.opening));
    assert.equal(calls.filter(call => call.action === 'confirm').length, 1);
  } finally { await reopened.close(); }
});

test('reading an account confirmation ignores another token recent receipt', async () => {
  let prepared;
  const other = { ...account, id: 'other-account', label: '另一账户', opening: '999.00' };
  const otherSnapshot = { ...snapshot, account: other, view: { ...snapshot.view, cash: '999.00', cash_fact_balance: '999.00' } };
  let wrongReceipt = true;
  const transport = async request => {
    if (request.action === 'open') return response();
    if (request.action === 'preview') { prepared = accountPreview(request, 'account-token'); return { ...response(), preview: prepared }; }
    if (request.action === 'confirm') {
      assert.equal(request.token, 'account-token');
      return { ...response([prepared.result.account]), snapshot: prepared.result, receipt: { token: request.token, committed: true } };
    }
    if (request.action === 'receipt') return wrongReceipt
      ? { ...response([account, other]), snapshot: otherSnapshot, receipt: { token: 'other-token', committed: true } }
      : { ...response([prepared.result.account]), snapshot: prepared.result, receipt: { token: 'account-token', committed: true } };
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '投资终端');
    await click(app.container, '新建账户');
    const labels = [...app.container.querySelectorAll('label')];
    await input(labels.find(label => label.textContent === '账户名称')?.querySelector('input'), account.label);
    await input(labels.find(label => label.textContent.startsWith('明确期初现金'))?.querySelector('input'), account.opening);
    await input(labels.find(label => label.textContent.startsWith('来源依据'))?.querySelector('input'), '隔离期初依据');
    await click(app.container, '生成预览');
    await act(async () => app.container.querySelector('[aria-label="确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认写入');
    await click(app.container, '读取上次确认回执');
    assert.match(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /150\.25/);
    assert.doesNotMatch(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /另一账户/);
    assert.doesNotMatch(app.container.textContent, /已读取原回执与账本/);
    assert.match(app.container.textContent, /回执.*不属于|令牌.*不一致/);
    wrongReceipt = false;
    await click(app.container, '读取上次确认回执');
    assert.match(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /150\.25/);
    assert.doesNotMatch(app.container.textContent, /回执.*不属于|令牌.*不一致/);
  } finally { await app.close(); }
});

test('account confirmation rejects another token receipt and keeps the same-token retry', async () => {
  let prepared;
  const other = { ...account, id: 'other-account', label: '另一账户', opening: '999.00' };
  const otherSnapshot = { ...snapshot, account: other, view: { ...snapshot.view, cash: '999.00', cash_fact_balance: '999.00' } };
  let wrongReceipt = true;
  let confirms = 0;
  const transport = async request => {
    if (request.action === 'open') return response();
    if (request.action === 'preview') { prepared = accountPreview(request, 'account-token'); return { ...response(), preview: prepared }; }
    if (request.action === 'confirm') {
      confirms++;
      assert.equal(request.token, 'account-token');
      return wrongReceipt
        ? { ...response([account, other]), snapshot: otherSnapshot, receipt: { token: 'other-token', committed: true } }
        : { ...response([prepared.result.account]), snapshot: prepared.result, receipt: { token: request.token, committed: true } };
    }
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '投资终端');
    await click(app.container, '新建账户');
    const labels = [...app.container.querySelectorAll('label')];
    await input(labels.find(label => label.textContent === '账户名称')?.querySelector('input'), account.label);
    await input(labels.find(label => label.textContent.startsWith('明确期初现金'))?.querySelector('input'), account.opening);
    await input(labels.find(label => label.textContent.startsWith('来源依据'))?.querySelector('input'), '隔离期初依据');
    await click(app.container, '生成预览');
    await act(async () => app.container.querySelector('[aria-label="确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认写入');
    assert.doesNotMatch(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /另一账户|999\.00/);
    assert.match(app.container.textContent, /回执.*令牌|令牌.*不一致/);
    assert.doesNotMatch(app.container.textContent, /已确认并持久化/);
    assert.ok(app.container.querySelector('[aria-label="确认预览"]'), 'keep the preview for the same-token retry');
    wrongReceipt = false;
    await click(app.container, '确认写入');
    assert.equal(confirms, 2);
    assert.match(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /150\.25/);
    assert.equal(app.container.querySelector('[aria-label="确认预览"]'), null, 'matching receipt clears the pending confirmation');
  } finally { await app.close(); }
});

test('reading one account refuses another account snapshot and retries the selected account', async () => {
  const other = { ...account, id: 'other-account', label: '另一账户', opening: '999.00' };
  const otherSnapshot = { ...snapshot, account: other, view: { ...snapshot.view, cash: '999.00', cash_fact_balance: '999.00' } };
  let wrongRead = true;
  const transport = async request => {
    const base = response([account, other]);
    if (request.action === 'read') return { ...base, snapshot: wrongRead ? otherSnapshot : snapshot };
    return portfolioRead(request, base) ?? base;
  };
  const app = await mount(transport);
  try {
    await click(app.container, '投资终端');
    const selector = app.container.querySelector('select[aria-label="当前账户"]');
    await input(selector, account.id);
    assert.equal(selector.value, account.id);
    assert.doesNotMatch(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /另一账户|999\.00/);
    assert.match(app.container.textContent, /账户账本.*不一致|账户.*回包.*不一致/);
    wrongRead = false;
    await click(app.container, '刷新账本');
    assert.equal(selector.value, account.id);
    assert.match(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /150\.25/);
    assert.doesNotMatch(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /另一账户|999\.00/);
  } finally { await app.close(); }
});

test('rapid duplicate confirmation submits one financial write while the first response is pending', async () => {
  let prepared;
  let confirmCalls = 0;
  let finishConfirm;
  const transport = async request => {
    if (request.action === 'open') return response();
    if (request.action === 'preview') { prepared = accountPreview(request, 'single-write'); return { ...response(), preview: prepared }; }
    if (request.action === 'confirm') {
      confirmCalls++;
      return new Promise(resolve => { finishConfirm = () => resolve({ ...response([prepared.result.account]), snapshot: prepared.result, receipt: { token: request.token, committed: true } }); });
    }
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '投资终端');
    await click(app.container, '新建账户');
    const labels = [...app.container.querySelectorAll('label')];
    await input(labels.find(label => label.textContent === '账户名称')?.querySelector('input'), account.label);
    await input(labels.find(label => label.textContent.startsWith('明确期初现金'))?.querySelector('input'), account.opening);
    await input(labels.find(label => label.textContent.startsWith('来源依据'))?.querySelector('input'), '隔离期初依据');
    await click(app.container, '生成预览');
    await act(async () => app.container.querySelector('[aria-label="确认预览"] input[type="checkbox"]').click());
    await act(async () => {
      const confirm = button(app.container, '确认写入');
      confirm.click();
      confirm.click();
    });
    assert.equal(confirmCalls, 1, 'a second click before React rerenders must not submit another write');
    await act(async () => finishConfirm());
  } finally { await app.close(); }
});

test('canonical timestamped CSV can be selected without irrelevant Flex policy fields', async () => {
  const app = await mount(async () => response());
  try {
    await click(app.container, '投资终端');
    const file = app.container.querySelector('input[aria-label="选择 CSV 文件"]');
    assert.equal(file.disabled, true);
    await input(app.container.querySelector('select[aria-label="报表成交日期格式"]'), 'rfc3339');
    assert.equal(file.disabled, false);
    assert.equal(app.container.querySelector('select[aria-label="Flex 佣金符号"]'), null);
    await input(app.container.querySelector('select[aria-label="报表成交日期格式"]'), '%Y%m%d;%H%M%S');
    assert.equal(file.disabled, true, 'Flex still requires an explicit timezone, fee sign, and settlement clock');
  } finally { await app.close(); }
});

test('a single account opens its exact ledger snapshot and survives module navigation', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    if (request.action === 'open') return response([account]);
    const background = portfolioRead(request, response([account]));
    if (background) return background;
    assert.deepEqual(request, { action: 'read', account: account.id });
    return { ...response([account]), snapshot };
  });
  try {
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id);
    const live = app.container.querySelector('[aria-label="当前账本"]');
    assert.ok(live.textContent.includes('150.25'));
    assert.ok(live.textContent.includes('USD'));
    assert.ok(!live.textContent.includes('1,268,350'));
    await click(app.container, '公司研究');
    await click(app.container, '首页');
    await click(app.container, '投资终端');
    assert.match(app.container.querySelector('[aria-label="当前账本"]')?.textContent ?? '', /150\.25/);
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id);
    assert.equal(calls.filter(call => call.action === 'open').length, 1);
    assert.equal(calls.filter(call => call.action === 'read').length, 1, 'navigation should not duplicate an account ledger read');
  } finally { await app.close(); }
});

test('multiple accounts require an explicit selection rather than guessing which balance to show', async () => {
  const calls = [];
  const other = { ...account, id: 'second-account', label: '另一账户' };
  const app = await mount(async request => {
    calls.push(request);
    const background = portfolioRead(request, response([account, other]));
    if (background) return request.action === 'summary_read' ? { ...background, net_worth: {
      currency: 'USD', at_ms: request.query.at_ms, known_ms: request.query.at_ms,
      asset_fingerprint: 'background-fixture', asset_total: null, liability_total: null, net_assets: null,
      status: 'partial_unknown', rows: [account, other].map(item => ({ account: item.id,
        label: item.label, currency: item.currency, outstanding_principal: null, accrued_interest: null,
        liability_balance: null, converted_liability: null, history_event_id: null,
        liability_event_ids: [], issue: 'liability_history_missing' })) } } : background;
    return request.action === 'read' ? { ...response([account, other]), snapshot: { ...snapshot, account: request.account === other.id ? other : account } } : response([account, other]);
  });
  try {
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, '');
    assert.equal(app.container.querySelector('[aria-label="当前账本"]'), null);
    assert.ok(app.container.querySelector('[aria-label="真实账户概览"]').textContent.includes('尚未选择账户'));
    assert.equal(calls.some(call => call.action === 'read'), false, 'no account ledger is guessed before explicit selection');
    await click(app.container, '隔离账户 · USD');
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id);
    assert.ok(app.container.querySelector('[aria-label="当前账本"]').textContent.includes('150.25'));
    assert.deepEqual(calls.find(call => call.action === 'read'), { action: 'read', account: account.id });
    await openPortfolioSources(app.container);
    await click(app.container, '查看另一账户负债事实与现金核对');
    assert.equal(button(app.container, '资产').getAttribute('aria-current'), 'page');
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, other.id);
  } finally { await app.close(); }
});

test('investment terminal shares the explicit ledger account choice across home and holdings', async () => {
  const hkd = { ...account, id: 'hkd-account', label: '港币账户', currency: 'HKD' };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account, hkd]);
    const background = portfolioRead(request, base);
    if (background) return background;
    if (request.action === 'read') return { ...base, snapshot: { ...snapshot, account: request.account === hkd.id ? hkd : account } };
    if (request.action === 'terminal') return { ...base, terminal: {
      ledger: { as_of_ms: 2000, trades: [], account: request.account === hkd.id ? hkd : account, view: { cash: '150.25' } },
      positions: [], capabilities: [],
    } };
    return base;
  });
  try {
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('select[aria-label="终端账户"]').value, '', 'multiple accounts require an explicit selection');
    assert.equal(button(app.container, '读取账户持仓与行情状态').disabled, true);
    await input(app.container.querySelector('select[aria-label="当前账户"]'), hkd.id);
    await click(app.container, '首页');
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('select[aria-label="终端账户"]').value, hkd.id);
    await click(app.container, '读取账户持仓与行情状态');
    assert.equal(calls.findLast(call => call.action === 'terminal').account, hkd.id);
    await input(app.container.querySelector('select[aria-label="终端账户"]'), account.id);
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id, 'terminal selection updates the ledger owner');
  } finally { await app.close(); }
});

test('confirmed ledger changes invalidate an old terminal valuation until reread', async () => {
  let committed = false;
  const base = response([account]);
  const app = await mount(async request => {
    const background = portfolioRead(request, base);
    if (background) return background;
    if (request.action === 'read') return { ...base, snapshot: committed ? { ...snapshot, view: { ...snapshot.view, cash: '175.25' } } : snapshot };
    if (request.action === 'terminal') return { ...base, terminal: {
      ledger: { as_of_ms: 2000, trades: [], account, view: { cash: committed ? '175.25' : '150.25' } },
      positions: [], capabilities: [],
    } };
    if (request.action === 'preview') return { ...base, preview: { token: 'cash-token', input: request.input, result: snapshot } };
    if (request.action === 'confirm') {
      committed = true;
      return { ...base, snapshot: { ...snapshot, view: { ...snapshot.view, cash: '175.25' } }, receipt: { token: request.token, committed: true } };
    }
    return base;
  });
  try {
    await click(app.container, '投资终端');
    await click(app.container, '读取账户持仓与行情状态');
    assert.match(app.container.querySelector('[aria-label="终端只读结果"]').textContent, /150\.25/);
    await input([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('现金变化'))?.querySelector('input'), '25');
    await input([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('来源依据'))?.querySelector('input'), '隔离现金依据');
    await click(app.container, '生成预览');
    await act(async () => app.container.querySelector('[aria-label="确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认写入');
    assert.equal([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('现金变化'))?.querySelector('input')?.value, '', 'confirmed amount cannot become the next account draft');
    assert.equal([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('来源依据'))?.querySelector('input')?.value, '', 'confirmed evidence cannot be reused by accident');
    assert.ok(!app.container.querySelector('[aria-label="终端只读结果"]'), 'old valuation must not remain current after a confirmed ledger change');
    await click(app.container, '读取账户持仓与行情状态');
    assert.match(app.container.querySelector('[aria-label="终端只读结果"]').textContent, /175\.25/);
  } finally { await app.close(); }
});

test('terminal quote parameters invalidate the prior estimate before reread', async () => {
  const calls = [];
  const base = response([account]);
  const app = await mount(async request => {
    calls.push(request);
    const background = portfolioRead(request, base);
    if (background) return background;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'terminal') return { ...base, terminal: {
      ledger: { as_of_ms: 2000, trades: [], account, view: { cash: '150.25' } }, positions: [], capabilities: [],
    } };
    return base;
  });
  try {
    await click(app.container, '投资终端');
    await click(app.container, '读取账户持仓与行情状态');
    assert.ok(app.container.querySelector('[aria-label="终端只读结果"]'));
    await input(app.container.querySelector('input[aria-label="终端UTC偏移"]'), '0');
    assert.ok(!app.container.querySelector('[aria-label="终端只读结果"]'), 'the previous estimate used a different market clock');
    await click(app.container, '读取账户持仓与行情状态');
    assert.equal(calls.findLast(call => call.action === 'terminal').offset, 0);
    await input(app.container.querySelector('input[aria-label="行情最长可用秒数"]'), '60');
    assert.ok(!app.container.querySelector('[aria-label="终端只读结果"]'), 'the previous estimate used a different quote-age limit');
  } finally { await app.close(); }
});

test('confirmed CSV rows update holdings and the same real snapshot returns after reopening', async () => {
  const security = { editable: true, kind: 'stock', catalog: 'fixture', instrument: 'instrument-1', listing: 'listing-1', symbol: 'AAPL', name: '隔离证券', venue: 'XNAS', currency: 'USD', timezone: 'America/New_York', from_ms: 0, revision: 1 };
  const file = { id: 'file-1', name: 'synthetic.csv', raw_sha256: 'fixture-sha', parser: 'csv-v2',
    groups: [{ id: 'group-1', source_account: 'SYNTHETIC', symbol: 'AAPL', venue: 'XNAS', currency: 'USD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const otherFile = { ...file, id: 'file-2', name: 'other-synthetic.csv', raw_sha256: 'other-fixture-sha' };
  const importedSnapshot = { ...snapshot, securities: [security],
    trades: [{ id: 'trade-1', reverses: null, instrument: security.instrument, side: 'buy', quantity: '2', execution_price: '25', fee: '0', tax: '0', trade_ms: 1000, settlement_ms: 1000, source_version: 'file-1' }],
    trade_sources: { 'trade-1': 'synthetic.csv · 来源行 2' }, trade_source_locations: { 'trade-1': { file_id: file.id, source_line: 2 } }, view: {
    ...snapshot.view, cash: '100.25', positions: [{ instrument: security.instrument, settled_quantity: '2', unsettled_quantity: '0', book_cost: '50', average_cost: '25', realized_pnl: '0' }],
  } };
  const review = { id: 'review-1', file, groups: [{ mapping: { group: 'group-1', account: account.id, listing: security.listing }, batch_id: 'batch-1', source_lines: [2], preview: { issues: [], rows: [{
    row: { id: 'candidate-1', line: 2, issues: [], value: { side: 'buy', quantity: '2', execution_price: '25', fee: '0', tax: '0', currency: 'USD', trade_ms: 1000, settlement_ms: 1000 } }, status: 'new',
  }] } }] };
  const confirmedReceipt = { file_id: file.id, review_id: review.id, commits: [{ imported: [{ id: 'trade-1', account: account.id, side: 'buy', quantity: '2' }], skipped: [] }] };
  let committed = false;
  const calls = [];
  const transport = async request => {
    calls.push(request);
    const base = { ...response([account]), securities: [security], files: [file, otherFile] };
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot: committed ? importedSnapshot : snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if (request.action === 'summary_read') {
      const cash = committed ? '100.25' : '150.25';
      return { ...base, summary: { query: request.query, fingerprint: `file-summary-${cash}`, total: committed ? null : cash,
        status: committed ? 'partial' : 'complete_estimate', rows: [{ account: account.id, label: account.label, currency: 'USD', cash,
          holdings: committed ? null : '0', converted_cash: { amount: cash, rate: '1', status: 'same_currency', observation_ids: [], context_ids: [], issue: null },
          converted_holdings: committed ? null : { amount: '0', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [], issue: null },
          issues: committed ? ['instrument-1: quote_missing'] : [] }] } };
    }
    if (request.action === 'file_prepare') {
      assert.deepEqual(request.mappings, [{ group: 'group-1', account: account.id, listing: security.listing }]);
      return { ...base, file_review: review };
    }
    if (request.action === 'file_confirm') {
      assert.deepEqual(request.decisions, [{ batch_id: 'batch-1', decisions: [{ candidate_id: 'candidate-1', choice: 'import', reason: '已核对隔离样本' }] }]);
      committed = true;
      return { ...base, snapshot: importedSnapshot, file_receipt: confirmedReceipt };
    }
    if (request.action === 'file_receipt') return { ...base, file_receipt: committed ? confirmedReceipt : null };
    if (request.action === 'reconcile_file') {
      assert.equal(request.file_id, file.id);
      assert.equal(request.account, account.id);
      assert.equal(request.stated, null, 'missing source cash must remain unknown, never guessed as zero');
      return { ...base, snapshot: importedSnapshot, cash_check: { file_id: file.id, account: request.account, currency: 'USD', source: '来源未提供账户级现金余额', raw_sha256: file.raw_sha256, cutoff_ms: 2000, status: { status: 'unknown', reason: 'source_closing_cash_missing_or_ambiguous' } } };
    }
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await input(app.container.querySelector('select[aria-label="账户映射 AAPL"]'), account.id);
    await input(app.container.querySelector('select[aria-label="证券映射 AAPL"]'), security.listing);
    await click(app.container, '生成整文件预览');
    await input(app.container.querySelector('input[aria-label="文件审阅理由"]'), '已核对隔离样本');
    await act(async () => app.container.querySelector('[aria-label="文件确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认整文件写入');
    assert.ok(app.container.querySelector('[aria-label="已导入成交明细"] button'), app.container.querySelector('[aria-label="已导入成交明细"]')?.outerHTML);
    await act(async () => app.container.querySelector('[aria-label="已导入成交明细"] button').click());
    assert.match(app.container.querySelector('[aria-label="原成交来源 trade-1"]')?.textContent ?? '', /synthetic\.csv · 来源行 2/);
    assert.ok(app.container.querySelector('[aria-label="原成交来源 trade-1"] button')?.textContent.includes('查看原始来源第 2 行'));
    await click(app.container, '读取资产估算');
    await click(app.container, '更多');
    await click(app.container, '身份多币种汇总与历史审阅');
    const scopeDraft = app.container.querySelector('[aria-label="统计范围映射"]');
    assert.match(scopeDraft?.textContent ?? '', /来自本次文件确认回执的账户/);
    assert.equal(scopeDraft?.querySelector(`input[aria-label="范围现金 ${account.id}"]`)?.checked, true,
      'the confirmed account should be suggested in the unsaved scope draft');
    assert.equal(calls.some(call => call.action === 'summary_scope_finish'), false,
      'navigation must not save a portfolio scope without the user review');
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="对账账户"]'), account.id);
    await click(app.container, '核对来源现金');
    assert.ok(app.container.textContent.includes('source_closing_cash_missing_or_ambiguous'));
    await input([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('补充来源现金余额'))?.querySelector('input'), '100.25');
    assert.equal(app.container.textContent.includes('source_closing_cash_missing_or_ambiguous'), false, 'editing source facts must clear the previous reconciliation result');
    assert.equal(button(app.container, '核对来源现金').disabled, true, 'a stated source balance needs its cutoff and evidence');
    await input([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('补充余额截止时点'))?.querySelector('input'), '2026-09-25T12:00');
    assert.equal(button(app.container, '核对来源现金').disabled, true);
    await input([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('补充余额来源依据'))?.querySelector('input'), '隔离来源余额凭证');
    assert.equal(button(app.container, '核对来源现金').disabled, false);
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), otherFile.id);
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, file.id, 'unfinished source balance remains attached to its original file');
    await click(app.container, '丢弃草稿并切换来源');
    assert.equal([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('补充来源现金余额'))?.querySelector('input').value, '', 'source balance must not carry to another file');
    assert.equal([...app.container.querySelectorAll('label')].find(label => label.textContent.startsWith('补充余额来源依据'))?.querySelector('input').value, '', 'source evidence must not carry to another file');
    assert.equal(app.container.querySelector('select[aria-label="对账账户"]').value, '', 'account selection must be explicit for the next file');
    await click(app.container, '首页');
    await click(app.container, '投资终端');
    assert.ok(app.container.querySelector('[aria-label="当前账本"]').textContent.includes('100.25'));
    assert.ok(app.container.querySelector('[aria-label="当前账本"]').textContent.includes('AAPL'));
    await openPortfolioSources(app.container);
    assert.match(app.container.querySelector('[aria-label="当前资产报表"]').textContent, /未知 USD/,
      'an imported position without a price must not become a complete home asset total');
    assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /现金（按交收时点推算）100\.25/,
      'portfolio must reread the confirmed file cash rather than the opening balance');
  } finally { await app.close(); }
  const reopened = await mount(transport);
  try {
    await click(reopened.container, '投资终端');
    assert.ok(reopened.container.querySelector('[aria-label="当前账本"]').textContent.includes('100.25'));
    await openPortfolioSources(reopened.container);
    assert.match(reopened.container.querySelector('[aria-label="当前资产报表"]').textContent, /未知 USD/);
    await click(reopened.container, '投资终端');
    await input(reopened.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    assert.match(reopened.container.querySelector('[aria-label="文件导入与对账"]').textContent, /文件已确认：导入 1 条/,
      'reopening a saved source must read the original receipt directly');
    await act(async () => reopened.container.querySelector('[aria-label="已导入成交明细"] button').click());
    assert.match(reopened.container.querySelector('[aria-label="原成交来源 trade-1"]')?.textContent ?? '', /synthetic\.csv · 来源行 2/);
    assert.equal(calls.filter(call => call.action === 'file_confirm').length, 1, 'reopening must only read, never re-import');
  } finally { await reopened.close(); }
});

test('a lost file confirmation response hides stale holdings until the exact receipt restores the live ledger', async () => {
  const security = { editable: true, kind: 'stock', catalog: 'fixture', instrument: 'instrument-lost-receipt',
    listing: 'listing-lost-receipt', symbol: 'AAPL', name: '隔离证券', venue: 'XNAS', currency: 'USD',
    timezone: 'America/New_York', from_ms: 0, revision: 1 };
  const file = { id: 'file-lost-receipt', name: 'lost-receipt.csv', raw_sha256: 'fixture-sha', parser: 'csv-v2',
    groups: [{ id: 'group-lost-receipt', source_account: 'SYNTHETIC', symbol: 'AAPL', venue: 'XNAS', currency: 'USD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const importedSnapshot = { ...snapshot, securities: [security], view: {
    ...snapshot.view, cash: '100.25', positions: [{ instrument: security.instrument, settled_quantity: '2', unsettled_quantity: '0', book_cost: '50', average_cost: '25', realized_pnl: '0' }],
  } };
  const review = { id: 'review-lost-receipt', file, groups: [{ mapping: { group: file.groups[0].id, account: account.id, listing: security.listing },
    batch_id: 'batch-lost-receipt', source_lines: [2], preview: { issues: [], rows: [{ row: { id: 'candidate-lost-receipt', line: 2,
      issues: [], value: { side: 'buy', quantity: '2', execution_price: '25', fee: '0', tax: '0', currency: 'USD', trade_ms: 1000, settlement_ms: 1000 } }, status: 'new' }] } }] };
  let committed = false, confirmations = 0, reads = 0;
  const transport = async operation => {
    const base = { ...response([account]), securities: [security], files: [file] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') { reads++; return { ...base, snapshot: committed ? importedSnapshot : snapshot }; }
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'file_prepare') return { ...base, file_review: review };
    if (operation.action === 'file_confirm') { confirmations++; committed = true; throw new Error('文件确认回执传输中断'); }
    if (operation.action === 'file_receipt') return { ...base, file_receipt: committed ? {
      file_id: file.id, review_id: review.id, commits: [{ imported: ['trade-lost-receipt'], skipped: [] }],
    } : null };
    throw new Error(`unexpected finance action: ${operation.action}`);
  };
  const container = window.document.createElement('div'); window.document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(h(Ledger, { identity: props.profile.username, page: 'holdings', transport })));
  const app = { container, async close() { await act(async () => root.unmount()); container.remove(); } };
  try {
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await input(app.container.querySelector('select[aria-label="账户映射 AAPL"]'), account.id);
    await input(app.container.querySelector('select[aria-label="证券映射 AAPL"]'), security.listing);
    await click(app.container, '生成整文件预览');
    await input(app.container.querySelector('input[aria-label="文件审阅理由"]'), '已核对隔离样本');
    await act(async () => app.container.querySelector('[aria-label="文件确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认整文件写入');
    assert.ok(!app.container.querySelector('[aria-label="当前账本"]'), 'a possibly committed write cannot leave the old holdings labelled current');
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /先读取此文件回执/);
    await click(app.container, '读取文件确认回执');
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /100\.25/);
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /AAPL/);
    assert.equal(confirmations, 1, 'recovery must not confirm the file twice');
    assert.equal(reads, 2, 'recovery must read the live account after the initial open');
  } finally { await app.close(); }
});

test('a different review receipt cannot publish a holdings snapshot or success across the workspace', async () => {
  const file = { id: 'file-wrong-review', name: 'wrong-review.csv', raw_sha256: 'sha-wrong-review', parser: 'csv-v2',
    groups: [], document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const review = { id: 'active-review', file, groups: [] };
  const wrongReceipt = { file_id: file.id, review_id: 'old-review', commits: [{ imported: ['old-trade'], skipped: [] }] };
  const wrongSnapshot = { ...snapshot, view: { ...snapshot.view, cash: '999.99' } };
  let confirmed = false;
  const app = await mount(async operation => {
    const base = { ...response([account]), files: [file] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') return { ...base, snapshot: confirmed ? wrongSnapshot : snapshot };
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'file_prepare') return { ...base, file_review: review };
    if (operation.action === 'file_confirm') { confirmed = true; return { ...base, snapshot: wrongSnapshot, file_receipt: wrongReceipt }; }
    if (operation.action === 'file_receipt') return { ...base, file_receipt: confirmed ? wrongReceipt : null };
    throw new Error(`unexpected finance action: ${operation.action}`);
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await click(app.container, '生成整文件预览');
    await input(app.container.querySelector('input[aria-label="文件审阅理由"]'), '核对合成预览');
    await act(async () => app.container.querySelector('[aria-label="文件确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认整文件写入');
    assert.ok(!app.container.querySelector('[aria-label="当前账本"]'), 'wrong-review holdings must not become current');
    assert.doesNotMatch(app.container.textContent, /操作已完成/);
    await click(app.container, '读取文件确认回执');
    assert.ok(!app.container.querySelector('[aria-label="当前账本"]'), 'wrong-review receipt cannot restore the ledger');
    assert.ok(app.container.querySelector('[aria-label="文件确认预览"]'), 'review remains available for manual reconciliation');
  } finally { await app.close(); }
});

test('a confirmed file keeps its receipt but never displays another account when restoring the original read fails', async () => {
  const other = { ...account, id: 'import-account', label: '导入目标账户' };
  const security = { editable: true, kind: 'stock', catalog: 'fixture', instrument: 'instrument-import',
    listing: 'listing-import', symbol: 'AAPL', name: '隔离证券', venue: 'XNAS', currency: 'USD',
    timezone: 'America/New_York', from_ms: 0, revision: 1 };
  const file = { id: 'cross-file', name: 'cross-file.csv', raw_sha256: 'fixture-sha', parser: 'csv-v2',
    groups: [{ id: 'source-group', source_account: 'SYNTHETIC', symbol: 'AAPL', venue: 'XNAS', currency: 'USD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const importedSnapshot = { ...snapshot, account: other, securities: [security],
    view: { ...snapshot.view, cash: '900' } };
  const review = { id: 'cross-review', file, groups: [{
    mapping: { group: 'source-group', account: other.id, listing: security.listing },
    batch_id: 'cross-batch', source_lines: [2], preview: { issues: [], rows: [{
      row: { id: 'cross-row', line: 2, issues: [], value: { side: 'buy', quantity: '2', execution_price: '25', fee: '0', tax: '0', currency: 'USD', trade_ms: 1000, settlement_ms: 1000 } },
      status: 'new',
    }] },
  }] };
  let committed = false;
  let failedRestore = false;
  let confirmations = 0;
  const app = await mount(async operation => {
    const base = { ...response([account, other]), securities: [security], files: [file] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') {
      if (committed && operation.account === account.id && !failedRestore) {
        failedRestore = true;
        throw new Error('原账户暂时无法读回');
      }
      return { ...base, snapshot: operation.account === account.id ? snapshot : importedSnapshot };
    }
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'file_prepare') return { ...base, file_review: review };
    if (operation.action === 'file_receipt') return { ...base, file_receipt: committed ? {
      file_id: file.id, review_id: review.id, commits: [{ imported: ['trade-import'], skipped: [] }],
    } : null };
    if (operation.action === 'file_confirm') {
      confirmations++;
      committed = true;
      return { ...base, snapshot: importedSnapshot,
        file_receipt: { file_id: file.id, review_id: review.id, commits: [{ imported: ['trade-import'], skipped: [] }] } };
    }
    throw new Error(`unexpected finance action: ${operation.action}`);
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="当前账户"]'), account.id);
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), file.id);
    await input(app.container.querySelector('select[aria-label="账户映射 AAPL"]'), other.id);
    await input(app.container.querySelector('select[aria-label="证券映射 AAPL"]'), security.listing);
    await click(app.container, '生成整文件预览');
    await input(app.container.querySelector('input[aria-label="文件审阅理由"]'), '已核对隔离样本');
    await act(async () => app.container.querySelector('[aria-label="文件确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认整文件写入');
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /文件已确认：导入 1 条/);
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id);
    assert.equal(app.container.querySelector('[aria-label="当前账本"]'), null, 'a failed restore must not show the other account as current');
    assert.match(app.container.textContent, /原账户暂时无法读回/);
    await click(app.container, '刷新账本');
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /150\.25/);
    assert.equal(confirmations, 1, 'recovering the original account must not confirm the file again');
  } finally { await app.close(); }
});

test('reconciling a second account keeps the current ledger on its live account and cutoff', async () => {
  const other = { ...account, id: 'other-account', label: '待核对账户' };
  const archived = { id: 'cross-account-file', name: 'cross-account.csv', raw_sha256: 'fixture-sha', parser: 'csv-v2',
    groups: [], document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const historical = { ...snapshot, account: other, as_of_ms: 1500,
    view: { ...snapshot.view, cash: '900', cash_fact_balance: '900' } };
  const app = await mount(async operation => {
    const base = { ...response([account, other]), files: [archived] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') return { ...base, snapshot };
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'reconcile_file') {
      const cutoffSnapshot = operation.account === other.id ? historical : {
        ...snapshot, as_of_ms: 1500, view: { ...snapshot.view, cash: '100', cash_fact_balance: '100' },
      };
      return { ...base, snapshot: cutoffSnapshot, cash_check: {
        file_id: archived.id, account: operation.account,
        currency: 'USD', source: '另一账户来源文件', raw_sha256: archived.raw_sha256,
        cutoff_ms: 1500, status: { status: 'matched', derived: cutoffSnapshot.view.cash },
      } };
    }
    throw new Error(`unexpected finance action: ${operation.action}`);
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="当前账户"]'), account.id);
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), archived.id);
    await input(app.container.querySelector('select[aria-label="对账账户"]'), other.id);
    await click(app.container, '核对来源现金');
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /现金对账：matched/);
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id);
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /150\.25/);
    assert.doesNotMatch(app.container.querySelector('[aria-label="当前账本"]').textContent, /待核对账户/);
    await input(app.container.querySelector('select[aria-label="对账账户"]'), account.id);
    await click(app.container, '核对来源现金');
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, account.id);
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /150\.25/,
      'even same-account historical reconciliation must not replace the current ledger snapshot');
  } finally { await app.close(); }
});

test('a confirmed cash event expires the displayed file reconciliation in the retained terminal page', async () => {
  const archived = { id: 'cash-revision-file', name: 'cash-revision.csv', raw_sha256: 'cash-revision-hash', parser: 'csv-v2',
    groups: [], document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const afterCash = { ...snapshot, view: { ...snapshot.view, cash: '155.25', cash_fact_balance: '155.25' } };
  let checks = 0;
  const app = await mount(async operation => {
    const base = { ...response([account]), files: [archived] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') return { ...base, snapshot };
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'file_receipt') return { ...base, file_receipt: null };
    if (operation.action === 'reconcile_file') {
      checks++;
      return { ...base, cash_check: { file_id: archived.id, account: account.id, currency: 'USD',
        source: '归档现金来源', raw_sha256: archived.raw_sha256, cutoff_ms: 1500,
        status: { status: 'matched', derived: String(150 + checks) } } };
    }
    if (operation.action === 'preview') return { ...base, preview: { token: 'cash-revision-token', input: operation.input, result: afterCash } };
    if (operation.action === 'confirm') return { ...base, snapshot: afterCash, receipt: { token: operation.token, committed: true } };
    throw new Error(`unexpected finance action: ${operation.action}`);
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), archived.id);
    await input(app.container.querySelector('select[aria-label="对账账户"]'), account.id);
    await click(app.container, '核对来源现金');
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /现金对账：matched · 151 USD/);
    const labels = [...app.container.querySelectorAll('label')];
    await input(labels.find(label => label.textContent.startsWith('现金变化'))?.querySelector('input'), '5');
    await input(labels.find(label => label.textContent.startsWith('来源依据'))?.querySelector('input'), '另一笔已确认现金事实');
    await click(app.container, '生成预览');
    await act(async () => app.container.querySelector('[aria-label="确认预览"] input[type="checkbox"]').click());
    await click(app.container, '确认写入');
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /155\.25/);
    assert.doesNotMatch(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /现金对账：matched · 151 USD/);
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /账本.*变化.*重新核对/);
    await click(app.container, '核对来源现金');
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /现金对账：matched · 152 USD/);
    assert.equal(checks, 2);
  } finally { await app.close(); }
});

test('portfolio summary reads a source-backed report and keeps missing valuation evidence as unknown', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if (request.action === 'summary_read') return { ...base, net_worth: {
      currency: 'USD', at_ms: request.query.at_ms, known_ms: request.query.at_ms,
      asset_fingerprint: 'stale-other-report', asset_total: '999', liability_total: '0',
      net_assets: '999999', status: 'book_estimate', rows: [],
    }, summary: {
      query: request.query, fingerprint: 'fixture-report', total: '999', status: 'partial', rows: [{
        account: account.id, label: account.label, currency: account.currency,
        cash: account.opening, holdings: null, converted_cash: null, converted_holdings: null,
        issues: ['missing_quote_evidence'],
      }],
    } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    // Current navigation places account totals under Assets → More, while Home is the market workspace.
    await click(app.container, '资产');
    await click(app.container, '更多');
    await click(app.container, '身份多币种汇总与历史审阅');
    const details = app.container.querySelector('[aria-label="身份多币种汇总"]');
    assert.equal(details.open, true);
    const report = details.querySelector('[aria-label="当前资产报表"]');
    assert.ok(report, 'the current normal asset entry exposes the source-backed report');
    assert.match(report.querySelector('h3').textContent, /账本范围估算总值：未知 USD/);
    const row = report.querySelector('.financial-account-read');
    assert.match(row.textContent, /隔离账户 · USD[\s\S]*现金（按交收时点推算）150\.25[\s\S]*成交口径持仓估算未知/);
    assert.doesNotMatch(row.textContent, /999/);
    const original = JSON.parse(report.querySelector('pre').textContent);
    assert.equal(original.total, '999', 'the contradictory source value is retained in its original record, never presented as an accepted total');
    assert.equal(original.rows[0].holdings, null);
    assert.deepEqual(original.rows[0].issues, ['missing_quote_evidence']);
    assert.equal(calls.filter(call => call.action === 'summary_read').length, 1);
    await click(details.closest('.workspace-entry-page'), '返回更多');
    await click(app.container, '净资产与负债来源');
    const netWorth = app.container.querySelector('[aria-label="范围净资产与负债来源"]');
    assert.match(netWorth.textContent, /范围净资产估算 未知/);
    assert.match(netWorth.textContent, /未返回同源负债读模型/);
    assert.doesNotMatch(netWorth.textContent, /999999/, 'a net-worth result from another asset fingerprint is rejected');
  } finally { await app.close(); }
});

test('a complete portfolio estimate opens its matching liability sources and exact ledger', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [] };
    if (request.action === 'summary_read') return { ...base, net_worth: {
      currency: 'USD', at_ms: request.query.at_ms, known_ms: 0,
      asset_fingerprint: 'complete-home-fixture', asset_total: '150.25', liability_total: '10',
      net_assets: '140.25', status: 'book_estimate', rows: [],
    }, summary: {
      query: request.query, fingerprint: 'complete-home-fixture', total: '150.25', status: 'complete_estimate',
      rows: [{ account: account.id, label: account.label, currency: 'USD', cash: '150.25', holdings: '0',
        converted_cash: { amount: '150.25', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [], issue: null },
        converted_holdings: { amount: '0', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [], issue: null }, issues: [] }],
    } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await openPortfolioSources(app.container);
    const home = app.container.querySelector('[aria-label="当前资产报表"]');
    assert.ok(home.textContent.includes('账本范围估算总值：150.25 USD'));
    assert.match(home.textContent, /该次口径内全部分项可换算/);
    await click(app.container, '返回更多');
    await click(app.container, '净资产与负债来源');
    const net = app.container.querySelector('[aria-label="范围净资产与负债来源"]');
    assert.match(net.textContent, /140\.25/);
    assert.match(net.textContent, /150\.25/);
    assert.match(net.textContent, /10/);
    await click(app.container, '返回更多');
    await click(app.container, '身份多币种汇总与历史审阅');
    assert.equal(button(app.container, '资产').getAttribute('aria-current'), 'page');
    assert.equal(calls.filter(call => call.action === 'summary_read').length, 1);
    assert.ok(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent.includes('150.25 USD'));
    await click(app.container, '查看隔离账户原币账本');
    assert.equal(button(app.container, '投资终端').getAttribute('aria-current'), 'page');
    assert.equal(calls.filter(call => call.action === 'read' && call.account === account.id).length, 2,
      'opening the already selected account must still reread its ledger');
  } finally { await app.close(); }
});

test('a current portfolio account row opens its exact original-currency ledger, not an old or foreign account', async () => {
  const other = { ...account, id: 'second-account', label: '第二账户', opening: '80.5' };
  const otherSnapshot = { ...snapshot, account: other, view: { ...snapshot.view, cash: '80.5', cash_fact_balance: '80.5' } };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account, other]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot: request.account === other.id ? otherSnapshot : snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account, other], groups: [], scopes: [] } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [] };
    if (request.action === 'summary_read') return { ...base, summary: {
      query: request.query, fingerprint: 'two-account-report', total: null, status: 'partial',
      rows: [account, other, { ...account, id: 'foreign-account', label: '其他身份账户' }].map(item => ({
        account: item.id, label: item.label, currency: item.currency, cash: item.opening, holdings: null,
        converted_cash: null, converted_holdings: null, issues: ['missing_market_evidence'],
      })),
    } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await openPortfolioSources(app.container);
    assert.ok(!app.container.querySelector('[aria-label="查看其他身份账户原币账本"]'),
      'a report row not in the current identity inventory is read-only text');
    await click(app.container, '查看第二账户原币账本');
    assert.equal(button(app.container, '投资终端').getAttribute('aria-current'), 'page');
    assert.equal(app.container.querySelector('select[aria-label="当前账户"]').value, other.id);
    assert.match(app.container.querySelector('[aria-label="当前账本"]').textContent, /第二账户.*80\.5/s);
    assert.equal(calls.findLast(call => call.action === 'read').account, other.id);
  } finally { await app.close(); }
});

test('portfolio summary waits for a deposit write before rereading the committed ledger', async () => {
  let releaseWrite;
  const writeGate = new Promise(resolve => { releaseWrite = resolve; });
  let committed = false;
  const summaryReads = [];
  const cashSnapshot = { ...snapshot, cash_events: [{ root: 'funding-root',
    event: { id: 'cash-event-1', evidence: { raw: [] }, action: { kind: 'Add', fact: {
      amount: '-100', effective_ms: '1788220800000', order: 1 } } } }] };
  const app = await mount(async request => {
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot: cashSnapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if (request.action === 'summary_read') {
      summaryReads.push(committed ? 'after' : 'before');
      const total = committed ? '250.25' : '150.25';
      return { ...base, summary: { query: request.query, fingerprint: `summary-${total}`, total,
        status: 'complete_estimate', rows: [{ account: account.id, label: account.label, currency: 'USD', cash: total,
          holdings: '0', converted_cash: { amount: total, rate: '1', status: 'same_currency', observation_ids: [], context_ids: [] },
          converted_holdings: { amount: '0', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [] }, issues: [] }] } };
    }
    if (request.action === 'term_deposit_read') return { ...base, snapshot: cashSnapshot, term_deposits: [] };
    if (request.action === 'term_deposit_open') {
      await writeGate;
      committed = true;
      return { ...base, snapshot: cashSnapshot, term_deposits: [] };
    }
    return { ...base, term_deposits: [] };
  });
  try {
    await click(app.container, '资产');
    const panel = app.container.querySelector('[aria-label="定期存款"]');
    assert.ok(panel);
    await act(async () => panel.querySelector('summary').click());
    await input([...panel.querySelectorAll('label')].find(label => label.textContent.startsWith('已有现金支出'))?.querySelector('select'), 'funding-root');
    await input([...panel.querySelectorAll('label')].find(label => label.textContent.startsWith('合同到期日'))?.querySelector('input'), '2026-10-01T00:00');
    await input([...panel.querySelectorAll('label')].find(label => label.textContent.startsWith('存款凭证或来源依据'))?.querySelector('input'), '合成存款凭证');
    await act(async () => panel.querySelector('.review-check input').click());
    const priorReads = summaryReads.length;
    await click(panel, '确认登记');
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(summaryReads.length, priorReads, 'a pending write must not trigger a pre-commit summary read');
    releaseWrite();
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(summaryReads.at(-1), 'after', 'the summary must reread after the write response');
    assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /250\.25/);
  } finally { releaseWrite(); await app.close(); }
});

test('confirmed fund cash settlement invalidates the prior portfolio summary', async () => {
  let prepared, savedSettlement;
  let committed = false;
  const summaryReads = [];
  const wire = { order_id: 'fund-order-1', confirmation_id: 'confirmation-1',
    order_source_fingerprint: 'order-source', confirmation_evidence_fingerprint: 'confirmation-source',
    currency: 'USD', source: 'isolated-fixture', source_ref: 'settlement-1', status: 'settled',
    settlement_ms: 2000, actual_amount: '100', fee_amount: '0' };
  const file = { id: 'fund-settlement-file', owner: 'fixture', order_id: wire.order_id,
    name: 'isolated-settlement.json', raw: [], raw_sha256: 'fixture-hash', received_ms: 2000,
    wire, issues: [] };
  const app = await mount(async request => {
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base,
      summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if (request.action === 'summary_read') {
      summaryReads.push(committed ? 'after' : 'before');
      const total = committed ? '50.25' : '150.25';
      return { ...base, summary: { query: request.query, fingerprint: `fund-summary-${total}`,
        total, status: 'complete_estimate', rows: [{ account: account.id, label: account.label,
          currency: 'USD', cash: total, holdings: '0',
          converted_cash: { amount: total, rate: '1', status: 'same_currency', observation_ids: [], context_ids: [] },
          converted_holdings: { amount: '0', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [] },
          issues: [] }] } };
    }
    if (request.action === 'fund_orders_view') return { ...base, fund_orders_view: { rows: [] } };
    if (request.action === 'fund_settlement_view') return { ...base,
      fund_settlement_view: { files: [file], receipts: savedSettlement ? [savedSettlement] : [] } };
    if (request.action === 'fund_settlement_prepare') { prepared = { id: 'settlement-preview', owner: 'fixture', file,
        context: { owner: 'fixture', account: account.id, currency: 'USD' },
        draft: structuredClone(request.draft),
        amounts: { confirmed_amount: '100', actual_amount: '100', cash_amount: '-100', fee_amount: '0',
          difference_from_confirmation: '0', unexplained_difference: '0', settlement_ms: 2000,
          confirmation_ms: 1000, cash_account_flow: '-100', portfolio_flow: '0' }, prepared_ms: 2000 };
      return { ...base, fund_settlement_preview: prepared };
    }
    if (request.action === 'fund_settlement_finish') {
      assert.equal(request.token, prepared.id);
      if (request.publish) savedSettlement = { receipt: { preview: structuredClone(prepared), cash_record: { event: { id: 'cash-settlement' }, seq: '1', recorded_ms: '2000' }, recorded_ms: 2000 }, cash_status: 'linked_current' };
      committed = request.publish;
      return { ...base, fund_settlement_view: { files: [file], receipts: savedSettlement ? [savedSettlement] : [] } };
    }
    return base;
  });
  try {
    await click(app.container, '资产');
    assert.ok(app.container.querySelector('[aria-label="当前跨币汇总"]'));
    await click(app.container, '基金');
    await click(app.container, '交易确认');
    const panel = app.container.querySelector('[aria-label="基金结算与现金衔接"]');
    await act(async () => panel.querySelector('summary').click());
    await click(panel, '读取基金结算与现金');
    await click(panel, '选择此结算来源');
    await input(panel.querySelector('[aria-label="结算现金账户"]'), account.id);
    await input(panel.querySelector('[aria-label="结算核对理由"]'), '合成结算');
    await click(panel, '预览基金现金衔接');
    await click(panel, '取消基金现金衔接预览');
    assert.ok(app.container.querySelector('[aria-label="当前跨币汇总"]'),
      'cancelling a fund settlement preview must not invalidate the financial report');
    await click(panel, '预览基金现金衔接');
    await act(async () => panel.querySelector('[aria-label="基金现金衔接预览"] input[type="checkbox"]').click());
    await click(panel, '明确保存基金现金衔接');
    assert.ok(app.container.querySelector('[aria-label="过期跨币汇总"]'),
      'a confirmed fund cash write must invalidate the previous result before returning to portfolio');
    await click(app.container, '资产');
    assert.equal(summaryReads.at(-1), 'after', 'fund settlement must invalidate and reread the portfolio');
    assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /50\.25/);
  } finally { await app.close(); }
});

test('reviewing and confirming another fund cash account preserves the workspace account', async () => {
  let prepared, savedSettlement;
  const cashAccount = { ...account, id: 'fund-cash-account', label: '基金结算现金账户', opening: '0' };
  const cashSnapshot = { ...snapshot, account: cashAccount,
    view: { ...snapshot.view, cash: '0', cash_fact_balance: '0' } };
  const wire = { order_id: 'fund-order-2', confirmation_id: 'confirmation-2',
    order_source_fingerprint: 'order-source-2', confirmation_evidence_fingerprint: 'confirmation-source-2',
    currency: 'USD', source: 'isolated-fixture', source_ref: 'settlement-2', status: 'settled',
    settlement_ms: 2000, actual_amount: '100', fee_amount: '0' };
  const file = { id: 'fund-settlement-file-2', owner: 'fixture', order_id: wire.order_id,
    name: 'second-account-settlement.json', raw: [], raw_sha256: 'fixture-hash-2',
    received_ms: 2000, wire, issues: [] };
  const app = await mount(async request => {
    const base = response([account, cashAccount]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base,
      snapshot: request.account === cashAccount.id ? cashSnapshot : snapshot };
    if (request.action === 'summary_scope_view') return { ...base,
      summary_scope_inventory: { cash: [account, cashAccount], groups: [], scopes: [] } };
    if (request.action === 'summary_read') return { ...base, summary: {
      query: request.query, fingerprint: 'two-account-summary', total: null, status: 'partial', rows: [] } };
    if (request.action === 'fund_orders_view') return { ...base, fund_orders_view: { rows: [] } };
    if (request.action === 'fund_settlement_view') return { ...base,
      fund_settlement_view: { files: [file], receipts: savedSettlement ? [savedSettlement] : [] } };
    if (request.action === 'fund_settlement_prepare') { prepared = { id: 'second-account-preview', owner: 'fixture', file,
        context: { owner: 'fixture', account: cashAccount.id, currency: 'USD' },
        draft: structuredClone(request.draft),
        amounts: { confirmed_amount: '100', actual_amount: '100', cash_amount: '-100', fee_amount: '0',
          difference_from_confirmation: '0', unexplained_difference: '0', settlement_ms: 2000,
          confirmation_ms: 1000, cash_account_flow: '-100', portfolio_flow: '0' }, prepared_ms: 2000 };
      return { ...base, fund_settlement_preview: prepared };
    }
    if (request.action === 'fund_settlement_finish') {
      assert.equal(request.token, prepared.id);
      if (request.publish) savedSettlement = { receipt: { preview: structuredClone(prepared), cash_record: { event: { id: 'cash-settlement' }, seq: '1', recorded_ms: '2000' }, recorded_ms: 2000 }, cash_status: 'linked_current' };
      return { ...base, snapshot: cashSnapshot, fund_settlement_view: { files: [file], receipts: savedSettlement ? [savedSettlement] : [] } };
    }
    return base;
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('[aria-label="当前账户"]'), account.id);
    assert.equal(app.container.querySelector('[aria-label="当前账户"]').value, account.id);
    await click(app.container, '基金');
    await click(app.container, '交易确认');
    const panel = app.container.querySelector('[aria-label="基金结算与现金衔接"]');
    await act(async () => panel.querySelector('summary').click());
    await click(panel, '读取基金结算与现金');
    await click(panel, '选择此结算来源');
    await input(panel.querySelector('[aria-label="结算现金账户"]'), cashAccount.id);
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('[aria-label="当前账户"]').value, account.id,
      'inspecting a cash account must not change the selected workspace account');
    await click(app.container, '基金');
    await click(app.container, '交易确认');
    await input(panel.querySelector('[aria-label="结算核对理由"]'), '跨账户核对');
    await click(panel, '预览基金现金衔接');
    await act(async () => panel.querySelector('[aria-label="基金现金衔接预览"] input[type="checkbox"]').click());
    await click(panel, '明确保存基金现金衔接');
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('[aria-label="当前账户"]').value, account.id,
      'a settlement receipt for another account must not replace the selected workspace account');
    await click(app.container, '首页');
    await click(app.container, '投资终端');
    assert.equal(app.container.querySelector('[aria-label="当前账本"]').textContent.includes(account.label), true);
  } finally { await app.close(); }
});

test('confirming a fund statement invalidates the selected fund portfolio summary', async () => {
  const group = { id: 'fund-group', account: 'local-fund-account', catalog: 'fund-catalog',
    fund: 'fund-instrument', label: '隔离基金', fund_code: 'SYN001', anchor: 'fund-file', explicit_account: true };
  const scope = { id: 'fund-scope', owner: 'fixture', label: '基金组合范围', cash_accounts: [account.id],
    groups: [group], reason: '隔离核对', confirmed_ms: 1000 };
  const file = { id: 'fund-file', profile_id: 'fund-profile', name: 'isolated-fund.json',
    raw: [], raw_sha256: 'fund-fixture-hash', received_ms: 1000, issues: [], parsed: {
      fund_code: 'SYN001', currency: 'USD', scope: 'single_fund_position', shares: '10', nav: '2',
      as_of_ms: 1000, nav_date_ms: 1000, disclosure_date_ms: 1000,
      status: 'confirmed', source: 'isolated-fixture',
    } };
  let confirmed = false;
  const reads = [];
  const app = await mount(async request => {
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base,
      summary_scope_inventory: { cash: [account], groups: [{ group, sources: [file.id] }], scopes: [scope] } };
    if (request.action === 'summary_read') {
      reads.push(confirmed ? 'confirmed' : 'unconfirmed');
      const fund = { scope, excluded_cash: [], excluded_groups: [], nav_max_age_ms: 604800000,
        rows: [{ group, sources: [file.id], currency: 'USD', confirmed_shares: '10',
          value: confirmed ? '20' : null,
          nav: confirmed ? { state: 'official', nav: '2', nav_date_ms: 1000 } : { state: 'unknown' },
          converted: confirmed ? { amount: '20', rate: '1', issue: null } : null,
          issues: [] }] };
      return { ...base, summary: { query: request.query, fingerprint: `fund-${reads.at(-1)}`,
        total: confirmed ? '120' : null, status: confirmed ? 'complete_estimate' : 'partial',
        rows: [{ account: account.id, label: account.label, currency: 'USD', cash: '100', holdings: '0',
          converted_cash: { amount: '100', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [] },
          converted_holdings: { amount: '0', rate: '1', status: 'same_currency', observation_ids: [], context_ids: [] },
          issues: [] }], fund_portfolio: fund } };
    }
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], platforms: [],
      files: [{ account_reference: 'fixture', account_label: '隔离基金账户',
        account_legacy_unverified: false, file,
        receipt: confirmed ? { file_id: file.id, confirmed_ms: 2000,
          report: { result: { unknown: { reason: 'projection_not_ready' } }, input_fingerprint: 'fund-source' } } : null,
        current: null, valuation: null }] } };
    if (request.action === 'fund_prepare') return { ...base, fund_preview: { token: 'fund-preview', file } };
    if (request.action === 'fund_confirm') {
      confirmed = true;
      return { ...base, fund_receipt: { file_id: file.id, confirmed_ms: 2000,
        report: { result: { unknown: { reason: 'projection_not_ready' } }, input_fingerprint: 'fund-source' } } };
    }
    return base;
  });
  try {
    await openPortfolioSources(app.container);
    assert.equal(app.container.querySelector('select[aria-label="已确认统计范围"]').value, scope.id);
    assert.equal(reads.at(-1), 'unconfirmed');
    await click(app.container, '基金');
    await click(app.container.querySelector('[aria-label="基金资产与操作"]'), '更多');
    await click(app.container, '平台与对账');
    const panel = app.container.querySelector('[aria-label="基金平台资料与只读对账"]');
    await click(panel, '预览此基金声明');
    await act(async () => panel.querySelector('[aria-label="基金声明确认预览"] input[type="checkbox"]').click());
    await click(panel, '明确确认基金声明');
    assert.ok(app.container.querySelector('[aria-label="过期跨币汇总"]'),
      'newly confirmed fund source must invalidate the old scoped report immediately');
    await openPortfolioSources(app.container);
    assert.equal(reads.at(-1), 'confirmed');
    assert.match(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent, /120 USD/);
  } finally { await app.close(); }
});

test('portfolio page automatically presents a source-backed summary without inventing missing values', async () => {
  const calls = [];
  let historyFails = false;
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) {
      if (historyFails) throw new Error('隔离历史暂不可读');
      return { ...base, portfolio_return_history: [{ id: 'frozen-return-1', created_ms: 2000, report: {
      draft: { query: { summary: { currency: 'USD', fund_scope: { id: 'scope-1' }, at_ms: 2000, known_ms: 2000 }, from_ms: 1000 } },
      sources: { opening: { total: '100' }, closing: { total: '110' }, flows: [], issues: [] },
      result: { money_pnl: '10', external_total: '0', twr: { status: 'certified', numerator: '1', denominator: '10', interval: { lower: '0.1', upper: '0.1' } }, xirr: { status: { status: 'no_root_in_range' } }, issues: [] },
      } }] };
    }
    if (request.action === 'summary_read') return { ...base, summary: {
      query: request.query, fingerprint: 'portfolio-fixture', total: null, status: 'partial',
      rows: [{ account: account.id, label: account.label, currency: account.currency,
        cash: account.opening, holdings: null, converted_cash: null, converted_holdings: null,
        issues: ['missing_quote_evidence'] }],
    } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await openPortfolioSources(app.container);
    const details = app.container.querySelector('[aria-label="身份多币种汇总"]');
    assert.equal(details.open, true);
    assert.ok(calls.some(call => call.action === 'summary_read'), 'the asset source view reads a current summary');
    assert.ok(details.textContent.includes('未知'));
    assert.ok(details.textContent.includes('missing_quote_evidence'));
    assert.equal(calls.filter(call => call.action === 'portfolio_return_history_page').length, 1);
    assert.ok(details.textContent.includes('已读取 1 条冻结收益历史（所有范围）'));
    assert.ok(details.textContent.includes('TWR 精确累计比率 1/10'));
    assert.ok(details.textContent.includes('XIRR 指定利率范围内无根'));
    historyFails = true;
    await click(app.container, '读取收益冻结历史');
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.ok(details.textContent.includes('隔离历史暂不可读'), `actions: ${calls.map(call => call.action)}; tail: ${details.textContent.slice(-240)}`);
    assert.ok(!details.textContent.includes('TWR 精确累计比率 1/10'), 'failed refresh must not keep stale return data');
  } finally { await app.close(); }
});

test('portfolio reads recover after leaving and reopening an in-flight asset summary', async () => {
  const calls = [];
  const financeQueue = createIdentityFinanceQueue();
  let releaseHomeSummary;
  let pendingHomeSummary = true;
  const transport = async request => {
    calls.push(request.action);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [] } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [] };
    if (request.action === 'summary_read') {
      if (pendingHomeSummary) {
        pendingHomeSummary = false;
        return new Promise(resolve => { releaseHomeSummary = () => resolve({ ...base, summary: { query: request.query, fingerprint: 'old-home', total: null, status: 'partial', rows: [] } }); });
      }
      return { ...base, summary: { query: request.query, fingerprint: 'fresh-portfolio', total: null, status: 'partial', rows: [] } };
    }
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(request => financeQueue.enqueue(() => transport(request)));
  try {
    await openPortfolioSources(app.container);
    assert.ok(releaseHomeSummary, 'asset summary is still pending');
    await click(app.container, '首页');
    await openPortfolioSources(app.container);
    await act(async () => { releaseHomeSummary(); await Promise.resolve(); });
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(calls.filter(action => action === 'summary_scope_view').length, 2, 'portfolio route rechecks scope after the home request');
    assert.equal(calls.filter(action => action === 'summary_read').length, 2, 'portfolio route reads its own current summary');
    assert.equal(calls.filter(action => action === 'portfolio_return_history_page').length, 2, 'each asset entry reads frozen history despite the interrupted summary');
    assert.ok(app.container.querySelector('[aria-label="身份多币种汇总"]').textContent.includes('已读取 0 条冻结收益历史'));
    assert.ok(!app.container.textContent.includes('操作未完成，请查看账本错误'));
  } finally { await app.close(); }
});

test('one confirmed portfolio scope is restored on reopen; multiple scopes require an explicit choice', async () => {
  const scope = { id: 'scope-1', owner: '1'.repeat(32), label: '隔离完整范围', cash_accounts: [account.id], groups: [], reason: '人工核对', confirmed_ms: 1000 };
  const other = { ...scope, id: 'scope-2', label: '另一范围' };
  let scopes = [scope], inventoryFails = false;
  const calls = [];
  const transport = async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') {
      if (inventoryFails) throw new Error('隔离范围目录暂不可读');
      return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes } };
    }
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [] };
    if (request.action === 'summary_read') return { ...base, summary: {
      query: request.query, fingerprint: 'scope-summary-fixture', total: null, status: 'partial',
      rows: [{ account: account.id, label: account.label, currency: 'USD', cash: account.opening, holdings: null, converted_cash: null, converted_holdings: null, issues: ['missing_quote_evidence'] }],
      fund_portfolio: request.query.fund_scope ? { scope: scopes.find(item => item.id === request.query.fund_scope.id), excluded_cash: [], excluded_groups: [], nav_max_age_ms: 604800000, rows: [] } : null,
    } };
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const first = await mount(transport);
  try {
    await openPortfolioSources(first.container);
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope.id, scope.id);
    assert.equal(first.container.querySelector('select[aria-label="已确认统计范围"]').value, scope.id);
    assert.ok(first.container.textContent.includes('隔离完整范围'));
  } finally { await first.close(); }
  const reopened = await mount(transport);
  try {
    await openPortfolioSources(reopened.container);
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope.id, scope.id);
  } finally { await reopened.close(); }
  scopes = [scope, other];
  const multiple = await mount(transport);
  try {
    await openPortfolioSources(multiple.container);
    assert.match(multiple.container.querySelector('[aria-label="当前资产报表"]').textContent, /不含独立基金份额/);
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope, null);
    assert.ok(multiple.container.textContent.includes('有多个已确认组合范围；当前汇总不含基金'));
    await input(multiple.container.querySelector('select[aria-label="已确认统计范围"]'), other.id);
    await click(multiple.container, '读取跨币汇总');
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope.id, other.id);
  } finally { await multiple.close(); }
  scopes = [scope]; inventoryFails = true;
  const unavailable = await mount(transport);
  try {
    await openPortfolioSources(unavailable.container);
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope, null);
    assert.ok(unavailable.container.textContent.includes('组合范围目录读取失败；当前仅显示不含基金的汇总'));
    inventoryFails = false;
    await click(unavailable.container, '读取全部可选账户与持仓');
    await input(unavailable.container.querySelector('select[aria-label="已确认统计范围"]'), scope.id);
    await click(unavailable.container, '读取跨币汇总');
    assert.equal(calls.findLast(call => call.action === 'summary_read').query.fund_scope.id, scope.id);
  } finally { await unavailable.close(); }
});

async function mountCompactSummary(transport) {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(h(CurrencySummaryPanel, {
    accounts: [account], readonly: false, revision: 0, home: true, autoRead: true, request: transport,
  })));
  return { container, async close() { await act(async () => root.unmount()); container.remove(); } };
}

test('compact summary component shows only a dated frozen return for its exact confirmed scope and report currency', async () => {
  const scope = { id: 'scope-home-return', owner: '1'.repeat(32), label: '本人组合范围', cash_accounts: [account.id], groups: [], reason: '人工确认', confirmed_ms: 1000 };
  const calls = [];
  const frozen = (id, scopeId, currency, created, twr) => ({ id, created_ms: created, report: {
    draft: { query: { summary: { currency, valuation_policy: 'fund_assets_v3', fund_scope: { id: scopeId }, at_ms: 2000, known_ms: 2000 }, from_ms: 1000 } },
    sources: { opening: { total: '100' }, closing: { total: '110' }, flows: [], issues: [] },
    result: { issues: [], twr: { status: 'certified', numerator: twr, denominator: '10', interval: { lower: '0.1', upper: '0.1' } },
      xirr: { status: { status: 'no_root_in_range' } } },
  } });
  const app = await mountCompactSummary(async request => {
    calls.push(request.action);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [scope] } };
    if (request.action === 'summary_read') return { ...base, summary: { query: request.query, fingerprint: 'home-return-summary', total: '110', status: 'complete_estimate', rows: [],
      fund_portfolio: { scope, excluded_cash: [], excluded_groups: [], nav_max_age_ms: 604800000, rows: [] } } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [
      frozen('foreign-scope', 'other-scope', 'USD', 5000, '9'),
      frozen('foreign-currency', scope.id, 'HKD', 4000, '8'),
      frozen('exact-return', scope.id, 'USD', 3000, '1'),
    ] };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    const home = app.container.querySelector('[aria-label="首页资产汇总"]');
    assert.ok(home);
    assert.match(home.textContent, /历史冻结收益/);
    assert.match(home.textContent, /TWR.*1\/10/);
    assert.match(home.textContent, /XIRR.*指定利率范围内无根/);
    assert.doesNotMatch(home.textContent, /9\/10|8\/10/);
    assert.match(home.textContent, /不是当前收益/);
    assert.equal(calls.filter(action => action === 'portfolio_return_history').length, 1);
  } finally { await app.close(); }
});

test('unreadable frozen returns leave the compact summary component asset report available without claiming a return', async () => {
  const scope = { id: 'scope-return-error', owner: '1'.repeat(32), label: '合成范围', cash_accounts: [account.id], groups: [], reason: '人工确认', confirmed_ms: 1000 };
  const app = await mountCompactSummary(async request => {
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: [scope] } };
    if (request.action === 'summary_read') return { ...base, summary: { query: request.query, fingerprint: 'return-error-summary', total: '110', status: 'complete_estimate', rows: [],
      fund_portfolio: { scope, excluded_cash: [], excluded_groups: [], nav_max_age_ms: 604800000, rows: [] } } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) throw new Error('隔离收益历史不可读');
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    const home = app.container.querySelector('[aria-label="首页资产汇总"]');
    assert.match(home.textContent, /账本范围估算总值：110 USD/);
    assert.match(home.textContent, /收益冻结历史读取失败.*隔离收益历史不可读/);
    assert.equal(home.querySelector('[aria-label="首页历史冻结收益"]'), null);
  } finally { await app.close(); }
});

test('portfolio can confirm an account-only scope and use that exact scope for return sources', async () => {
  const scope = { id: 'account-only-scope', owner: '1'.repeat(32), label: '证券账户组合', cash_accounts: [account.id], groups: [], reason: '本人核对账户', confirmed_ms: 2000 };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'summary_scope_view') return { ...base, summary_scope_inventory: { cash: [account], groups: [], scopes: calls.some(call => call.action === 'summary_scope_finish' && call.publish) ? [scope] : [] } };
    if (request.action === 'summary_read') return { ...base, summary: { query: request.query, fingerprint: 'account-only-summary', total: '150.25', status: 'complete_estimate', rows: [] } };
    if ((request.action === 'portfolio_return_history_page' || request.action === 'portfolio_return_history')) return { ...base, portfolio_return_history: [] };
    if (request.action === 'summary_scope_prepare') return { ...base, summary_scope_preview: { id: scope.id, owner:scope.owner, prepared_ms:1000, draft: request.draft, groups: [], input_fingerprint: 'synthetic' } };
    if (request.action === 'summary_scope_finish') {
      assert.equal(request.token,scope.id);
      assert.equal(request.confirmed,true);
      return { ...base, summary_scope: scope };
    }
    if (request.action === 'portfolio_return_sources') return { ...base, portfolio_return_sources: { opening: { total: '150.25', query: {...request.query.summary,at_ms:request.query.from_ms,known_ms:request.query.summary.known_ms||1609459200000} }, closing: { total: '150.25', query: {...request.query.summary,known_ms:request.query.summary.known_ms||1609459200000} }, flows: [], issues: [], fingerprint: 'synthetic-return' } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await openPortfolioSources(app.container);
    const mapping = app.container.querySelector('[aria-label="统计范围映射"]');
    assert.equal(mapping.open, true, 'the existing scope form opens for explicit review');
    assert.match(mapping.textContent, /没有基金也可以只选账户/);
    await input(mapping.querySelector('[aria-label="统计范围名称"]'), scope.label);
    await act(async () => mapping.querySelector(`[aria-label="范围现金 ${account.id}"]`).click());
    await input(mapping.querySelector('[aria-label="统计范围核对理由"]'), scope.reason);
    await click(mapping, '预览所选统计范围');
    assert.deepEqual(calls.find(call => call.action === 'summary_scope_prepare').draft, {
      label: scope.label, cash_accounts: [account.id], groups: [], reason: scope.reason,
    });
    await act(async () => mapping.querySelector('[aria-label="统计范围确认预览"] input[type="checkbox"]').click());
    await click(mapping, '确认保存统计范围');
    assert.equal(mapping.querySelector('[aria-label="已确认统计范围"]').value, scope.id);
    const businessTime = app.container.querySelector('[aria-label="汇总业务时点"]');
    assert.equal(businessTime.type, 'datetime-local', 'the closing date must also be usable without epoch milliseconds');
    await input(businessTime, '');
    assert.equal(button(app.container.querySelector('[aria-label="身份多币种汇总"]'), '读取跨币汇总').disabled, true);
    await input(businessTime, '2021-01-01T00:00');
    const returns = app.container.querySelector('[aria-label="范围收益分析"]');
    const start = returns.querySelector('[aria-label="收益期初 UTC 日期时间"]');
    assert.equal(start.type, 'datetime-local', 'normal users should choose a UTC date instead of typing epoch milliseconds');
    assert.equal(start.value, '2020-01-02T00:00', 'the default period must derive from the selected closing time');
    await input(start, '2021-01-02T00:00');
    assert.equal(button(returns, '读取范围收益来源').disabled, true, 'a start after the selected end cannot be sent');
    await input(start, '2020-01-01T00:00');
    const read = button(returns, '读取范围收益来源');
    assert.equal(read.disabled, false);
    await act(async () => read.click());
    assert.equal(calls.findLast(call => call.action === 'portfolio_return_sources').query.summary.fund_scope.id, scope.id);
    assert.equal(calls.findLast(call => call.action === 'portfolio_return_sources').query.summary.at_ms, 1609459200000);
    assert.equal(calls.findLast(call => call.action === 'portfolio_return_sources').query.from_ms, 1577836800000);
  } finally { await app.close(); }
});

test('fund platform review opens the original platform state without inventing a connection', async () => {
  const calls = [];
  const platforms = ['southern', 'ccb', 'huaan', 'invesco_great_wall', 'gf'].map(platform => ({
    platform, configured: false, enabled: false, connected: false, verified: false, profile: null,
  }));
  const app = await mount(async request => {
    calls.push(request);
    const base = response();
    if (request.action === 'open') return base;
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], platforms, files: [] } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await click(app.container, '基金');
    await click(app.container.querySelector('[aria-label="基金资产与操作"]'), '更多');
    await click(app.container, '平台与对账');
    const panel = app.container.querySelector('[aria-label="基金平台资料与只读对账"]');
    assert.equal(panel.open, true);
    assert.ok(calls.some(call => call.action === 'fund_view'));
    assert.equal(calls.some(call => ['fund_account_configure', 'fund_confirm'].includes(call.action)), false);
    assert.match(panel.textContent, /南方.*未配置/);
    assert.match(panel.textContent, /广发.*未配置/);
    assert.match(panel.textContent, /未连接.*未验证/);
  } finally { await app.close(); }
});

test('slow background fund inventory does not block account entry', async () => {
  let releaseFundView;
  const app = await mount(async request => {
    const base = response();
    if (request.action === 'open') return base;
    const background = portfolioRead(request, base);
    if (background) return background;
    if (request.action === 'fund_view') return new Promise(resolve => { releaseFundView = () => resolve({ ...base, fund_view: { accounts: [], platforms: [], files: [] } }); });
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await click(app.container, '基金');
    await click(app.container.querySelector('[aria-label="基金资产与操作"]'), '更多');
    await click(app.container, '平台与对账');
    assert.ok(releaseFundView, 'fund inventory is pending');
    await click(app.container, '投资终端');
    assert.equal(button(app.container, '新建账户').disabled, false, 'a background inventory read must not block account work');
    await click(app.container, '新建账户');
    assert.ok([...app.container.querySelectorAll('label')].some(label => label.textContent === '账户名称'));
  } finally { releaseFundView?.(); await app.close(); }
});

test('a confirmed holding offers an exact research handoff without silently replacing a research draft', async () => {
  const catalog = '2'.repeat(32), entity = '3'.repeat(32);
  const security = { catalog, instrument: entity, listing: '4'.repeat(32), symbol: 'AAPL', name: 'Apple', venue: 'XNAS', currency: 'USD', kind: 'stock' };
  const holding = { ...snapshot, securities: [security], view: { ...snapshot.view,
    positions: [{ instrument: entity, settled_quantity: '2', unsettled_quantity: '0', book_cost: '50', average_cost: '25', realized_pnl: '0' }] } };
  const calls = [];
  const app = await mount(async operation => {
    calls.push(operation);
    const base = { ...response([account]), securities: [security] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') return { ...base, snapshot: holding };
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'research_view') return { ...base, research_view: { questions: [], scope: { owner: '1'.repeat(32), catalog, entity }, facts: [],
      report: { publications: [], latest_publication: null, candidates_pending: [], pending_evidence_ids: [], evidence_sets: [], decisions: [], input_fingerprint: '' } } };
    throw new Error(`unexpected finance action: ${operation.action}`);
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="当前账户"]'), account.id);
    assert.ok(app.container.querySelector('[aria-label="当前账本"]'), 'the holding must be read from the confirmed account');
    await click(app.container, '研究 AAPL');
    assert.ok(app.container.querySelector('[aria-label="持仓研究交接"]'), 'the exact holding is handed to the real research page');
    assert.equal(calls.filter(call => call.action === 'research_view').length, 0, 'navigation alone must preserve an unsaved research draft');
    const archive = app.container.querySelector('[aria-label="身份私有研究档案"]');
    await act(async () => archive.querySelector('summary').click());
    await click(archive, '读取此证券研究');
    assert.deepEqual(calls.findLast(call => call.action === 'research_view').selection, { catalog, entity, thesis_id: '0'.repeat(32), branch: 'main' });
    assert.equal(archive.querySelector('select[aria-label="研究证券"]').value, entity);
    assert.ok(calls.every(call => !['research_finish', 'confirm', 'file_confirm'].includes(call.action)), 'handoff must not publish research or alter the ledger');
  } finally { await app.close(); }
});

test('a pending research read does not block the confirmed account ledger after returning', async () => {
  const catalog = '2'.repeat(32), entity = '3'.repeat(32);
  const security = { catalog, instrument: entity, listing: '4'.repeat(32), symbol: 'AAPL', name: 'Apple', venue: 'XNAS', currency: 'USD', kind: 'stock' };
  const holding = { ...snapshot, securities: [security], view: { ...snapshot.view,
    positions: [{ instrument: entity, settled_quantity: '2', unsettled_quantity: '0', book_cost: '50', average_cost: '25', realized_pnl: '0' }] } };
  let releaseResearch;
  const calls = [];
  const app = await mount(async operation => {
    calls.push(operation);
    const base = { ...response([account]), securities: [security] };
    if (operation.action === 'open') return base;
    if (operation.action === 'read') return { ...base, snapshot: holding };
    const background = portfolioRead(operation, base);
    if (background) return background;
    if (operation.action === 'research_view') return new Promise(resolve => { releaseResearch = () => resolve({ ...base, research_view: { scope: { owner: '1'.repeat(32), catalog, entity }, facts: [],
      report: { publications: [], latest_publication: null, candidates_pending: [], pending_evidence_ids: [], evidence_sets: [], decisions: [], input_fingerprint: '' } } }); });
    throw new Error(`unexpected finance action: ${operation.action}`);
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="当前账户"]'), account.id);
    await click(app.container, '研究 AAPL');
    await click(app.container, '读取此证券研究');
    assert.ok(releaseResearch, 'the research inventory is still pending');
    await click(app.container, '投资终端');
    await click(app.container, '刷新账本');
    assert.equal(calls.filter(call => call.action === 'read').length, 2, 'returning to the ledger must still send a current-account read');
  } finally { releaseResearch?.(); await app.close(); }
});

test('research workspace finds saved studies for a security and reopens the selected study', async () => {
  const calls = [];
  const catalog = '2'.repeat(32), entity = '3'.repeat(32), thesisId = '4'.repeat(32);
  const scope = { owner: '1'.repeat(32), catalog, entity };
  const study = { kind: 'candidate', fact: { id: '5'.repeat(32), thesis_id: thesisId, branch: 'main', title: '已保存的经营研究', created_ms: 1000, evidence:[{anchor:{evidence_id:'8'.repeat(32)},stance:'support'}] } };
  const otherStudy = { kind: 'candidate', fact: { id: '6'.repeat(32), thesis_id: '7'.repeat(32), branch: 'risk', title: '现金风险核对', created_ms: 2000, evidence:[{anchor:{evidence_id:'9'.repeat(32)},stance:'support'}] } };
  const linkedOriginal={kind:'original',fact:{scope,id:'a'.repeat(32),canonical_source:{archive:'research-report-a'},document:[65],document_sha256:'a'.repeat(64)}};
  const unrelatedOriginal={kind:'original',fact:{scope,id:'b'.repeat(32),canonical_source:{archive:'unrelated-report-b'},document:[66],document_sha256:'b'.repeat(64)}};
  const linkedEvidence={kind:'evidence',fact:{scope,id:'8'.repeat(32),original_report_id:linkedOriginal.fact.id,source:linkedOriginal.fact.canonical_source,locator:{label:'line 1',byte_start:0,byte_end:1},document:[65],document_sha256:'a'.repeat(64)}};
  const unrelatedEvidence={kind:'evidence',fact:{scope,id:'9'.repeat(32),original_report_id:unrelatedOriginal.fact.id,source:unrelatedOriginal.fact.canonical_source,locator:{label:'line 2',byte_start:0,byte_end:1},document:[66],document_sha256:'b'.repeat(64)}};
  const report = { publications: [], latest_publication: null, candidates_pending: [], pending_evidence_ids: [], evidence_sets: [], decisions: [], input_fingerprint: '' };
  const app = await mount(async request => {
    calls.push(request);
    const base = { ...response(), securities: [{ catalog, instrument: entity, listing: 'c'.repeat(32), symbol: 'TEST', name: '隔离研究证券', currency: 'USD', venue: 'XNAS', kind: 'stock' }] };
    if (request.action === 'open') return base;
    const background = portfolioRead(request, base);
    if (background) return background;
    if (request.action === 'research_view') return { ...base, research_view: { questions: [], scope: { owner: '1'.repeat(32), catalog, entity }, facts: [study, otherStudy,linkedOriginal,unrelatedOriginal,linkedEvidence,unrelatedEvidence], report } };
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await click(app.container, '公司研究');
    const privateArchive = app.container.querySelector('[aria-label="身份私有研究档案"]');
    assert.ok(privateArchive, 'the normal research page exposes the private archive');
    await act(async () => privateArchive.querySelector('summary').click());
    const panel = privateArchive.querySelector('[aria-label="本地研究证据链"]');
    assert.equal(panel.open, true, 'research should be available as the normal page, not a hidden engineering disclosure');
    await input(panel.querySelector('select[aria-label="研究证券"]'), entity);
    assert.deepEqual(calls.filter(call => call.action === 'research_view').map(call => call.selection.thesis_id), ['0'.repeat(32), otherStudy.fact.thesis_id], 'company inventory opens the latest saved study');
    assert.ok(panel.textContent.includes('已保存的经营研究'));
    await input(panel.querySelector('input[aria-label="筛选已有研究"]'), '经营');
    assert.equal(panel.querySelectorAll('select[aria-label="已有研究"] option').length, 2);
    await input(panel.querySelector('input[aria-label="筛选已有研究"]'), '没有这个标题');
    assert.ok(panel.textContent.includes('没有匹配的研究'));
    await input(panel.querySelector('input[aria-label="筛选已有研究"]'), '');
    await input(panel.querySelector('select[aria-label="已有研究"]'), `${thesisId}:main`);
    assert.equal(calls.at(-1).selection.thesis_id, thesisId);
    const sources=panel.querySelector('[aria-label="已选研究引用来源"]');
    assert.ok(sources,'the selected study exposes its exact cited sources');
    assert.match(sources.textContent,/research-report-a/);
    assert.doesNotMatch(sources.textContent,/unrelated-report-b/);
    await click(panel, '新建研究');
    assert.match(calls.at(-1).selection.thesis_id, /^[0-9a-f]{32}$/);
    assert.notEqual(calls.at(-1).selection.thesis_id, thesisId);
    assert.equal(panel.querySelector('[aria-label="研究事实 JSON"]').value, '');
    assert.ok(panel.textContent.includes('核对并保存资料'));
    assert.ok(calls.every(call => ['open', 'fund_view', 'research_view', 'summary_scope_view', 'summary_read'].includes(call.action) ||
      homeDueReadActions.has(call.action)), `finding or starting research must not create a fact: ${calls.map(call=>call.action).join(', ')}`);
  } finally { await app.close(); }
});

test('research save and manual publication show their returned result after the report refreshes', async () => {
  const catalog = '2'.repeat(32), entity = '3'.repeat(32), candidateId = '5'.repeat(32);
  let thesisId = '', saved = false, published = false;
  const calls = [];
  const candidate = { id: candidateId, scope:{owner:'1'.repeat(32),catalog,entity},
    title: '隔离研究候选', branch: 'main', base_publication:null, created_ms: 1000,
    body:'合成候选，仅验保存与发布回执',time_horizon:'一年',value_drivers:['合成驱动'],
    assumptions:['合成假设'],risks:['来源待核对'],invalidation_conditions:['来源不成立'],
    catalysts:['合成催化'],monitoring_metrics:['来源状态'],author:{kind:'human',user_id:'1'.repeat(32)},
    evidence:[{anchor:{evidence_id:'8'.repeat(32),fingerprint:'a'.repeat(64)},stance:'support'}] };
  const publication = { id: '6'.repeat(32), version: 1, frozen_candidate: candidate };
  const transport = async request => {
    calls.push(request.action);
    const base = { ...response(), securities: [{ catalog, instrument: entity, listing: 'c'.repeat(32), symbol: 'TEST', name: '隔离研究证券', currency: 'USD', venue: 'XNAS', kind: 'stock' }] };
    if (request.action === 'open') return base;
    if (request.action === 'research_view') {
      thesisId = request.selection.thesis_id;
      const fact = { kind: 'candidate', fact: { ...candidate, thesis_id: thesisId } };
      return { ...base, research_view: {
        questions: [], scope: { owner: '1'.repeat(32), catalog, entity }, facts: saved ? [fact] : [],
        report: { publications: published ? [publication] : [], latest_publication: published ? publication : null,
          candidates_pending: saved && !published ? [fact.fact] : [], pending_evidence_ids: [], evidence_sets: [], decisions: [], input_fingerprint: 'fixture' },
      } };
    }
    if (request.action === 'research_save') {
      assert.equal(request.authorized, true);
      assert.equal(request.fact.kind, 'candidate');
      assert.equal(request.fact.fact.title, candidate.title);
      saved = true;
      return base;
    }
    if (request.action === 'research_prepare') {
      assert.equal(request.candidate_id, candidateId);
      publication.frozen_candidate={...candidate,thesis_id:thesisId};
      return { ...base, research_preview: { token: 'publication-token', publication: structuredClone(publication),
        command: { id: publication.id, candidate_id: candidateId, confirmed_ms: 1000, reason: request.reason }, prepared_ms: 1000 } };
    }
    if (request.action === 'research_finish') {
      assert.equal(request.token, 'publication-token');
      assert.equal(request.publish, true);
      published = true;
      return { ...base, research_publication: publication };
    }
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '公司研究');
    const privateArchive = app.container.querySelector('[aria-label="身份私有研究档案"]');
    assert.ok(privateArchive, 'the normal research page exposes the private archive');
    await act(async () => privateArchive.querySelector('summary').click());
    const panel = privateArchive.querySelector('[aria-label="本地研究证据链"]');
    await input(panel.querySelector('select[aria-label="研究证券"]'), entity);
    await click(panel, '新建研究');
    await input(panel.querySelector('textarea[aria-label="研究事实 JSON"]'), JSON.stringify({ kind: 'candidate', fact: { ...candidate, thesis_id: thesisId } }));
    await act(async () => [...panel.querySelectorAll('label')].find(label => label.textContent.includes('确认有本地存储展示权限'))?.querySelector('input').click());
    await click(panel, '保存研究事实');
    assert.equal(panel.querySelector('[aria-label="研究事实 JSON"]').value, '', 'exactly reread fact clears the submitted draft');
    assert.equal(panel.querySelector('[role="alert"]'), null);
    assert.ok(panel.textContent.includes(candidate.title));
    await input(panel.querySelector('input[aria-label="研究理由"]'), '已核对隔离研究候选');
    await click(panel, '预览人工发布');
    await act(async () => panel.querySelector('input[aria-label="确认人工研究发布"]').click());
    await click(panel, '确认发布研究版本');
    assert.equal(panel.querySelector('[aria-label="确认人工研究发布"]'), null, 'exactly reread publication closes its confirmation');
    assert.doesNotMatch(panel.textContent, /发布状态待核对/);
    assert.ok(panel.textContent.includes('正式版本 1'));
    assert.match(panel.querySelector(`[aria-label="正式版本引用来源 ${publication.id}"]`).textContent,
      /证据范围或指纹未能核对/,'this fixture has a frozen reference but no verified source');
    assert.deepEqual(calls.filter(action => ['research_save', 'research_prepare', 'research_finish'].includes(action)),
      ['research_save', 'research_prepare', 'research_finish']);
  } finally { await app.close(); }
});

test('a saved research fact with a failed refresh warns against submitting it again', async () => {
  const catalog = '2'.repeat(32), entity = '3'.repeat(32);
  let reads = 0, saves = 0;
  let savedFact;
  const app = await mount(async request => {
    const base = { ...response(), securities: [{ catalog, instrument: entity, listing: 'c'.repeat(32), symbol: 'TEST', name: '隔离研究证券', currency: 'USD', venue: 'XNAS', kind: 'stock' }] };
    if (request.action === 'open') return base;
    if (request.action === 'research_view') {
      if (++reads === 3) throw new Error('隔离读取故障');
      return { ...base, research_view: { questions: [], scope: { owner: '1'.repeat(32), catalog, entity }, facts: savedFact ? [structuredClone(savedFact)] : [],
        report: { publications: [], latest_publication: null, candidates_pending: [], pending_evidence_ids: [], evidence_sets: [], decisions: [], input_fingerprint: '' } } };
    }
    if (request.action === 'research_save') { saves++; savedFact=structuredClone(request.fact); return base; }
    throw new Error(`unexpected finance action: ${request.action}`);
  });
  try {
    await click(app.container, '公司研究');
    const privateArchive = app.container.querySelector('[aria-label="身份私有研究档案"]');
    assert.ok(privateArchive, 'the normal research page exposes the private archive');
    await act(async () => privateArchive.querySelector('summary').click());
    const panel = privateArchive.querySelector('[aria-label="本地研究证据链"]');
    await input(panel.querySelector('select[aria-label="研究证券"]'), entity);
    await click(panel, '新建研究');
    const raw=JSON.stringify({kind:'candidate',fact:{id:'5'.repeat(32),scope:{owner:'1'.repeat(32),catalog,entity},title:'隔离研究'}});
    await input(panel.querySelector('textarea[aria-label="研究事实 JSON"]'), raw);
    await act(async () => [...panel.querySelectorAll('label')].find(label => label.textContent.includes('确认有本地存储展示权限'))?.querySelector('input').click());
    await click(panel, '保存研究事实');
    assert.ok(panel.textContent.includes('保存状态待核对'));
    assert.equal(panel.querySelector('[aria-label="研究事实 JSON"]').value,raw);
    assert.equal(saves, 1);
    assert.equal(button(panel, '保存研究事实').disabled, true);
    await click(panel,'核对研究事实保存状态');
    assert.equal(saves,1);
    assert.equal(panel.querySelector('[aria-label="研究事实 JSON"]').value,'');
    assert.doesNotMatch(panel.textContent, /保存状态待核对|仍无法核对/);
    assert.ok(panel.textContent.includes('隔离研究'));
  } finally { await app.close(); }
});

test('a frozen research version opens the journal, survives decision confirmation and rereads on reopen', async () => {
  const catalog = '2'.repeat(32), entity = '3'.repeat(32), thesisId = '4'.repeat(32), publicationId = '5'.repeat(32);
  const scope = { owner: '1'.repeat(32), catalog, entity };
  const security = { catalog, instrument: entity, listing: 'listing-1', symbol: 'TEST', currency: 'USD' };
  const listing = { id: 'listing-1', catalog, instrument: entity, revision: 1, currency: 'USD', venue: 'XNAS', timezone: 'America/New_York', periods: [{ symbol: 'TEST' }] };
  const publication = { id: publicationId, confirmed_ms: 1000, version: 1, frozen_candidate: {
    id: '6'.repeat(32), scope, thesis_id: thesisId, branch: 'main', title: '隔离正式研究',
    base_publication:null,created_ms:900,body:'合成冻结候选，仅验日志引用',time_horizon:'一年',
    value_drivers:['合成驱动'],assumptions:['合成假设'],risks:['来源待核对'],
    invalidation_conditions:['来源不成立'],catalysts:['合成催化'],monitoring_metrics:['来源状态'],
    author:{kind:'human',user_id:scope.owner},
    evidence:[{anchor:{evidence_id:'8'.repeat(32),fingerprint:'a'.repeat(64)},stance:'support'}],
  } };
  const reference = { kind: 'publication', fact: publication };
  const researchReport = { publications: [publication], latest_publication: publication, candidates_pending: [], pending_evidence_ids: [], evidence_sets: [], decisions: [], input_fingerprint: 'research-fixture' };
  const financial = { query: { currency: 'USD', at_ms: 2000, known_ms: 2000, market_offset: 0, market_max_age: 86400000, fx_max_age: 86400000 }, fingerprint: 'financial-fixture', total: null, status: 'unknown', rows: [{ account: account.id, label: account.label, currency: 'USD', cash: '150.25', holdings: null, converted_cash: null, converted_holdings: null, issues: [] }] };
  const sources = { financial, listing, position: null, trades: [], research: [reference], valuations: [], fingerprint: 'sources-fixture' };
  let saved = null, referenceAvailable = false;
  const calls = [];
  const view = () => ({ decisions: saved ? [saved] : [], links: [], summaries: [], coverage: [] });
  const transport = async request => {
    calls.push(request);
    const base = { ...response([account]), securities: [security] };
    if (request.action === 'open') return base;
    if (request.action === 'read') return { ...base, snapshot };
    if (request.action === 'research_view') return { ...base, research_view: { questions: [], scope, facts: [reference], report: researchReport } };
    if (request.action === 'valuation_view') {
      assert.deepEqual(request.selection, { catalog, entity });
      return { ...base, valuation_view: { scope, research: referenceAvailable ? [reference] : [], facts: [], calculations: [], reports: [] } };
    }
    if (request.action === 'typed_decision_listings') return { ...base, typed_decision_listings: [listing] };
    if (request.action === 'typed_decision_view') return { ...base, typed_decision_view: view() };
    if (request.action === 'typed_decision_prepare') {
      assert.deepEqual(request.draft.research_ids, [publicationId]);
      assert.equal(request.draft.account, account.id);
      assert.equal(request.draft.body.listing, listing.id);
      return { ...base, typed_decision_preview: { token: 'decision-token', prepared_ms: 2000, draft: request.draft, sources } };
    }
    if (request.action === 'typed_decision_finish') {
      assert.equal(request.token, 'decision-token');
      assert.equal(request.publish, true);
      saved = { id: '7'.repeat(32), root: '8'.repeat(32), version: 1, created_ms: 2000, author: scope.owner, draft: calls.findLast(call => call.action === 'typed_decision_prepare').draft, sources };
      return { ...base, typed_decision_frozen: saved, typed_decision_view: view() };
    }
    throw new Error(`unexpected finance action: ${request.action}`);
  };
  const app = await mount(transport);
  try {
    await click(app.container, '公司研究');
    const archive = app.container.querySelector('[aria-label="身份私有研究档案"]');
    await act(async () => archive.querySelector('summary').click());
    const research = archive.querySelector('[aria-label="本地研究证据链"]');
    await input(research.querySelector('select[aria-label="研究证券"]'), entity);
    await input(research.querySelector('select[aria-label="已有研究"]'), `${thesisId}:main`);
    await click(research, '按需编辑');
    await act(async () => [...research.querySelectorAll('details > summary')].find(summary => summary.textContent.includes('正式版本 1'))?.click());
    await click(research, '引用此正式版本写入投资日志');
    assert.equal(button(app.container, '投资日志与会议').getAttribute('aria-current'), 'page');
    const privateJournal = app.container.querySelector('[aria-label="身份私有投资日志"]');
    await act(async () => privateJournal.querySelector('summary').click());
    const journal = privateJournal.querySelector('[aria-label="类型化投资决定"]');
    assert.equal(journal.open, true);
    const decisionViewsBefore = calls.filter(call => call.action === 'typed_decision_view').length;
    await click(journal, '引用此正式研究建立决定草稿');
    assert.ok(journal.textContent.includes('指定正式研究已不可读或范围不符，未替换决定草稿'));
    assert.equal(calls.filter(call => call.action === 'typed_decision_view').length,
      decisionViewsBefore, 'stale research must not open a decision draft');
    referenceAvailable = true;
    await click(journal, '引用此正式研究建立决定草稿');
    assert.equal(journal.querySelector('select[aria-label="决定证券"]').value, entity);
    assert.equal(journal.querySelector(`input[aria-label="决定引用研究 ${publicationId}"]`).checked, true);
    await input(journal.querySelector('select[aria-label="决定账户"]'), account.id);
    await input(journal.querySelector('select[aria-label="决定上市线"]'), `${listing.id}:${listing.revision}`);
    await input(journal.querySelector('input[aria-label="快照UTC时差小时"]'), '0');
    await input(journal.querySelector('textarea[aria-label="决定标题"]'), '隔离投资决定');
    await input(journal.querySelector('textarea[aria-label="决定理由"]'), '本人核对正式研究后记录');
    await click(journal, '预览投资日志');
    assert.ok(journal.querySelector('[aria-label="类型化决定预览"]').textContent.includes(publicationId));
    await act(async () => journal.querySelector('input[aria-label="确认投资日志"]').click());
    await click(journal, '确认保存投资决定');
    assert.ok(journal.textContent.includes('隔离投资决定'));
    assert.deepEqual(saved.draft.research_ids, [publicationId]);
  } finally { await app.close(); }
  const reopened = await mount(transport);
  try {
    await click(reopened.container, '投资日志与会议');
    await click(reopened.container, '读取决定与执行关联');
    assert.ok(reopened.container.querySelector('[aria-label="类型化决定历史"]').textContent.includes('隔离投资决定'));
    assert.ok(reopened.container.querySelector('[aria-label="决定冻结研究证据"]').textContent.includes(publicationId));
    const researchReadsBeforeReturn=calls.filter(call=>call.action==='research_view').length;
    await act(async () => reopened.container.querySelector('[aria-label="决定版本 '+saved.id+'"] > summary').click());
    await act(async () => reopened.container.querySelector('[aria-label="决定冻结研究证据"] details > summary').click());
    await click(reopened.container, '在公司研究打开此正式版本');
    assert.equal(button(reopened.container, '公司研究').getAttribute('aria-current'), 'page');
    assert.ok(reopened.container.querySelector('[aria-label="冻结研究版本交接"]').textContent.includes(publicationId));
    assert.equal(calls.filter(call=>call.action==='research_view').length,researchReadsBeforeReturn,'navigation must not replace an unsaved research draft');
    await click(reopened.container, '读取此冻结研究版本');
    assert.deepEqual(calls.findLast(call => call.action === 'research_view').selection, { catalog, entity, thesis_id: thesisId, branch: 'main' });
    assert.ok(reopened.container.querySelector('[aria-label="身份私有研究档案"] [aria-label="本地研究证据链"]').textContent.includes('隔离正式研究'));
    assert.equal(calls.filter(call => call.action === 'typed_decision_finish').length, 1);
  } finally { await reopened.close(); }
});

test('notification and security-search controls open their current business destinations', async () => {
  const app = await mount(async () => response());
  try {
    await click(app.container, '打开提醒中心');
    assert.equal(button(app.container, '提醒中心').getAttribute('aria-current'), 'page');
    await click(app.container, '打开证券搜索');
    const navigation = app.container.querySelector('nav[aria-label="常用功能导航"]');
    assert.equal(button(navigation, '自选').getAttribute('aria-current'), 'page');
    assert.ok(app.container.querySelector('[aria-label="搜索添加自选"]'), 'top search opens the actual security search surface');
    assert.equal(app.container.querySelector('input[aria-label="查找功能入口"]'), null, 'retired function-search entry is not restored');
  } finally { await app.close(); }
});

test('AI execution setting persists an honest disabled state without claiming a live provider', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  let preferences = { revision: 0, feature_review: {}, hide_financial_data: false, report_currency: null, ai_execution_enabled: false };
  const saved = [];
  const render = async () => act(async () => root.render(h(InvestmentWorkspace, { ...props, preferences,
    onSavePreferences: async value => { preferences = { ...value, revision: value.revision + 1 }; saved.push(preferences); return preferences; },
  })));
  try {
    await render();
    await click(container, '设置');
    await click(container, 'AI与服务');
    const card = container.querySelector('[aria-label="AI 服务与模型"]');
    assert.equal(card.querySelector('[role="switch"]').getAttribute('aria-checked'), 'false');
    assert.doesNotMatch(card.textContent, /服务已连接|模型已验证/);
    await click(container, '允许 AI 分析');
    assert.equal(saved.at(-1)?.ai_execution_enabled, true);
    await render();
    await click(container, '允许 AI 分析');
    assert.equal(saved.at(-1)?.ai_execution_enabled, false);
    await render();
    assert.equal(card.querySelector('[role="switch"]').getAttribute('aria-checked'), 'false');
    assert.doesNotMatch(card.textContent, /服务已连接|模型已验证/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('identity privacy preference removes financial content from every route until saved reveal', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  let preferences = { revision: 3, feature_review: {}, hide_financial_data: true };
  const ledger = () => h('div', { 'aria-label': 'private finance fixture' }, '秘密金额 987654.32 USD');
  const onSavePreferences = async value => {
    preferences = { ...value, revision: value.revision + 1 };
    return preferences;
  };
  const render = async () => act(async () => root.render(h(InvestmentWorkspace, { ...props, sample: '样本秘密金额 111.22',
    engineering: h('div', null, '工程秘密金额 333.44'), ledger, preferences, onSavePreferences })));
  try {
    await render();
    assert.ok(!container.textContent.includes('987654.32'));
    assert.equal(container.querySelector('[aria-label="private finance fixture"]'), null);
    await click(container, '设置');
    assert.ok(!container.textContent.includes('987654.32'), 'settings must not reveal the hidden ledger');
    assert.ok(!container.textContent.includes('111.22'), 'sample text must not bypass the privacy curtain');
    assert.ok(!container.textContent.includes('333.44'), 'engineering content must not bypass the privacy curtain');
    assert.match(container.querySelector('[aria-label="隐私与显示"]')?.textContent ?? '', /已隐藏/);
    await click(container, '显示财务内容');
    await render();
    await click(container, '首页');
    assert.ok(container.textContent.includes('秘密金额 987654.32 USD'));
    await click(container, '设置');
    assert.equal(button(container, '隐藏财务内容').disabled, true, 'hiding must not silently discard unsaved finance drafts');
    assert.match(container.querySelector('[aria-label="隐私与显示"]')?.textContent ?? '', /未保存草稿.*丢弃/);
    await act(async () => container.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]').click());
    await click(container, '隐藏财务内容');
    await render();
    assert.equal(preferences.hide_financial_data, true);
    assert.ok(!container.textContent.includes('987654.32'));
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('failed privacy reveal keeps finance unmounted and reports that no setting was saved', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(InvestmentWorkspace, { ...props,
      ledger: () => h('div', null, '绝不能泄露 12345.67 USD'),
      preferences: { revision: 2, feature_review: {}, hide_financial_data: true },
      onSavePreferences: async () => { throw new Error('加密设置写入失败'); },
    })));
    await click(container, '设置');
    await click(container, '显示财务内容');
    assert.ok(!container.textContent.includes('12345.67'));
    assert.match(container.querySelector('[aria-label="隐私与显示"] [role="alert"]')?.textContent ?? '', /写入失败.*保存结果未确认/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('privacy hide with a mismatched receipt keeps the draft and reports uncertain save', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(InvestmentWorkspace, { ...props,
      ledger: () => h('input', { 'aria-label': '待保存财务输入', defaultValue: '当前草稿' }),
      preferences: { revision: 2, feature_review: {}, hide_financial_data: false },
      onSavePreferences: async value => ({ ...value, revision: 3, hide_financial_data: false }),
    })));
    const draft = container.querySelector('input[aria-label="待保存财务输入"]');
    await click(container, '设置');
    await act(async () => container.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]').click());
    await click(container, '隐藏财务内容');
    assert.ok(container.contains(draft));
    assert.equal(draft.value, '当前草稿');
    assert.match(container.querySelector('[aria-label="隐私与显示"] [role="alert"]')?.textContent ?? '', /回执与本次选择不一致.*未确认/);
    assert.doesNotMatch(container.querySelector('[aria-label="隐私与显示"]')?.textContent ?? '', /已保存：财务视图与其中的输出入口已隐藏/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('failed privacy hide keeps an unsaved finance draft mounted for retry', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(InvestmentWorkspace, { ...props,
      ledger: () => h('input', { 'aria-label': '未保存财务草稿', defaultValue: '未保存的账户说明' }),
      preferences: { revision: 2, feature_review: {}, hide_financial_data: false },
      onSavePreferences: async () => { throw new Error('加密设置写入失败'); },
    })));
    const draft = container.querySelector('input[aria-label="未保存财务草稿"]');
    await click(container, '设置');
    await act(async () => container.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]').click());
    await click(container, '隐藏财务内容');
    assert.ok(container.contains(draft), 'failed save must not unmount an unsaved draft');
    assert.equal(draft.value, '未保存的账户说明');
    assert.match(container.querySelector('[aria-label="隐私与显示"] [role="alert"]')?.textContent ?? '', /写入失败.*保存结果未确认/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('locking the vault clears financial forms even when retained behind another route', async () => {
  const app = await mount(async request => request.action === 'close'
    ? { ...response(), unlocked: false } : response());
  try {
    await click(app.container, '投资终端');
    const name = [...app.container.querySelectorAll('label')].find(label => label.textContent === '账户名称')?.querySelector('input');
    await input(name, '必须在锁定时清除的草稿');
    await click(app.container, '首页');
    await click(app.container, '锁定工作区');
    assert.ok(app.container.contains(name), 'an unsaved account draft needs an explicit lock decision');
    await click(app.container, '丢弃账务草稿并锁定工作区');
    assert.ok(!app.container.contains(name), 'locked vault must not retain a hidden sensitive form');
    assert.ok(app.container.textContent.includes('进入加密工作区'));
  } finally { await app.close(); }
});

test('feature review saves structured choices and uses the returned revision without losing the selection', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  let saved = null;
  const preferences = { revision: 0, feature_review: {} };
  try {
    await act(async () => root.render(h(FeatureReviewPanel, { preferences, disabled: false, onSave: async value => {
      saved = { ...value, revision: value.revision + 1 }; return saved;
    } })));
    assert.match(container.textContent, /文件确认回执不确定时须先核对原文件，旧持仓不再显示为当前结果/);
    assert.match(container.textContent, /目录刷新后旧来源的异步确认回执不再套用到同 ID 新原文/);
    await input(container.querySelector('select[aria-label="账户、导入与对账的审阅决定"]'), 'keep');
    await click(container, '保存功能审阅');
    assert.deepEqual(saved, { revision: 1, feature_review: { accounts_import: 'keep' } });
    assert.equal(container.querySelector('select[aria-label="账户、导入与对账的审阅决定"]').value, 'keep');
    assert.ok(container.querySelector('[role="status"]').textContent.includes('版本 1'));
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('failed preference save retains choices and never reports success', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  try {
    await act(async () => root.render(h(FeatureReviewPanel, {
      preferences: { revision: 0, feature_review: {} }, disabled: false,
      onSave: async () => { throw new Error('写入被拒绝'); },
    })));
    await input(container.querySelector('select[aria-label="基金的审阅决定"]'), 'adjust_entry');
    await click(container, '保存功能审阅');
    assert.equal(container.querySelector('select[aria-label="基金的审阅决定"]').value, 'adjust_entry');
    assert.ok(container.querySelector('[role="alert"]').textContent.includes('写入被拒绝'));
    assert.equal(container.querySelector('[role="status"]'), null);
    assert.equal(button(container, '保存功能审阅').disabled, false);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('concurrent preference revisions require explicit review rather than silently replacing a draft', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const onSave = async () => { throw new Error('must not save a stale revision'); };
  try {
    await act(async () => root.render(h(FeatureReviewPanel, { preferences: { revision: 1, feature_review: {} }, disabled: false, onSave })));
    await input(container.querySelector('select[aria-label="基金的审阅决定"]'), 'keep');
    await act(async () => root.render(h(FeatureReviewPanel, { preferences: { revision: 2, feature_review: { funds: 'defer' } }, disabled: false, onSave })));
    assert.equal(container.querySelector('select[aria-label="基金的审阅决定"]').value, 'keep');
    assert.equal(button(container, '保存功能审阅').disabled, true);
    assert.ok(container.querySelector('[role="alert"]').textContent.includes('另一操作更新'));
    await click(container, '放弃修改，使用最新已读设置');
    assert.equal(container.querySelector('select[aria-label="基金的审阅决定"]').value, 'defer');
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('settings reads the current identity vault receipt and locks the same vault', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    if (request.action === 'close') return { ...response(), unlocked: false, location: '' };
    return response();
  });
  try {
    await click(app.container, '设置');
    const status = app.container.querySelector('[aria-label="本地资料库状态"]');
    assert.ok(status, 'normal settings must expose the identity vault');
    assert.match(status.textContent, /已打开 · 可写/);
    assert.match(status.textContent, /fixture-vault/);
    await click(app.container, '锁定当前资料库');
    assert.equal(calls.filter(action => action === 'close').length, 1);
    assert.match(status.textContent, /已锁定/);
    assert.doesNotMatch(status.textContent, /fixture-vault/);
  } finally { await app.close(); }
});

test('settings creates a usable backup with recovery material before reporting success, then clears it on lock', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    if (request.action === 'backup') return { ...response(), backup: { id: 'fixture-backup', package_path: 'fixture-backup.nfzbkp' } };
    if (request.action === 'reveal_recovery') return { ...response(), recovery_code: 'fixture-secret-only-in-memory' };
    if (request.action === 'close') return { ...response(), unlocked: false, location: '' };
    return response();
  });
  try {
    await click(app.container, '设置');
    await click(app.container, '创建加密备份');
    assert.match(app.container.textContent, /fixture-backup\.nfzbkp/);
    assert.match(app.container.querySelector('[aria-label="当前身份加密备份"] [role="status"]').textContent, /已生成加密备份包及恢复材料/);
    assert.match(app.container.textContent, /恢复材料.*单独保管/);
    assert.equal(app.container.querySelector('input[aria-label="恢复材料"]').value, 'fixture-secret-only-in-memory');
    await click(app.container, '锁定当前资料库');
    assert.equal(app.container.querySelector('input[aria-label="恢复材料"]'), null);
    assert.ok(app.container.textContent.includes('从已有备份恢复并审阅'), 'recovery remains reachable when the vault is locked');
    assert.deepEqual(calls.filter(action => ['backup', 'reveal_recovery', 'close'].includes(action)), ['backup', 'reveal_recovery', 'close']);
  } finally { await app.close(); }
});

test('backup package without its recovery material stays visibly unusable and can retry the same package', async () => {
  const calls = [];
  let reveals = 0;
  const app = await mount(async request => {
    calls.push(request.action);
    if (request.action === 'backup') return { ...response(), backup: { id: 'fixture-backup', package_path: 'fixture-backup.nfzbkp' } };
    if (request.action === 'reveal_recovery') {
      if (++reveals === 1) throw new Error('synthetic transport failure');
      return { ...response(), recovery_code: 'fixture-secret-after-retry' };
    }
    return response();
  });
  try {
    await click(app.container, '设置');
    await click(app.container, '创建加密备份');
    const panel = app.container.querySelector('[aria-label="当前身份加密备份"]');
    assert.match(panel.querySelector('[role="status"]').textContent, /尚未取得恢复材料/);
    assert.match(panel.querySelector('[role="alert"]').textContent, /synthetic transport failure/);
    assert.equal(panel.querySelector('input[aria-label="恢复材料"]'), null);
    await click(app.container, '重新取出恢复材料');
    assert.match(panel.querySelector('[role="status"]').textContent, /已生成加密备份包及恢复材料/);
    assert.equal(panel.querySelector('input[aria-label="恢复材料"]').value, 'fixture-secret-after-retry');
    assert.deepEqual(calls.filter(action => ['backup', 'reveal_recovery'].includes(action)), ['backup', 'reveal_recovery', 'reveal_recovery']);
  } finally { await app.close(); }
});

test('backup response loss can recover the in-memory material without creating a second package', async () => {
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    if (request.action === 'backup') throw new Error('synthetic lost backup response');
    if (request.action === 'backup_materials') return { ...response(), backup_materials: [{ id: 'fixture-backup', package_path: 'fixture-backup.nfzbkp' }] };
    if (request.action === 'reveal_recovery') return { ...response(), recovery_code: 'fixture-code-from-original-backup' };
    return response();
  });
  try {
    await click(app.container, '设置');
    await click(app.container, '创建加密备份');
    assert.match(app.container.querySelector('[aria-label="当前身份加密备份"] [role="alert"]').textContent, /synthetic lost backup response/);
    await click(app.container, '查找待取恢复材料');
    assert.match(app.container.textContent, /fixture-backup\.nfzbkp/);
    await click(app.container, '取出这份备份的恢复材料');
    assert.equal(app.container.querySelector('input[aria-label="恢复材料"]').value, 'fixture-code-from-original-backup');
    assert.deepEqual(calls.filter(action => ['backup', 'backup_materials', 'reveal_recovery'].includes(action)), ['backup', 'backup_materials', 'reveal_recovery']);
  } finally { await app.close(); }
});

test('settings About shows build source and retains the vault on return to the account workspace', async () => {
  const calls = [];
  const app = await mount(async request => { calls.push(request.action); return response(); }, {
    buildInfo: { platform:'android', appVersion:'0.1.2', buildNumber:1002, gitCommit:'a'.repeat(40), buildEpochSeconds:String(Date.UTC(2026, 8, 28) / 1000) },
  });
  try {
    await click(app.container, '设置');
    await click(app.container, '关于');
    const about = app.container.querySelector('[aria-label="关于南枫智投"]');
    assert.ok(about);
    const headings = [...about.querySelectorAll('h2')].map(node => node.textContent);
    assert.deepEqual(headings, ['产品信息', '版本信息', '开发者信息']);
    assert.match(about.textContent, /平台Android版本0\.1\.2构建号1002/);
    assert.match(about.textContent, /构建基准 Commita{40}/);
    assert.equal(about.querySelector('time').getAttribute('datetime'),'2026-09-28T00:00:00.000Z');
    assert.match(about.textContent, /联系邮箱nanzhufeng\.studio@gmail\.com/);
    assert.equal(about.querySelector('textarea, details, [aria-label="本地健康自检与导出"]'),null);
    assert.ok(app.container.querySelector('.ledger-shell').closest('[hidden]'), 'vault should be retained but hidden');
    await click(app.container, '返回设置');
    await click(app.container, '投资终端');
    assert.ok(!app.container.querySelector('.ledger-shell').closest('[hidden]'), 'returning to the account route restores the retained ledger');
    assert.equal(calls.filter(action => action === 'open').length, 1, 'About navigation must not reopen the vault');
  } finally { await app.close(); }
});

test('settings reads actual local source and fund states without calling an archive a connection', async () => {
  const file = { id: 'source-1', name: 'synthetic.csv', parser: 'nanfeng-exchange-csv-v2', raw_sha256: 'fixture-sha',
    groups: [{ id: 'group-1', symbol: 'AAPL', venue: 'XNAS', currency: 'USD', lines: [2], source_account: '' }],
    document: { rows: [{}], issues: [], subtotal_lines: [], balances: [] } };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    const base = { ...response([account]), files: [file] };
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], files: [], platforms: [
      { platform: 'southern', configured: true, enabled: true, connected: false, verified: false, profile: { id: 'fund-1' } },
      ...['ccb', 'huaan', 'invesco_great_wall', 'gf'].map(platform => ({ platform, configured: false, enabled: false, connected: false, verified: false, profile: null })),
    ] } };
    if (request.action === 'file_receipt') {
      assert.equal(request.file_id, file.id);
      return { ...base, file_receipt: { file_id: file.id, review_id: 'review-1', commits: [{ imported: ['trade-1'], skipped: [] }] } };
    }
    if (request.action === 'cash_reports') return { ...base, cash_reports: [{ file_id: file.id, account: account.id,
      currency: 'USD', cutoff_ms: Date.parse('2026-09-03T00:00:00Z'), source: '归档来源行 4',
      raw_sha256: 'fixture-sha', status: { status: 'matched', derived: '799' } }] };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '设置');
    const panel = app.container.querySelector('[aria-label="数据源与账户状态"]');
    assert.ok(panel, 'settings should expose the current identity vault source inventory');
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.match(panel.textContent, /本地账户.*1/);
    assert.match(panel.textContent, /已归档文件.*1/);
    assert.match(panel.textContent, /synthetic\.csv/);
    assert.match(panel.textContent, /南方.*已配置.*未连接.*未验证/);
    assert.match(panel.textContent, /已归档 · 整文件确认回执待核对/);
    await click(panel, '核对确认回执');
    assert.match(panel.textContent, /已确认.*导入 1 条/);
    assert.match(panel.textContent, /历史现金核对.*USD.*799.*相符/);
    assert.match(panel.textContent, /不代表当前余额/);
    assert.ok(calls.includes('fund_view') && calls.includes('file_receipt') && calls.includes('cash_reports'));
    assert.ok(!calls.includes('file_confirm'), 'reading settings must never import the archived file');
  } finally { await app.close(); }
});

test('settings opens the exact saved source in the terminal without discarding another source draft', async () => {
  const first = { id: 'source-first', name: 'first.csv', parser: 'canonical', raw_sha256: 'sha-first',
    groups: [{ id: 'group-first', symbol: 'AAPL', venue: 'XNAS', currency: 'USD', lines: [2], source_account: 'BROKER' }],
    document: { rows: [{}], issues: [], subtotal_lines: [], balances: [] } };
  const second = { ...first, id: 'source-second', name: 'second.csv', raw_sha256: 'sha-second', groups: [] };
  const receipts = [];
  const app = await mount(async request => {
    const base = { ...response([account]), files: [first, second] };
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], files: [], platforms: [] } };
    if (request.action === 'file_receipt') { receipts.push(request.file_id); return { ...base, file_receipt: null }; }
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资终端');
    await input(app.container.querySelector('select[aria-label="已保存来源"]'), first.id);
    await input(app.container.querySelector('select[aria-label="账户映射 AAPL"]'), account.id);
    await click(app.container, '设置');
    const panel = app.container.querySelector('[aria-label="数据源与账户状态"]');
    await click(panel, '打开来源 second.csv');
    assert.equal(app.container.querySelector('button[aria-label="投资终端"]').getAttribute('aria-current'), 'page');
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, first.id,
      'the unsaved first-source mapping must remain until explicitly discarded');
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /切换到 second\.csv.*会丢弃/);
    assert.deepEqual(receipts, [first.id], 'settings navigation alone must not read or confirm the other source');
    await click(app.container, '丢弃草稿并切换来源');
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, second.id);
    assert.deepEqual(receipts, [first.id, second.id]);
  } finally { await app.close(); }
});

test('settings keeps confirmation status tied to the current source after a catalog refresh', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const source = raw_sha256 => ({ id: 'same-id', name: 'source.csv', parser: 'fixture-csv', raw_sha256,
    groups: [], document: { rows: [], issues: [], subtotal_lines: [], balances: [] } });
  const pending = [];
  const request = operation => operation.action === 'fund_view'
    ? Promise.resolve({ fund_view: { platforms: [] } })
    : new Promise(resolve => pending.push(resolve));
  const render = async file => act(async () => root.render(h(SourceSettingsPanel, {
    active: true, unlocked: true, accounts: [], files: [file], request,
  })));
  try {
    await render(source('old-hash'));
    await click(container, '核对确认回执');
    await render(source('new-hash'));
    await act(async () => pending[0]({ file_receipt: { file_id: 'same-id', review_id: 'old-source', commits: [{ imported: [{}], skipped: [] }] } }));
    assert.match(container.textContent, /整文件确认回执待核对/, 'a replaced source must not inherit its predecessor receipt');
    assert.doesNotMatch(container.textContent, /已确认 · 导入/);
    await click(container, '核对确认回执');
    await act(async () => pending[1]({ file_receipt: null }));
    assert.match(container.textContent, /已归档 · 未查得整文件确认回执/);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('settings keeps source confirmation unknown when its receipt response has no receipt field', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container);
  const file = { id: 'source-uncertain', name: 'uncertain.csv', parser: 'fixture-csv', raw_sha256: 'sha-uncertain',
    groups: [], document: { rows: [], issues: [], subtotal_lines: [], balances: [] } };
  let attempts = 0;
  const request = async operation => {
    if (operation.action === 'fund_view') return { fund_view: { platforms: [] } };
    if (operation.action === 'file_receipt') {
      attempts++;
      return attempts === 1 ? {} : { file_receipt: null };
    }
    return {};
  };
  try {
    await act(async () => root.render(h(SourceSettingsPanel, {
      active: true, unlocked: true, accounts: [], files: [file], request,
    })));
    await click(container, '核对确认回执');
    assert.match(container.textContent, /确认状态读取失败；可重试/);
    assert.doesNotMatch(container.textContent, /已归档 · 未查得整文件确认回执/);
    await click(container, '核对确认回执');
    assert.match(container.textContent, /已归档 · 未查得整文件确认回执/);
    assert.equal(attempts, 2);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('settings distinguishes whole-file receipts from independent cash confirmation', async () => {
  const file = { id:'activity-receipt-scope', name:'synthetic-activity.csv',
    parser:'ibkr-activity-statement-csv-v5', raw_sha256:'synthetic-activity-sha', groups:[],
    document:{rows:[],issues:[],subtotal_lines:[],balances:[],activity_cash_flows:[{line:8}]}};
  const calls = [];
  const app = await mount(async request => {
    calls.push(request.action);
    const base = {...response([account]), files:[file]};
    if (request.action === 'fund_view') return {...base,fund_view:{accounts:[],files:[],platforms:[]}};
    if (request.action === 'file_receipt') return {...base,file_receipt:null};
    return portfolioRead(request,base) ?? base;
  });
  try {
    await click(app.container,'设置');
    const panel=app.container.querySelector('[aria-label="数据源与账户状态"]');
    assert.ok(panel);
    await click(panel,'核对确认回执');
    assert.match(panel.textContent,/已归档 · 未查得整文件确认回执/);
    assert.match(panel.textContent,/现金明细的独立确认/);
    assert.doesNotMatch(panel.textContent,/仅归档 · 尚无确认回执/);
    assert.ok(!calls.some(action=>/confirm|preview|archive/.test(action)), 'receipt reads must not confirm cash or create a source');
  } finally { await app.close(); }
});

test('settings pages beyond the recent twenty sources and opens an exact older source', async () => {
  const source = (id, name) => ({ id, name, parser: 'nanfeng-exchange-csv-v2', raw_sha256: `sha-${id}`,
    groups: [], document: { rows: [], issues: [], subtotal_lines: [], balances: [] } });
  const recent = Array.from({ length: 20 }, (_, index) => source(`recent-${index}`, `recent-${index}.csv`));
  const older = source('older-source', 'older.csv');
  const calls = [];
  const app = await mount(async request => {
    calls.push([request.action, request.offset ?? request.file_id ?? null]);
    const base = { ...response([account]), files: recent };
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], files: [], platforms: [] } };
    if (request.action === 'file_sources') { assert.equal(request.offset, 20); return { ...base, file_page: [older] }; }
    if (request.action === 'file_source') { assert.equal(request.file_id, older.id); return { ...base, file: older }; }
    if (request.action === 'file_receipt') return { ...base, file_receipt: null };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '设置');
    const panel = app.container.querySelector('[aria-label="数据源与账户状态"]');
    assert.match(panel.textContent, /已加载来源.*20/);
    assert.doesNotMatch(panel.querySelector('.workspace-record-fields').textContent, /已归档文件/, 'twenty is only a page, not the total');
    await click(panel, '读取更早来源');
    assert.match(panel.textContent, /older\.csv/);
    assert.match(panel.textContent, /已加载来源.*21/);
    const olderRow = [...panel.querySelectorAll('.source-settings-row')].find(row => row.textContent.includes('older.csv'));
    await click(olderRow, '核对确认回执');
    assert.match(olderRow.textContent, /已归档 · 未查得整文件确认回执/);
    await click(panel, '打开来源 older.csv');
    assert.equal(app.container.querySelector('button[aria-label="投资终端"]').getAttribute('aria-current'), 'page');
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, older.id);
    assert.match(app.container.querySelector('[aria-label="文件导入与对账"]').textContent, /older\.csv/);
    assert.deepEqual(calls.filter(([action]) => ['file_sources', 'file_source'].includes(action)),
      [['file_sources', 20], ['file_source', older.id]]);
  } finally { await app.close(); }
});

test('an older source navigation rejects a different file returned by the vault', async () => {
  const source = (id, name) => ({ id, name, parser: 'nanfeng-exchange-csv-v2', raw_sha256: `sha-${id}`,
    groups: [], document: { rows: [], issues: [], subtotal_lines: [], balances: [] } });
  const recent = Array.from({ length: 20 }, (_, index) => source(`recent-${index}`, `recent-${index}.csv`));
  const older = source('older-source', 'older.csv');
  const app = await mount(async request => {
    const base = { ...response([account]), files: recent };
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], files: [], platforms: [] } };
    if (request.action === 'file_sources') return { ...base, file_page: [older] };
    if (request.action === 'file_source') return { ...base, file: source('wrong-source', 'wrong.csv') };
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '设置');
    const panel = app.container.querySelector('[aria-label="数据源与账户状态"]');
    await click(panel, '读取更早来源');
    await click(panel, '打开来源 older.csv');
    const flow = app.container.querySelector('[aria-label="文件导入与对账"]');
    assert.equal(app.container.querySelector('select[aria-label="已保存来源"]').value, '');
    assert.match(flow.textContent, /来源回执不匹配/);
    assert.doesNotMatch(flow.textContent, /wrong\.csv/);
  } finally { await app.close(); }
});

test('settings keeps failed source checks unknown and offers an in-place retry', async () => {
  const file = { id: 'source-error', name: 'unverified.csv', parser: 'nanfeng-exchange-csv-v2', groups: [], document: { rows: [], issues: [], subtotal_lines: [], balances: [] } };
  let receiptAttempts = 0;
  let fundAttempts = 0;
  let fundFails = true;
  const app = await mount(async request => {
    const base = { ...response([account]), files: [file] };
    if (request.action === 'fund_view') {
      fundAttempts++;
      if (fundFails) throw new Error('synthetic read failure');
      return { ...base, fund_view: { accounts: [], files: [], platforms: [
        { platform: 'southern', configured: true, enabled: true, connected: false, verified: false },
      ] } };
    }
    if (request.action === 'file_receipt') {
      receiptAttempts++;
      if (receiptAttempts === 1) throw new Error('synthetic receipt failure');
      return { ...base, file_receipt: null };
    }
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '设置');
    const panel = app.container.querySelector('[aria-label="数据源与账户状态"]');
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
    assert.match(panel.textContent, /基金状态读取失败/);
    assert.doesNotMatch(panel.textContent, /南方 · 未配置/, 'a read failure cannot be relabeled as an empty platform');
    const beforeRetry = fundAttempts;
    fundFails = false;
    await click(panel, '重试读取基金状态');
    assert.match(panel.textContent, /南方.*已配置.*未连接.*未验证/);
    assert.equal(fundAttempts, beforeRetry + 1);
    await click(panel, '核对确认回执');
    assert.match(panel.textContent, /确认状态读取失败；可重试/);
    await click(panel, '核对确认回执');
    assert.match(panel.textContent, /已归档 · 未查得整文件确认回执/);
    assert.equal(receiptAttempts, 2);
  } finally { await app.close(); }
});

test('settings preserves confirmed receipt when cash history read fails, then retries the exact source', async () => {
  const file = { id: 'source-cash-retry', name: 'cash.csv', parser: 'nanfeng-exchange-csv-v2', raw_sha256: 'cash-sha',
    groups: [], document: { rows: [], issues: [], subtotal_lines: [], balances: [] } };
  let cashAttempts = 0;
  const app = await mount(async request => {
    const base = { ...response([account]), files: [file] };
    if (request.action === 'fund_view') return { ...base, fund_view: { accounts: [], files: [], platforms: [] } };
    if (request.action === 'file_receipt') return { ...base, file_receipt: { file_id: file.id, review_id: 'review-cash',
      commits: [{ imported: ['trade-1'], skipped: [] }] } };
    if (request.action === 'cash_reports') {
      cashAttempts++;
      if (cashAttempts === 1) throw new Error('synthetic history read failure');
      return { ...base, cash_reports: [{ file_id: file.id, account: account.id, currency: 'USD',
        source: '归档来源行 4', raw_sha256: file.raw_sha256, cutoff_ms: Date.parse('2026-09-03T00:00:00Z'),
        status: { status: 'difference', derived: '799', stated: '800', difference: '-1' } }] };
    }
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '设置');
    const panel = app.container.querySelector('[aria-label="数据源与账户状态"]');
    await click(panel, '核对确认回执');
    assert.match(panel.textContent, /已确认.*导入 1 条/);
    assert.match(panel.textContent, /历史现金核对读取失败/);
    assert.doesNotMatch(panel.textContent, /尚无历史现金核对记录/);
    await click(panel, '核对确认回执');
    assert.match(panel.textContent, /历史现金核对.*USD.*799.*差额 -1/);
    assert.equal(cashAttempts, 2);
  } finally { await app.close(); }
});

test('a linked decision execution opens the exact current ledger trade and verified source', async () => {
  const trade = { id: 'trade-1', reverses: null, instrument: 'security-1', side: 'sell',
    quantity: '2', execution_price: '100', fee: '1', tax: '0', trade_ms: 1000,
    settlement_ms: 2000, source_version: 'v1' };
  const ledgerSnapshot = { ...snapshot, as_of_ms: 3000, trades: [trade],
    securities: [{ instrument: 'security-1', symbol: 'AAPL' }],
    trade_sources: { 'trade-1': 'statement.csv · 原始第42行 · REF-1 · SHA256 abc123 · v1' } };
  const decision = { id: 'decision-1', root: 'decision-root', version: 1,
    created_ms: 1000, author: 'synthetic', draft: { account: account.id, decision_ms: null,
      body: { title: 'Original sell decision', stage: 'decision', action: 'sell',
        currency: 'USD', validation_ms: 3000, confidence: 50 } },
    sources: { financial: { query: { at_ms: 1000, known_ms: 1000,
      market_offset: 0, market_max_age: 86400000, fx_max_age: 86400000 }, rows: [] },
      listing: { venue: 'XNAS', currency: 'USD', revision: 1, timezone: 'America/New_York' },
      position: null, trades: [], research: [], valuations: [], fingerprint: 'fixture' } };
  const link = { saved: { id: 'link-1', created_ms: 1100, preview: { draft: {
    decision_id: decision.id, kind: { kind: 'attach', trade_ids: [trade.id] },
    reason: 'Synthetic association', retrospective: false, purchase_tranche: null,
  } } }, withdrawn: false, original: null, current: null, issues: [],
    trades: [{ source: { trade, proof: 'statement.csv · 原始第42行' }, financially_active: true }] };
  const calls = [];
  const app = await mount(async request => {
    calls.push(request);
    const base = response([account]);
    if (request.action === 'typed_decision_view') return { ...base,
      typed_decision_view: { decisions: [decision], links: [link], summaries: [], coverage: [] } };
    if (request.action === 'read') {
      assert.equal(request.account, account.id);
      return { ...base, snapshot: ledgerSnapshot };
    }
    return portfolioRead(request, base) ?? base;
  });
  try {
    await click(app.container, '投资日志与会议');
    const privateJournal = app.container.querySelector('[aria-label="身份私有投资日志"]');
    await act(async () => privateJournal.querySelector('summary').click());
    const journal = privateJournal.querySelector('[aria-label="类型化投资决定"]');
    await click(journal, '读取决定与执行关联');
    const association = journal.querySelector('[aria-label="执行关联 link-1"]');
    assert.ok(association);
    association.open = true;
    await click(association, '打开原成交 trade-1');
    const source = app.container.querySelector('[aria-label="原成交来源 trade-1"]');
    assert.ok(source, 'exact ledger source card opens on holdings');
    assert.match(source.textContent, /statement\.csv.*原始第42行.*SHA256 abc123/s);
    assert.equal(button(app.container, '投资终端').getAttribute('aria-current'), 'page');
    assert.ok(calls.some(item => item.action === 'read' && item.account === account.id));
  } finally { await app.close(); }
});
