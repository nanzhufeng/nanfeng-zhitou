import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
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
const { FileFlow } = await server.ssrLoadModule('/src/FileFlow.tsx');
const { ActivityCashCompare } = await server.ssrLoadModule('/src/ActivityCashCompare.tsx');
const shaText=text=>createHash('sha256').update(text).digest('hex');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('file mapping recovery checks the archive, mapping revision and original confirmation receipt', async () => {
  const group = { id: 'group-a', source_account: 'BROKER-A', symbol: 'AAA', venue: 'XNYS', currency: 'USD', lines: [2] };
  const file = { id: 'file-a', name: 'synthetic.csv', raw_sha256: 'sha-a', parser: 'nanfeng-csv-v2', groups: [group], document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const account = { id: 'account-a', currency: 'USD', label: '合成账户' };
  const security = { listing: 'listing-a', instrument: 'instrument-a', symbol: 'AAA', currency: 'USD', revision: 1, name: '合成证券', venue: 'XNYS', kind: 'stock' };
  const draft = { fileId: file.id, source: JSON.stringify({ id: file.id, raw_sha256: file.raw_sha256, parser: file.parser, groups: file.groups }), mappings: [{ group: group.id, account: account.id, accountCurrency: 'USD', listing: security.listing, instrument: security.instrument, securityCurrency: 'USD', securityRevision: 1 }] };
  for (const scenario of [
    { name: 'changed archived bytes', files: [{ ...file, raw_sha256: 'sha-b' }], receipt: null, reads: 0 },
    { name: 'revised security identity', securities: [{ ...security, revision: 2 }], receipt: null, reads: 0 },
    { name: 'changed account currency', accounts: [{ ...account, currency: 'HKD' }], receipt: null, reads: 0 },
    { name: 'an already confirmed source', receipt: { file_id: file.id, review_id: 'review-a', commits: [] }, reads: 1 },
    { name: 'a malformed receipt state', receipt: false, reads: 1 },
    { name: 'an interrupted receipt read', reject: true, reads: 1 },
  ]) {
    const calls = [], restored = [];
    const host = document.createElement('div'); document.body.append(host);
    const root = createRoot(host);
    try {
      await act(async () => { root.render(h(FileFlow, { accounts: scenario.accounts ?? [account], securities: scenario.securities ?? [security], files: scenario.files ?? [file], restoreRecoveryDraft: draft, onRecoveryDraftRestored: value => restored.push(value), request: async operation => { calls.push(operation.action); if (operation.action === 'file_receipt') { if (scenario.reject) throw Error('合成回执中断'); return { file_receipt: scenario.receipt }; } throw Error(`unexpected ${operation.action}`); } })); await new Promise(resolve => setTimeout(resolve, 20)); });
      assert.deepEqual(restored, [false], scenario.name);
      assert.equal(calls.filter(action => action === 'file_receipt').length, scenario.reads, scenario.name);
      assert.equal(host.querySelector('[aria-label="账户映射 AAA"]')?.value ?? '', '', scenario.name);
      assert.ok(!calls.some(action => ['file_prepare', 'file_confirm'].includes(action)), scenario.name);
    } finally { await act(async () => root.unmount()); host.remove(); }
  }
});

test('a catalog refresh cannot silently rebind an unfinished file mapping to new source bytes', async () => {
  const file = { id: 'file-a', name: 'synthetic.csv', raw_sha256: 'sha-a', parser: 'nanfeng-csv-v2', groups: [{ id: 'group-a', source_account: 'BROKER-A', symbol: 'AAA', venue: 'XNYS', currency: 'USD', lines: [2] }], document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const account = { id: 'account-a', currency: 'USD', label: '合成账户' };
  const security = { listing: 'listing-a', instrument: 'instrument-a', symbol: 'AAA', currency: 'USD', revision: 1, name: '合成证券', venue: 'XNYS', kind: 'stock' };
  const drafts = [], calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const request = async operation => { calls.push(operation.action); if (operation.action === 'file_receipt') return { file_receipt: null }; throw Error(`unexpected ${operation.action}`); };
  const render = async source => act(async () => { root.render(h(FileFlow, { accounts: [account], securities: [security], files: [source], request, onRecoveryDraftChange: draft => drafts.push(draft) })); await new Promise(resolve => setTimeout(resolve, 10)); });
  const choose = async (label, value) => act(async () => { const select = host.querySelector(`[aria-label="${label}"]`); assert.ok(select); select.value = value; select.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 10)); });
  try {
    await render(file);
    await choose('已保存来源', file.id);
    await choose('账户映射 AAA', account.id);
    await choose('证券映射 AAA', security.listing);
    assert.ok(drafts.at(-1)?.source.includes('sha-a'));
    await render({ ...file, raw_sha256: 'sha-b' });
    assert.ok(drafts.at(-1)?.source.includes('sha-a'), 'the old source identity remains frozen');
    assert.equal([...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览'))?.disabled, true);
    assert.match(host.textContent, /旧草稿不可预览/);
    assert.ok(!calls.includes('file_prepare'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('an omitted confirmation receipt cannot unlock a failed file confirmation retry', async () => {
  const group = { id: 'group-a', source_account: 'BROKER-A', symbol: 'AAA', venue: 'XNYS', currency: 'USD', lines: [2] };
  const file = { id: 'file-a', name: 'synthetic.csv', raw_sha256: 'sha-a', parser: 'nanfeng-csv-v2', groups: [group], document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const account = { id: 'account-a', currency: 'USD', label: '合成账户' };
  const security = { listing: 'listing-a', instrument: 'instrument-a', symbol: 'AAA', currency: 'USD', revision: 1, name: '合成证券', venue: 'XNYS', kind: 'stock' };
  const review = { id: 'review-a', file, groups: [{ mapping: { group: group.id, account: account.id, listing: security.listing }, batch_id: 'batch-a', source_lines: [2], preview: { issues: [], rows: [{ row: { id: 'candidate-a', line: 2, value: null, issues: [] }, status: 'new' }] } }] };
  const calls = [];
  let receiptResponse = {};
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const button = label => [...host.querySelectorAll('button')].find(item => item.textContent.includes(label));
  const choose = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`); assert.ok(control); control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
  try {
    const request = async operation => {
      calls.push(operation.action);
      if (operation.action === 'file_receipt') return calls.filter(action => action === 'file_receipt').length === 1 ? { file_receipt: null } : receiptResponse;
      if (operation.action === 'file_prepare') return { file_review: review };
      if (operation.action === 'file_confirm') throw Error('合成确认回包中断');
      throw Error(`unexpected ${operation.action}`);
    };
    const render = async source => act(async () => root.render(h(FileFlow, { accounts: [account], securities: [security], files: [source], request })));
    await render(file);
    await choose('已保存来源', file.id);
    await choose('账户映射 AAA', account.id);
    await choose('证券映射 AAA', security.listing);
    await act(async () => { button('生成整文件预览').click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    await act(async () => { const input = host.querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '合成逐行核对'); input.dispatchEvent(new Event('input', { bubbles: true })); });
    await act(async () => { const checkbox = host.querySelector('.review-check input'); checkbox.click(); });
    await act(async () => { button('确认整文件写入').click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(calls.filter(action => action === 'file_confirm').length, 1);
    assert.equal(host.querySelector('[aria-label="第2行决定"]').disabled, true, 'submitted row decisions stay frozen while confirmation is unknown');
    assert.equal(host.querySelector('[aria-label="文件审阅理由"]').disabled, true);
    await act(async () => { button('读取文件确认回执').click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(button('确认整文件写入').disabled, true, 'missing field is an unknown result, not a proven empty receipt');
    assert.match(host.textContent, /确认结果尚不确定/);
    receiptResponse = { file_receipt: false };
    await act(async () => { button('读取文件确认回执').click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.match(host.textContent, /确认结果尚不确定/, 'a malformed receipt cannot prove absence');
    receiptResponse = { file_receipt: null };
    await act(async () => { button('读取文件确认回执').click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.match(host.textContent, /未发现此文件确认回执/);
    assert.equal(button('确认整文件写入').disabled, true, 'explicit empty receipt still requires a new human confirmation');
    assert.equal(host.querySelector('[aria-label="第2行决定"]').disabled, false, 'decisions may be reviewed after an explicit empty receipt');
    await render({ ...file, raw_sha256: 'sha-b' });
    await act(async () => { host.querySelector('.review-check input').click(); });
    assert.equal(button('确认整文件写入').disabled, true, 'a changed archived source must not revive the old preview');
    assert.equal(calls.filter(action => action === 'file_confirm').length, 1);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a changed new preview cannot inherit row decisions from a recovered file draft', async () => {
  const group = { id: 'group-a', source_account: 'BROKER-A', symbol: 'AAA', venue: 'XNYS', currency: 'USD', lines: [2] };
  const file = { id: 'file-a', name: 'synthetic.csv', raw_sha256: 'sha-a', parser: 'nanfeng-csv-v2', groups: [group], document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const account = { id: 'account-a', currency: 'USD', label: '合成账户' };
  const security = { listing: 'listing-a', instrument: 'instrument-a', symbol: 'AAA', currency: 'USD', revision: 1, name: '合成证券', venue: 'XNYS', kind: 'stock' };
  const review = (line, serial) => ({ id: `review-${serial}`, file, groups: [{ mapping: { group: group.id, account: account.id, listing: security.listing }, batch_id: `batch-${serial}`, source_lines: [line], preview: { issues: [], rows: [{ row: { id: `candidate-${serial}`, line, value: null, issues: [] }, status: 'new' }] } }] });
  const host = document.createElement('div'); document.body.append(host);
  const choose = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`); assert.ok(control, label); control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
  const click = async label => act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes(label)); assert.ok(button, label); button.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
  const drafts = [], restored = [], calls = [];
  let root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [account], securities: [security], files: [file], onRecoveryDraftChange: draft => drafts.push(draft), request: async operation => {
      if (operation.action === 'file_receipt') return { file_receipt: null };
      if (operation.action === 'file_prepare') return { file_review: review(2, 1) };
      throw Error(`unexpected ${operation.action}`);
    } })));
    await choose('已保存来源', file.id);
    await choose('账户映射 AAA', account.id);
    await choose('证券映射 AAA', security.listing);
    await click('生成整文件预览');
    await choose('第2行决定', 'skip');
    await act(async () => { const input = host.querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '原逐行核对理由'); input.dispatchEvent(new Event('input', { bubbles: true })); });
    const saved = drafts.at(-1);
    assert.ok(saved?.review?.signature);
    await act(async () => root.unmount());
    root = createRoot(host);
    await act(async () => { root.render(h(FileFlow, { accounts: [account], securities: [security], files: [file], restoreRecoveryDraft: saved, onRecoveryDraftRestored: value => restored.push(value), request: async operation => {
      calls.push(operation.action);
      if (operation.action === 'file_receipt') return { file_receipt: null };
      if (operation.action === 'file_prepare') return { file_review: review(3, 2) };
      throw Error(`unexpected ${operation.action}`);
    } })); await new Promise(resolve => setTimeout(resolve, 10)); });
    assert.deepEqual(restored, [true]);
    assert.deepEqual(calls, ['file_receipt'], 'recovery must not prepare or confirm automatically');
    await click('生成整文件预览');
    assert.equal(host.querySelector('[aria-label="第3行决定"]')?.value, 'import');
    assert.equal(host.querySelector('[aria-label="文件审阅理由"]')?.value, '');
    assert.match(host.textContent, /旧决定和理由未回填/);
    assert.equal(host.querySelector('.review-check input')?.checked, false);
    assert.ok(!calls.includes('file_confirm'));
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('confirmed activity source account preselects its exact local cash owner',async()=>{
  const file={id:'activity-owner',name:'activity.csv',raw_sha256:'synthetic-owner-hash',activity_source_account:'U_SYN',
    document:{activity_settled_cash:[{line:11,currency:'USD',total:'110',securities:'110',futures:'0'}]}};
  const calls=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(ActivityCashCompare,{file,accounts:[{id:'a',label:'原账户',currency:'USD'},{id:'b',label:'另一账户',currency:'USD'}],revision:1,
      request:async operation=>{calls.push(operation);if(operation.action==='activity_cash_mapping')return {activity_cash_mapping:{source_account:'U_SYN',currency:'USD',account:'a'}};throw Error(`unexpected ${operation.action}`)}})));
    await act(async()=>{const select=host.querySelector('[aria-label="报表现金来源行"]');select.value='11';select.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0));});
    assert.deepEqual(calls,[{action:'activity_cash_mapping',source_account:'U_SYN',currency:'USD'}]);
    assert.equal(host.querySelector('[aria-label="活动报表现金对账账户"]').value,'a');
    assert.match(host.textContent,/已由成交或现金确认归属本地账户 原账户/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('confirmed cross-format broker owner is visible and preselected for Flex preview without creating a draft',async()=>{
  const file={id:'flex-owner',name:'flex.csv',raw_sha256:'synthetic-flex-hash',parser:'ibkr-trade-confirmation-flex-csv-v3',
    groups:[{id:'group-a',source_account:'U_SYN',symbol:'ABC',venue:'XNYS',currency:'USD',lines:[2]}],
    document:{issues:[],subtotal_lines:[],balances:[],rows:[{}]}};
  const accounts=[{id:'a',label:'已确认账户',currency:'USD'},{id:'b',label:'另一账户',currency:'USD'}];
  const securities=[{listing:'listing-abc',symbol:'ABC',name:'ABC',currency:'USD',venue:'XNYS',kind:'stock'}];
  const review={id:'review-a',file,groups:[{mapping:{group:'group-a',account:'a',listing:'listing-abc'},batch_id:'batch-a',source_lines:[2],preview:{issues:[],rows:[]}}]};
  const calls=[],drafts=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(FileFlow,{accounts,securities,files:[file],onDraftStateChange:state=>{drafts.push(state)},request:async operation=>{
      calls.push(operation);
      if(operation.action==='file_receipt')return {file_receipt:null};
      if(operation.action==='activity_cash_mapping')return {activity_cash_mapping:{source_account:'U_SYN',currency:'USD',account:'a'}};
      if(operation.action==='file_prepare')return {file_review:review};
      throw Error(`unexpected ${operation.action}`);
    }})));
    await act(async()=>{const control=host.querySelector('[aria-label="已保存来源"]');control.value=file.id;control.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0));});
    assert.deepEqual(calls.filter(call=>call.action==='activity_cash_mapping'),[{action:'activity_cash_mapping',source_account:'U_SYN',currency:'USD'}]);
    assert.equal(host.querySelector('[aria-label="账户映射 ABC"]').value,'a');
    assert.match(host.textContent,/已确认的同源成交或现金归属：已确认账户/);
    assert.equal(drafts.at(-1)?.dirty,false,'read-only recommendation alone must not create an unsaved draft');
    await act(async()=>{const control=host.querySelector('[aria-label="证券映射 ABC"]');control.value='listing-abc';control.dispatchEvent(new Event('change',{bubbles:true}));});
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('生成整文件预览')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.deepEqual(calls.find(call=>call.action==='file_prepare'),{action:'file_prepare',file_id:file.id,mappings:[{group:'group-a',account:'a',listing:'listing-abc'}]});
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'));
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('IBKR Chinese activity is archived as section inventory without a trade confirmation path', async () => {
  const calls = [];
  const handoffs = [];
  const comparisons = [];
  const activity = { id: 'activity-1', name: 'activity.csv', raw_sha256: shaText('交易,Header,Kind\n交易,Order,Order\n'), parser: 'ibkr-activity-statement-csv-v4', groups: [],
    document: { issues: ['IBKR中文活动报表已按分节只读归档；不能确认入账。'], subtotal_lines: [], balances: [], rows: [],
      activity_sections: [{ name: '交易', first_line: 2, header_rows: 1, order_rows: 0, data_rows: 2, subtotal_rows: 1, total_rows: 0, other_rows: 0, order_aggregate_rows: 2 }],
      activity_positions: [{ line: 8, asset_class: '股票', currency: 'USD', symbol: 'ABC', quantity: '2' }], activity_position_unreadable_rows: 0,
      activity_settled_cash: [{line:11,currency:'HKD',total:'100',securities:'100',futures:'0'},{line:12,currency:'USD',total:'200',securities:'200',futures:'0'}],activity_settled_cash_unreadable_rows:0 } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [{id:'account-1',label:'Synthetic USD',currency:'USD'}], securities: [], files: [], onOpenHoldingSource: file => handoffs.push(file), request: async operation => {
      calls.push(operation.action);
      if (operation.action === 'file_archive_activity') return { file: activity, file_receipt: null };
      if (operation.action === 'activity_cash_compare') {comparisons.push(operation);return {activity_cash_comparison:{file_id:activity.id,source_name:activity.name,source_line:12,source_account:'U_SYN',source_report_date:'20260927',account:'account-1',currency:'USD',cutoff_ms:1790503200000,offset_minutes:0,raw_sha256:activity.raw_sha256,source_total:'200',mapping_evidence:'synthetic mapping',status:{status:'matched',derived:'200'}}};}
      throw new Error(`unexpected ${operation.action}`);
    } })));
    const input = host.querySelector('[aria-label="选择 IBKR 中文活动报表只读归档"]');
    assert.ok(input, 'activity inventory has a separate no-policy entry');
    const file = new window.File(['交易,Header,Kind\n交易,Order,Order\n'], 'activity.csv', { type: 'text/csv' });
    await act(async () => { Object.defineProperty(input, 'files', { configurable: true, value: [file] });
      input.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.deepEqual(calls, ['file_archive_activity']);
    assert.deepEqual([...host.querySelector('[aria-label="活动报表分节清单"] tbody tr').querySelectorAll("td")].map(cell=>cell.textContent),["交易","2","1","2","0","2","1","0","0"],"the Chinese section table preserves every original record count");
    assert.match(host.textContent, /报表原文未平仓持仓.*ABC.*2/s);
    assert.match(host.textContent, /报表原文期末已结算现金.*HKD.*100.*USD.*200/s);
    assert.match(host.textContent, /本表本身不代表账本相符/);
    assert.ok(host.querySelector('[aria-label="活动报表现金只读比较"]'),'source cash must have a separate exact-account comparison path');
    assert.equal(host.querySelector('[aria-label="对账账户"]'),null,'unconfirmed activity inventory must not offer the confirmed-file cash-check action');
    assert.match(host.textContent, /不是当前账本持仓/);
    await act(async () => { const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes('使用此归档核对持仓')); assert.ok(button); button.click(); });
    assert.deepEqual(handoffs.map(file=>file.id), [activity.id]);
    assert.deepEqual(calls, ['file_archive_activity'], 'handoff must not reupload or submit a trade');
    assert.equal([...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览'))?.disabled, true);
    const setSelect=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));});
    const setInput=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new Event('input',{bubbles:true}));});
    await setSelect('报表现金来源行','12');
    await setSelect('活动报表现金对账账户','account-1');
    await setInput('活动报表现金当地截止时点','2026-09-27T10:00');
    await setInput('活动报表现金 UTC 偏移','0');
    await setInput('活动报表现金核对依据','synthetic mapping');
    await act(async()=>{const confirmation=host.querySelector('[aria-label="活动报表现金只读比较"] input[type="checkbox"]');assert.ok(confirmation);confirmation.click();});
    await act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes('只读比较原币现金'));assert.ok(button);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.deepEqual(comparisons,[{action:'activity_cash_compare',file_id:activity.id,source_line:12,account:'account-1',cutoff_ms:1790503200000,offset_minutes:0,mapping_evidence:'synthetic mapping'}]);
    assert.match(host.textContent,/所选条件下数值一致（不证明完整）/);
    await setInput('活动报表现金当地截止时点','2026-09-27T11:00');
    assert.doesNotMatch(host.textContent,/所选条件下数值一致（不证明完整）/,'changed cutoff must invalidate the previous result');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('V5 activity deposit details stay visible as source candidates while summary rows cannot be confirmed', async () => {
  const source = { id:'activity-v5', name:'activity.csv', raw_sha256:shaText('synthetic'), parser:'ibkr-activity-statement-csv-v5', groups:[],
    document:{issues:['IBKR中文活动报表已按分节只读归档；交易段 Data 行中的 Order 是聚合订单，不是带独立成交 ID 的执行。持仓、现金及表现段各有独立口径；尚不能确认入账。'],subtotal_lines:[],balances:[],rows:[],activity_sections:[{name:'未平仓持仓',first_line:2,header_rows:1,order_rows:0,data_rows:1,subtotal_rows:0,total_rows:0,other_rows:0},{name:'存款和取款',first_line:4,header_rows:1,order_rows:0,data_rows:3,subtotal_rows:0,total_rows:0,other_rows:0}],activity_positions:[{line:3,asset_class:'股票',currency:'USD',symbol:'ABC',quantity:'2'}],activity_position_unreadable_rows:0,activity_settled_cash:[],activity_cash_flows:[{line:5,currency:'USD',settlement_date:'2026-01-02',description:'合成入金',amount:'100.00'},{line:6,currency:'USD',settlement_date:'2026-01-03',description:'合成出金',amount:'-25'}],activity_cash_flow_summary_rows:1,activity_cash_flow_unreadable_rows:0,activity_cash_flow_summary_lines:[7]} };
  const operations=[];
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(FileFlow,{accounts:[],securities:[],files:[],request:async operation=>{operations.push(operation.action);if(operation.action==='file_archive_activity')return {file:source,file_receipt:null};throw new Error(`unexpected ${operation.action}`);}})));
    await act(async()=>{const input=host.querySelector('[aria-label="选择 IBKR 中文活动报表只读归档"]');Object.defineProperty(input,'files',{configurable:true,value:[new window.File(['synthetic'],'activity.csv',{type:'text/csv'})]});input.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0));});
    const preview=host.querySelector('[aria-label="活动报表存取款来源候选"]');assert.ok(preview);
    assert.match(host.textContent,/报表原文未平仓持仓.*ABC.*2/s,'V5 source positions must be visible on the archived source page');
    assert.match(host.textContent,/聚合交易不能作为逐笔成交确认.*存取款明细须独立预览确认/s);
    assert.doesNotMatch(host.textContent,/尚不能确认入账/,'frozen V5 parser wording must not misrepresent the now-available cash path');
    assert.match(preview.textContent,/来源行 5.*2026-01-02.*100\.00.*来源行 6.*2026-01-03.*-25/s);
    assert.match(preview.textContent,/1 行汇总.*不作为现金事件/);
    assert.notEqual([...host.querySelectorAll('button')].find(button=>button.textContent.includes('确认整文件写入'))?.disabled,false);
    assert.deepEqual(operations,['file_archive_activity']);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('an activity cash draft protects its archived source until explicitly discarded',async()=>{
  const source={id:'cash-source-a',name:'first.csv',raw_sha256:'hash-a',parser:'ibkr-activity-statement-csv-v5',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[],activity_cash_flows:[{line:8,currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10'}]}};
  const next={...source,id:'cash-source-b',name:'second.csv',raw_sha256:'hash-b'};
  const preview={token:'cash-review-a',file_id:source.id,raw_sha256:source.raw_sha256,source_line:8,source_account:'U_SYN',source_report_date:'20260927',account:'account-1',currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10',effective_ms:1790503200000,offset_minutes:0,mapping_evidence:'synthetic mapping',before_cash:'100',projected_cash:'110',possible_duplicate_events:[]};
  const calls=[],drafts=[];
  let cashCancellationMatches=false;
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(FileFlow,{accounts:[{id:'account-1',label:'Synthetic USD',currency:'USD'}],securities:[],files:[source,next],onDraftStateChange:state=>{drafts.push(state)},request:async operation=>{calls.push(operation);if(operation.action==='file_receipt')return {file_receipt:null};if(operation.action==='activity_cash_import_preview')return {activity_cash_import_preview:preview};if(operation.action==='activity_cash_import_cancel')return {activity_cash_import_cancelled:cashCancellationMatches?preview.token:'another-token'};throw new Error(`unexpected ${operation.action}`);}})));
    const choose=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0));});
    const input=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new Event('input',{bubbles:true}));});
    await choose('已保存来源',source.id);
    await choose('存取款来源行','8');
    await choose('存取款本地账户','account-1');
    await input('存取款来源当地时点','2026-09-27T10:00');
    await input('存取款 UTC 偏移','0');
    await input('存取款映射依据','synthetic mapping');
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('生成存取款预览')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.ok(host.querySelector('[aria-label="存取款确认预览"]'));
    assert.equal(drafts.at(-1)?.dirty,true,'cash draft must reach the workspace close guard');
    await choose('已保存来源',next.id);
    assert.match(host.textContent,/当前文件草稿尚未确认.*丢弃草稿并切换来源/s);
    assert.match(host.textContent,/first\.csv/,'the original source remains selected');
    assert.equal(calls.filter(item=>item.action==='file_receipt').length,1,'the next source must not be opened before an explicit discard');
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('丢弃草稿并切换来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.ok(host.querySelector('[aria-label="存取款确认预览"]'),'mismatched cancellation must not discard the original cash candidate');
    assert.equal(calls.filter(item=>item.action==='file_receipt').length,1);
    cashCancellationMatches=true;
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('丢弃草稿并切换来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.match(host.textContent,/second\.csv/);
    assert.equal(calls.filter(item=>item.action==='file_receipt').length,2);
    assert.deepEqual(calls.filter(item=>item.action==='activity_cash_import_cancel'),[{action:'activity_cash_import_cancel',token:preview.token},{action:'activity_cash_import_cancel',token:preview.token}]);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('portfolio cash-source handoff opens only the matching archive hash and original line',async()=>{
  const source={id:'cash-source',name:'source.csv',raw_sha256:'c'.repeat(64),parser:'ibkr-activity-statement-csv-v5',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[],activity_sections:[],activity_positions:[],activity_settled_cash:[],activity_cash_flows:[{line:8,currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10'},{line:9,currency:'USD',settlement_date:'2026-09-28',description:'Other deposit',amount:'20'}]}};
  const calls=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const request=async operation=>{calls.push(operation);if(operation.action==='file_receipt')return {file_receipt:null};throw new Error(`unexpected ${operation.action}`);};
  try{
    await act(async()=>{root.render(h(FileFlow,{accounts:[{id:'account-1',label:'Synthetic USD',currency:'USD'}],securities:[],files:[source],requestedFile:{id:source.id,raw_sha256:'wrong-hash',source_line:8,revision:1},request}));await new Promise(resolve=>setTimeout(resolve,0));});
    assert.equal(host.querySelector('[aria-label="活动报表存取款确认"]'),null,'a hash mismatch must not open the source');
    assert.match(host.textContent,/原文哈希不匹配/);
    assert.equal(calls.length,0);
    await act(async()=>{root.render(h(FileFlow,{accounts:[{id:'account-1',label:'Synthetic USD',currency:'USD'}],securities:[],files:[source],requestedFile:{id:source.id,raw_sha256:source.raw_sha256,source_line:8,revision:2},request}));await new Promise(resolve=>setTimeout(resolve,0));});
    assert.equal(host.querySelector('[aria-label="存取款来源行"]')?.value,'8');
    assert.deepEqual(calls,[{action:'file_receipt',file_id:source.id}]);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('a confirmed security mapping sends the explicitly labelled UTC start, independent of local timezone', async () => {
  const priorTimezone = process.env.TZ;
  process.env.TZ = 'Asia/Shanghai';
  const file = { id: 'mapping-source', name: 'mapping.csv', raw_sha256: 'mapping-hash', parser: 'canonical',
    groups: [{ id: 'group-map', source_account: 'broker', symbol: 'ABC', venue: 'XSHG', currency: 'CNY', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const operations = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file], request: async operation => {
      if (operation.action === 'file_receipt') return { file_receipt: null };
      operations.push(operation); return { securities: [] };
    } })));
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = file.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('建立该证券映射')).click(); });
    const input = async (label, value) => act(async () => { const control = [...host.querySelectorAll('input')].find(item => item.closest('label')?.textContent?.includes(label));
      assert.ok(control, label); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(control, value);
      control.dispatchEvent(new Event('input', { bubbles: true })); });
    const select = async (label, value) => act(async () => { const control = [...host.querySelectorAll('select')].find(item => item.closest('label')?.textContent?.includes(label));
      assert.ok(control, label); control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    await input('证券名称', 'ABC 公司');
    await input('市场代码 MIC', 'XSHG');
    await select('资产类型', 'stock');
    await select('交易时区', 'Asia/Shanghai');
    await input('代码有效起点', '2026-09-26T12:00');
    await act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes('确认建立证券映射'));
      assert.equal(button.disabled, false); button.click(); });
    assert.equal(operations.length, 1);
    assert.equal(operations[0].from_ms, Date.parse('2026-09-26T12:00:00Z'));
  } finally { await act(async () => root.unmount()); host.remove(); if (priorTimezone === undefined) delete process.env.TZ; else process.env.TZ = priorTimezone; }
});

test('a failed local file read preserves the selected source and allows a direct retry', async () => {
  const saved = { id: 'saved-file', name: 'saved.csv', raw_sha256: 'saved-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const retried = { ...saved, id: 'retried-file', name: 'broken.csv',raw_sha256:shaText('synthetic') };
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [saved],
      request: async operation => { calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: null };
        assert.equal(operation.action, 'file_archive'); return { file: retried }; } })));
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = saved.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { const control = host.querySelector('[aria-label="报表成交日期格式"]'); control.value = 'rfc3339';
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    const unreadable = new window.File(['synthetic'], 'broken.csv', { type: 'text/csv' });
    Object.defineProperty(unreadable, 'arrayBuffer', { value: async () => { throw new Error('synthetic read failure'); } });
    await act(async () => { const input = host.querySelector('[aria-label="选择 CSV 文件"]');
      Object.defineProperty(input, 'files', { configurable: true, value: [unreadable] });
      input.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.deepEqual(calls, ['file_receipt'], 'unreadable bytes must never be archived');
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, saved.id);
    assert.match(host.querySelector('[role="alert"]')?.textContent ?? '', /文件读取失败.*重新选择/);
    assert.equal(host.querySelector('[aria-label="选择 CSV 文件"]').value, '', 'the same path must remain selectable');
    await act(async () => { const input = host.querySelector('[aria-label="选择 CSV 文件"]');
      Object.defineProperty(input, 'files', { configurable: true, value: [new window.File(['synthetic'], 'broken.csv', { type: 'text/csv' })] });
      input.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.deepEqual(calls, ['file_receipt', 'file_archive']);
    assert.equal(host.querySelector('h3')?.textContent, retried.name, 'the retried archive replaces the old source only after success');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a same-name archive response for different bytes cannot replace the selected source', {timeout:10000}, async () => {
  const saved={id:'saved-exact',name:'saved.csv',raw_sha256:'saved-hash',parser:'canonical',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
  const wrong={...saved,id:'wrong-bytes',name:'same.csv',raw_sha256:'0'.repeat(64)};
  let archiveRequested;const archived=new Promise(resolve=>{archiveRequested=resolve});
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(FileFlow,{accounts:[],securities:[],files:[saved],request:async operation=>{
      if(operation.action==='file_receipt')return {file_receipt:null};
      assert.equal(operation.action,'file_archive');archiveRequested();return {file:wrong};
    }})));
    await act(async()=>{const select=host.querySelector('[aria-label="已保存来源"]');select.value=saved.id;select.dispatchEvent(new Event('change',{bubbles:true}));});
    await act(async()=>{const select=host.querySelector('[aria-label="报表成交日期格式"]');select.value='rfc3339';select.dispatchEvent(new Event('change',{bubbles:true}));});
    await act(async()=>{const input=host.querySelector('[aria-label="选择 CSV 文件"]');Object.defineProperty(input,'files',{configurable:true,value:[new window.File(['first bytes'],'same.csv',{type:'text/csv'})]});input.dispatchEvent(new Event('change',{bubbles:true}));await archived;});
    const deadline=Date.now()+3000;
    const retryButton=()=>Array.from(host.querySelectorAll('button')).find(button=>button.textContent==='按原请求重试归档核对');
    const archiveFailedAndIdle=()=>/原文哈希不匹配/.test(host.querySelector('[role="alert"]')?.textContent??'')
      &&retryButton()?.disabled===false;
    while(!archiveFailedAndIdle()&&Date.now()<deadline){
      await act(async()=>{await new Promise(resolve=>setTimeout(resolve,10));});
    }
    assert.ok(archiveFailedAndIdle(),'archive response must render the hash error and enable exact retry within 3 seconds');
    assert.equal(host.querySelector('[aria-label="已保存来源"]').disabled,true,'uncertain receipt must keep source selection locked after busy ends');
    assert.equal(host.querySelector('[aria-label="选择 CSV 文件"]').disabled,true);
    assert.equal(host.querySelector('h3')?.textContent,saved.name);
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value,saved.id);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/原文哈希不匹配/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('a lost archive receipt retries the exact bytes and interpretation without another file selection', async () => {
  for (const mode of ['file_archive', 'file_archive_activity']) {
    const saved={id:'existing',name:'existing.csv',raw_sha256:'old-hash',parser:'canonical',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
    const recovered={...saved,id:'recovered',name:'selected.csv',raw_sha256:shaText('synthetic'),parser:mode==='file_archive'?'canonical':'ibkr-activity-statement-csv-v5'};
    const operations=[],drafts=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
    try{
      await act(async()=>root.render(h(FileFlow,{accounts:[],securities:[],files:[saved],onDraftStateChange:state=>{drafts.push(state)},request:async operation=>{
        if(operation.action==='file_receipt')return {file_receipt:null};
        assert.equal(operation.action,mode);operations.push(operation);return operations.length===1?{}:{file:recovered};
      }})));
      await act(async()=>{const select=host.querySelector('[aria-label="已保存来源"]');select.value=saved.id;select.dispatchEvent(new Event('change',{bubbles:true}));});
      if(mode==='file_archive')await act(async()=>{const select=host.querySelector('[aria-label="报表成交日期格式"]');select.value='rfc3339';select.dispatchEvent(new Event('change',{bubbles:true}));});
      const label=mode==='file_archive'?'选择 CSV 文件':'选择 IBKR 中文活动报表只读归档';
      await act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);Object.defineProperty(input,'files',{configurable:true,value:[new window.File(['synthetic'],'selected.csv',{type:'text/csv'})]});input.dispatchEvent(new Event('change',{bubbles:true}));for(let attempt=0;attempt<100&&operations.length===0;attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
      assert.equal(host.querySelector('h3')?.textContent,saved.name);
      assert.equal(host.querySelector(`[aria-label="${label}"]`).disabled,true);
      assert.equal(host.querySelector('[aria-label="已保存来源"]').disabled,true);
      assert.ok(drafts.at(-1)?.uncertain);
      assert.match(host.textContent,/归档结果尚不确定/);
      await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('按原请求重试归档核对')).click();await new Promise(resolve=>setTimeout(resolve,0));});
      assert.equal(operations.length,2);
      assert.deepEqual(operations[1],operations[0]);
      assert.equal(host.querySelector('h3')?.textContent,recovered.name);
      assert.equal(host.querySelector(`[aria-label="${label}"]`).disabled,false);
      assert.equal(drafts.at(-1)?.uncertain,false);
    }finally{await act(async()=>root.unmount());host.remove();}
  }
});

test('same bytes from the other archive parser cannot replace the selected source', async () => {
  for (const mode of ['file_archive', 'file_archive_activity']) {
    const saved={id:'existing',name:'existing.csv',raw_sha256:'old-hash',parser:'canonical',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
    const otherParser=mode==='file_archive'?'ibkr-activity-statement-csv-v5':'nanfeng-exchange-csv-v2';
    const wrong={...saved,id:'wrong-parser',name:'selected.csv',raw_sha256:shaText('synthetic'),parser:otherParser};
    const recovered={...wrong,id:'recovered-parser',parser:mode==='file_archive'?'nanfeng-exchange-csv-v2':'ibkr-activity-statement-csv-v5'};
    const operations=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
    try{
      await act(async()=>root.render(h(FileFlow,{accounts:[],securities:[],files:[saved],request:async operation=>{
        if(operation.action==='file_receipt')return {file_receipt:null};
        assert.equal(operation.action,mode);operations.push(operation);
        return {file:operations.length===1?wrong:recovered};
      }})));
      await act(async()=>{const select=host.querySelector('[aria-label="已保存来源"]');select.value=saved.id;select.dispatchEvent(new Event('change',{bubbles:true}));});
      if(mode==='file_archive')await act(async()=>{const select=host.querySelector('[aria-label="报表成交日期格式"]');select.value='rfc3339';select.dispatchEvent(new Event('change',{bubbles:true}));});
      const label=mode==='file_archive'?'选择 CSV 文件':'选择 IBKR 中文活动报表只读归档';
      await act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);Object.defineProperty(input,'files',{configurable:true,value:[new window.File(['synthetic'],'selected.csv',{type:'text/csv'})]});input.dispatchEvent(new Event('change',{bubbles:true}));for(let attempt=0;attempt<100&&operations.length===0;attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
      assert.equal(host.querySelector('h3')?.textContent,saved.name);
      assert.match(host.textContent,/解析入口不匹配/);
      assert.equal(host.querySelector(`[aria-label="${label}"]`).disabled,true);
      await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('按原请求重试归档核对')).click();await new Promise(resolve=>setTimeout(resolve,0));});
      assert.deepEqual(operations[1],operations[0]);
      assert.equal(host.querySelector('h3')?.textContent,recovered.name);
    }finally{await act(async()=>root.unmount());host.remove();}
  }
});

test('switching or uploading another source cannot silently discard a file mapping draft', async () => {
  const source = { id: 'source-a', name: 'source-a.csv', raw_sha256: 'sha-a', parser: 'canonical',
    groups: [{ id: 'group-a', source_account: 'broker-a', symbol: 'ABC', venue: 'XHKG', currency: 'HKD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const other = { ...source, id: 'source-b', name: 'source-b.csv', raw_sha256: 'sha-b' };
  const uploaded = { ...source, id: 'source-c', name: 'uploaded.csv', raw_sha256: shaText('synthetic') };
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [{ id: 'account-a', label: '合成账户', currency: 'HKD' }],
      securities: [], files: [source, other], request: async operation => {
        calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: null };
        if (operation.action === 'file_archive') return { file: uploaded };
        throw new Error(`unexpected ${operation.action}`);
      } })));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
      control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    const click = async label => act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes(label));
      assert.ok(button, label); button.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    await select('报表成交日期格式', 'rfc3339');
    await select('已保存来源', source.id);
    await select('账户映射 ABC', 'account-a');
    await select('已保存来源', other.id);
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, source.id);
    assert.equal(host.querySelector('[aria-label="账户映射 ABC"]').value, 'account-a');
    assert.deepEqual(calls, ['file_receipt'], 'a source switch must wait for explicit discard');
    await click('继续审阅当前文件');
    assert.equal(host.querySelector('[aria-label="账户映射 ABC"]').value, 'account-a');
    await act(async () => { const input = host.querySelector('[aria-label="选择 CSV 文件"]');
      Object.defineProperty(input, 'files', { configurable: true, value: [new window.File(['synthetic'], 'uploaded.csv', { type: 'text/csv' })] });
      input.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, source.id);
    assert.deepEqual(calls, ['file_receipt'], 'new bytes must not be archived until the draft is explicitly discarded');
    await click('丢弃草稿并处理新文件');
    await act(async()=>{for(let attempt=0;attempt<50&&!calls.includes('file_archive');attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    assert.deepEqual(calls, ['file_receipt', 'file_archive']);
    assert.equal(host.querySelector('h3')?.textContent, uploaded.name);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a failed preview cancellation keeps the original file review when switching sources', async () => {
  const file = { id: 'review-source', name: 'review.csv', raw_sha256: 'review-sha', parser: 'canonical',
    groups: [{ id: 'review-group', source_account: 'broker', symbol: 'ABC', venue: 'XHKG', currency: 'HKD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const next = { ...file, id: 'next-source', name: 'next.csv', raw_sha256: 'next-sha' };
  const review = { id: 'review-id', file, groups: [{ mapping: { group: 'review-group', account: 'account-a', listing: 'listing-a' },
    batch_id: 'batch-a', source_lines: [2], preview: { issues: [], rows: [] } }] };
  const calls = []; let cancels = 0;
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [{ id: 'account-a', label: '合成账户', currency: 'HKD' }],
      securities: [{ listing: 'listing-a', symbol: 'ABC', name: 'ABC', currency: 'HKD', venue: 'XHKG', kind: 'stock' }],
      files: [file, next], request: async operation => { calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: null };
        if (operation.action === 'file_prepare') return { file_review: review };
        if (operation.action === 'file_cancel') { if (++cancels === 1) throw new Error('synthetic cancellation failure'); return {}; }
        throw new Error(`unexpected ${operation.action}`);
      } })));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
      control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    const click = async label => act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes(label));
      assert.ok(button, label); button.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    await select('已保存来源', file.id);
    await select('账户映射 ABC', 'account-a');
    await select('证券映射 ABC', 'listing-a');
    await click('生成整文件预览');
    await select('已保存来源', next.id);
    await click('丢弃草稿并切换来源');
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, file.id);
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'), 'failed cancellation must retain the original review');
    assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_cancel']);
    await click('丢弃草稿并切换来源');
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, next.id);
    assert.equal(host.querySelector('[aria-label="文件确认预览"]'), null);
    assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_cancel', 'file_cancel', 'file_receipt']);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a queued source switch cannot discard a file confirmation with a lost receipt', async () => {
  const file = { id: 'source-a', name: 'source-a.csv', raw_sha256: 'sha-a', parser: 'canonical',
    groups: [{ id: 'group-a', source_account: 'broker-a', symbol: 'ABC', venue: 'XHKG', currency: 'HKD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const other = { ...file, id: 'source-b', name: 'source-b.csv', raw_sha256: 'sha-b' };
  const review = { id: 'review-a', file, groups: [{ mapping: { group: 'group-a', account: 'account-a', listing: 'listing-a' },
    batch_id: 'batch-a', source_lines: [2], preview: { issues: [], rows: [] } }] };
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, {
      accounts: [{ id: 'account-a', label: '合成账户', currency: 'HKD' }],
      securities: [{ listing: 'listing-a', symbol: 'ABC', name: 'ABC', currency: 'HKD', venue: 'XHKG', kind: 'stock' }],
      files: [file, other], request: async operation => {
        calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: null };
        if (operation.action === 'file_prepare') return { file_review: review };
        if (operation.action === 'file_confirm') throw new Error('confirmation receipt lost');
        if (operation.action === 'file_cancel') return {};
        throw new Error(`unexpected ${operation.action}`);
      },
    })));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
      control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    const click = async label => act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes(label));
      assert.ok(button, label); button.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    await select('已保存来源', file.id);
    await select('账户映射 ABC', 'account-a');
    await select('证券映射 ABC', 'listing-a');
    await click('生成整文件预览');
    await select('已保存来源', other.id);
    assert.ok(host.querySelector('[role="alert"]')?.textContent.includes('切换到 source-b.csv'));
    await act(async () => { const reason = host.querySelector('[aria-label="文件审阅理由"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(reason, '已核对来源');
      reason.dispatchEvent(new Event('input', { bubbles: true }));
      const checkbox = host.querySelector('[aria-label="文件确认预览"] input[type="checkbox"]');
      checkbox.click(); });
    await click('确认整文件写入');
    assert.match(host.textContent, /确认结果尚不确定/);
    const discard = [...host.querySelectorAll('button')].find(item => item.textContent.includes('丢弃草稿并切换来源'));
    if (discard) await click('丢弃草稿并切换来源');
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, file.id);
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'));
    assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_confirm'], 'uncertain confirmation must not be cancelled or switched');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('uploading an already confirmed source shows its original receipt without another confirmation', async () => {
  const file = { id: 'file-existing', name: 'original.csv', raw_sha256: shaText('synthetic'), parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const receipt = { file_id: file.id, review_id: 'original-review', commits: [{ imported: ['trade-1'], skipped: [] }] };
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(FileFlow, { accounts: [], securities: [], files: [file],
    request: async operation => { calls.push(operation.action); assert.equal(operation.action, 'file_archive');
      return { file, file_receipt: receipt }; } })); });
  await act(async () => { const format = host.querySelector('[aria-label="报表成交日期格式"]');
    format.value = 'rfc3339'; format.dispatchEvent(new Event('change', { bubbles: true })); });
  await act(async () => { const input = host.querySelector('[aria-label="选择 CSV 文件"]');
    Object.defineProperty(input, 'files', { configurable: true, value: [new window.File(['synthetic'], 'renamed.csv', { type: 'text/csv' })] });
    input.dispatchEvent(new Event('change', { bubbles: true })); await new Promise(resolve => setTimeout(resolve, 0)); });
  assert.deepEqual(calls, ['file_archive']);
  assert.match(host.textContent, /已读取原文件回执，没有重复入账/);
  assert.match(host.textContent, /文件已确认：导入 1 条/);
  assert.equal([...host.querySelectorAll('button')].find(item => item.textContent.includes('生成整文件预览'))?.disabled, true,
    'a confirmed reused archive must not offer another import preview');
  await act(async () => { root.unmount(); }); host.remove();
});

test('uncertain file confirmation requires reading the exact receipt before retrying', async () => {
  const file = { id: 'file-1', name: 'synthetic.csv', raw_sha256: 'hash', parser: 'canonical',
    groups: [{ id: 'group-1', source_account: 'source', symbol: 'ABC', venue: 'XHKG', currency: 'HKD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const otherFile = { ...file, id: 'file-2', name: 'other.csv' };
  const review = { id: 'review-1', file, groups: [{ mapping: { group: 'group-1', account: 'account-1', listing: 'listing-1' },
    batch_id: 'batch-1', source_lines: [2], preview: { issues: [], rows: [{ row: { id: 'row-1', line: 2,
      value: { side: 'buy', quantity: '1', execution_price: '10', fee: '0', tax: '0', currency: 'HKD', trade_ms: 1000, settlement_ms: 2000 }, issues: [] }, status: 'new' }] } }] };
  const receipt = { file_id: 'file-1', review_id: 'review-1', commits: [{ imported: ['trade-1'], skipped: [] }] };
  const calls = [];
  let committed = false;
  const request = async operation => {
    calls.push(operation.action);
    if (operation.action === 'file_prepare') return { file_review: review };
    if (operation.action === 'file_confirm') { committed = true; throw new Error('确认回执传输中断'); }
    if (operation.action === 'file_receipt') return { file_receipt: committed ? receipt : null };
    throw new Error(`unexpected ${operation.action}`);
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(FileFlow, { accounts: [{ id: 'account-1', label: '合成账户', currency: 'HKD' }],
    securities: [{ listing: 'listing-1', symbol: 'ABC', name: 'ABC', currency: 'HKD', venue: 'XHKG', kind: 'stock' }], files: [file, otherFile], request })); });
  const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`); control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
  const click = async label => act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes(label)); assert.ok(button, label); button.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
  await select('已保存来源', 'file-1');
  await select('账户映射 ABC', 'account-1');
  await select('证券映射 ABC', 'listing-1');
  await click('生成整文件预览');
  await act(async () => { const input = host.querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '核对合成来源'); input.dispatchEvent(new Event('input', { bubbles: true }));
    const checkbox = host.querySelector('.review-check input'); checkbox.click(); });
  await click('确认整文件写入');
  assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_confirm']);
  assert.match(host.textContent, /先读取.*回执/);
  assert.equal([...host.querySelectorAll('button')].find(item => item.textContent.includes('确认整文件写入')).disabled, true);
  assert.equal(host.querySelector('[aria-label="已保存来源"]').disabled, true, 'uncertain confirmation must stay bound to its source file');
  assert.equal(host.querySelector('[aria-label="选择 CSV 文件"]').disabled, true, 'another upload must not erase receipt recovery');
  await click('读取文件确认回执');
  assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_confirm', 'file_receipt']);
  assert.match(host.textContent, /文件已确认：导入 1 条/);
  assert.equal(host.querySelector('[aria-label="文件确认预览"]'), null);
  assert.equal(host.querySelector('[aria-label="已保存来源"]').disabled, false);
  await select('已保存来源', 'file-2');
  assert.match(host.textContent, /other\.csv/);
  await act(async () => { root.unmount(); }); host.remove();
});

test('confirmation does not claim success for a receipt from a different review of the same file', async () => {
  const file = { id: 'file-1', name: 'synthetic.csv', raw_sha256: 'hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const review = { id: 'current-review', file, groups: [] };
  const calls = [];
  let confirmed = false;
  const wrongReceipt = { file_id: file.id, review_id: 'older-review', commits: [{ imported: ['older-trade'], skipped: [] }] };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file],
      request: async operation => {
        calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: confirmed ? wrongReceipt : null };
        if (operation.action === 'file_prepare') return { file_review: review };
        if (operation.action === 'file_confirm') { confirmed = true; return { file_receipt: wrongReceipt }; }
        throw new Error(`unexpected ${operation.action}`);
      } }))); 
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = file.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click(); });
    await act(async () => { const reason = host.querySelector('[aria-label="文件审阅理由"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(reason, '核对合成来源');
      reason.dispatchEvent(new Event('input', { bubbles: true })); host.querySelector('.review-check input').click(); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('确认整文件写入')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_confirm']);
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'), 'the original review must remain recoverable');
    assert.doesNotMatch(host.textContent, /文件已确认：导入 1 条/);
    assert.match(host.textContent, /回执.*不匹配.*先读取/);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('读取文件确认回执')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'), 'reading a mismatched review must not clear the current review');
    assert.doesNotMatch(host.textContent, /文件已确认：导入 1 条/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a matching confirmation receipt with damaged commit entries stays uncertain', async () => {
  const file = { id: 'file-damaged', name: 'synthetic.csv', raw_sha256: 'hash', parser: 'canonical', groups: [], document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const review = { id: 'review-damaged', file, groups: [] };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file], request: async operation => {
      if (operation.action === 'file_receipt') return { file_receipt: null };
      if (operation.action === 'file_prepare') return { file_review: review };
      if (operation.action === 'file_confirm') return { file_receipt: { file_id: file.id, review_id: review.id, commits: [{}] } };
      throw Error(`unexpected ${operation.action}`);
    } })));
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = file.id; control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click(); });
    await act(async () => { const input = host.querySelector('[aria-label="文件审阅理由"]'); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(input, '合成核对'); input.dispatchEvent(new Event('input', { bubbles: true })); host.querySelector('.review-check input').click(); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('确认整文件写入')).click(); await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.match(host.textContent, /确认结果尚不确定/);
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'));
    assert.equal(host.querySelector('[aria-label="已保存来源"]').disabled, true);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('rapid double click on file confirmation sends one request and preserves its receipt', async () => {
  const file = { id: 'file-single', name: 'single.csv', raw_sha256: 'single-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const review = { id: 'review-single', file, groups: [] };
  const receipt = { file_id: file.id, review_id: review.id, commits: [] };
  let confirmCalls = 0;
  let finishConfirm;
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file], request: async operation => {
      if (operation.action === 'file_receipt') return { file_receipt: null };
      if (operation.action === 'file_prepare') return { file_review: review };
      if (operation.action === 'file_confirm') {
        confirmCalls++;
        return new Promise(resolve => { finishConfirm = () => resolve({ file_receipt: receipt }); });
      }
      throw new Error(`unexpected ${operation.action}`);
    } })));
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = file.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click(); });
    await act(async () => { const reason = host.querySelector('[aria-label="文件审阅理由"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(reason, '已核对合成来源');
      reason.dispatchEvent(new Event('input', { bubbles: true })); host.querySelector('.review-check input').click(); });
    await act(async () => { const confirm = [...host.querySelectorAll('button')].find(button => button.textContent.includes('确认整文件写入'));
      confirm.click(); confirm.click(); });
    assert.equal(confirmCalls, 1, 'one review must not produce two concurrent confirmation requests');
    await act(async () => finishConfirm());
    assert.equal(host.querySelector('[aria-label="文件确认预览"]'), null);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a missing exact file receipt permits one reviewed retry after an uncertain confirmation', async () => {
  const file = { id: 'file-retry', name: 'retry.csv', raw_sha256: 'retry-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const review = { id: 'review-retry', file, groups: [] };
  let confirmations = 0;
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const click = async label => act(async () => { const item = [...host.querySelectorAll('button')].find(button => button.textContent.includes(label));
    assert.ok(item, label); item.click(); });
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file], request: async operation => {
      if (operation.action === 'file_receipt') return { file_receipt: null };
      if (operation.action === 'file_prepare') return { file_review: review };
      if (operation.action === 'file_confirm') {
        confirmations++;
        if (confirmations === 1) throw new Error('synthetic lost reply before commit');
        return { file_receipt: { file_id: file.id, review_id: review.id, commits: [] } };
      }
      throw new Error(`unexpected ${operation.action}`);
    } })));
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = file.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await click('生成整文件预览');
    await act(async () => { const reason = host.querySelector('[aria-label="文件审阅理由"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(reason, '已核对合成来源');
      reason.dispatchEvent(new Event('input', { bubbles: true })); host.querySelector('.review-check input').click(); });
    await click('确认整文件写入');
    assert.equal(confirmations, 1);
    await click('读取文件确认回执');
    assert.match(host.textContent, /未发现此文件确认回执/);
    await act(async () => host.querySelector('.review-check input').click());
    await click('确认整文件写入');
    assert.equal(confirmations, 2);
    assert.equal(host.querySelector('[aria-label="文件确认预览"]'), null);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('archived cash balance is visible and can be checked without manual supplementation', async () => {
  const file = { id: 'file-cash', name: 'cash.csv', raw_sha256: 'hash', parser: 'canonical',
    groups: [], document: { issues: [], subtotal_lines: [], rows: [],
      balances: [{ line: 5, currency: 'USD', closing: '799', as_of_utc: '2026-09-26T00:00:00Z' }] } };
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'file_receipt') return { file_receipt: { file_id: file.id, review_id: 'review-cash', commits: [] } };
    if (operation.action === 'reconcile_file') return { cash_check: { file_id: file.id, account: 'account-cash', currency: 'USD', source: '归档来源行 5', raw_sha256: 'hash',
      cutoff_ms: Date.parse('2026-09-26T00:00:00Z'), status: { status: 'matched', derived: '799' } } };
    throw new Error(`unexpected ${operation.action}`);
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(h(FileFlow, { accounts: [{ id: 'account-cash', label: '合成账户', currency: 'USD' }],
    securities: [], files: [file], request })); });
  const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
    control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
  const click = async label => act(async () => { const button = [...host.querySelectorAll('button')].find(item => item.textContent.includes(label));
    assert.ok(button, label); button.click(); await new Promise(resolve => setTimeout(resolve, 0)); });
  await select('已保存来源', file.id);
  assert.match(host.textContent, /USD 799（来源行 5/);
  await click('读取文件确认回执');
  await select('对账账户', 'account-cash');
  await click('核对来源现金');
  assert.equal(calls.at(-1).stated, null);
  assert.equal(calls.at(-1).account, 'account-cash');
  assert.match(host.textContent, /现金对账：matched · 799 USD/);
  assert.match(host.textContent, /归档来源行 5/);
  await act(async () => { root.unmount(); }); host.remove();
});

test('an in-flight cash check cannot reappear after its account or supplemental balance changes', async () => {
  const priorTimezone = process.env.TZ;
  process.env.TZ = 'Asia/Shanghai';
  const file = { id: 'file-cash-race', name: 'cash-race.csv', raw_sha256: 'cash-race-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const accounts = [{ id: 'account-a', label: '账户 A', currency: 'USD' }, { id: 'account-b', label: '账户 B', currency: 'USD' }];
  let resolveFirst;
  const calls = [];
  const request = async operation => {
    if (operation.action === 'file_receipt') return { file_receipt: null };
    assert.equal(operation.action, 'reconcile_file'); calls.push(operation);
    if (calls.length === 1) return new Promise(resolve => { resolveFirst = resolve; });
    return { cash_check: { file_id: file.id, account: operation.account, currency: 'USD', source: '人工补充余额',
      raw_sha256: file.raw_sha256, cutoff_ms: operation.cutoff, status: { status: 'matched', derived: operation.stated } } };
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts, securities: [], files: [file], request })));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
      control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    const input = async (label, value) => act(async () => { const control = [...host.querySelectorAll('input')].find(item => item.closest('label')?.textContent?.includes(label));
      assert.ok(control, label); Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(control, value);
      control.dispatchEvent(new Event('input', { bubbles: true })); });
    await select('已保存来源', file.id);
    await select('对账账户', 'account-a');
    await input('补充来源现金余额', '100');
    await input('补充余额截止时点', '2026-09-26T12:00');
    await input('补充余额来源依据', '第一份声明');
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('核对来源现金')).click(); });
    assert.equal(calls.length, 1);
    assert.equal(calls[0].cutoff, Date.parse('2026-09-26T12:00:00Z'), 'the stated UTC cutoff must not use the computer timezone');
    await select('对账账户', 'account-b');
    await input('补充来源现金余额', '200');
    await act(async () => resolveFirst({ cash_check: { file_id: file.id, account: 'account-a', currency: 'USD', source: '旧声明',
      raw_sha256: file.raw_sha256, cutoff_ms: calls[0].cutoff, status: { status: 'matched', derived: '100' } } }));
    assert.doesNotMatch(host.textContent, /现金对账：matched/, 'the stale result must not attach to the current inputs');
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('核对来源现金')).click(); });
    assert.equal(calls[1].account, 'account-b'); assert.equal(calls[1].stated, '200');
    assert.match(host.textContent, /现金对账：matched · 200 USD/);
  } finally { await act(async () => root.unmount()); host.remove(); if (priorTimezone === undefined) delete process.env.TZ; else process.env.TZ = priorTimezone; }
});

test('a confirmed ledger write makes an earlier source cash check historical until it is rerun', async () => {
  const file = { id: 'file-check-revision', name: 'reconcile.csv', raw_sha256: 'revision-hash', parser: 'canonical',
    groups: [], document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const account = { id: 'revision-account', label: '现金账户', currency: 'USD' };
  let checks = 0;
  const request = async operation => {
    if (operation.action === 'file_receipt') return { file_receipt: null };
    assert.equal(operation.action, 'reconcile_file'); checks++;
    return { cash_check: { file_id: file.id, account: account.id, currency: 'USD', source: '原始来源',
      raw_sha256: file.raw_sha256, cutoff_ms: 1500, status: { status: 'matched', derived: String(100 + checks) } } };
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const props = { accounts: [account], securities: [], files: [file], request };
  try {
    await act(async () => root.render(h(FileFlow, { ...props, revision: 0 })));
    await act(async () => { const control = host.querySelector('[aria-label="已保存来源"]'); control.value = file.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { const control = host.querySelector('[aria-label="对账账户"]'); control.value = account.id;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('核对来源现金')).click(); });
    assert.match(host.textContent, /现金对账：matched · 101 USD/);
    await act(async () => root.render(h(FileFlow, { ...props, revision: 1 })));
    assert.doesNotMatch(host.textContent, /现金对账：matched · 101 USD/);
    assert.match(host.textContent, /账本.*变化.*重新核对/);
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('核对来源现金')).click(); });
    assert.match(host.textContent, /现金对账：matched · 102 USD/);
    assert.equal(checks, 2);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a receipt or cash result from another file or account is never shown as the selected source', async () => {
  const file = { id: 'file-a', name: 'source-a.csv', raw_sha256: 'sha-a', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const wrongReceipt = { file_id: 'file-b', review_id: 'review-b', commits: [{ imported: ['trade-b'], skipped: [] }] };
  const request = async operation => {
    if (operation.action === 'file_receipt') return { file_receipt: wrongReceipt };
    if (operation.action === 'reconcile_file') return { cash_check: { file_id: 'file-b', account: 'account-b',
      currency: 'USD', source: 'wrong source', raw_sha256: 'sha-b', cutoff_ms: 1000,
      status: { status: 'matched', derived: '999' } } };
    throw new Error(`unexpected ${operation.action}`);
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [{ id: 'account-a', label: '账户 A', currency: 'USD' }],
      securities: [], files: [file], request })));
    await act(async () => { const select = host.querySelector('[aria-label="已保存来源"]'); select.value = file.id;
      select.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('读取文件确认回执')).click(); });
    assert.doesNotMatch(host.textContent, /文件已确认：导入 1 条/);
    await act(async () => { const select = host.querySelector('[aria-label="对账账户"]'); select.value = 'account-a';
      select.dispatchEvent(new Event('change', { bubbles: true })); });
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('核对来源现金')).click(); });
    assert.doesNotMatch(host.textContent, /现金对账：matched/);
    assert.match(host.textContent, /来源或账户不匹配/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('an import preview must belong to the selected source and exact account mapping before confirmation', async () => {
  const file = { id: 'source-a', name: 'source-a.csv', raw_sha256: 'hash-a', parser: 'canonical',
    groups: [{ id: 'group-a', source_account: 'broker-a', symbol: 'ABC', venue: 'XHKG', currency: 'HKD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const row = { row: { id: 'row-a', line: 2, value: { side: 'buy', quantity: '1', execution_price: '10', fee: '0', tax: '0', currency: 'HKD', trade_ms: 1000, settlement_ms: 2000 }, issues: [] }, status: 'new' };
  const good = { id: 'review-a', file, groups: [{ mapping: { group: 'group-a', account: 'account-a', listing: 'listing-a' },
    batch_id: 'batch-a', source_lines: [2], preview: { issues: [], rows: [row] } }] };
  const results = [{ ...good, file: { ...file, id: 'source-b', raw_sha256: 'hash-b' } },
    { ...good, groups: [{ ...good.groups[0], mapping: { ...good.groups[0].mapping, account: 'account-b' } }] }, good];
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [
      { id: 'account-a', label: '账户 A', currency: 'HKD' }, { id: 'account-b', label: '账户 B', currency: 'HKD' }],
      securities: [{ listing: 'listing-a', symbol: 'ABC', name: 'ABC', currency: 'HKD', venue: 'XHKG', kind: 'stock' }],
      files: [file], request: async operation => { calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: null };
        if (operation.action === 'file_prepare') return { file_review: results.shift() };
        throw new Error(`unexpected ${operation.action}`); } } )));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
      control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    await select('已保存来源', file.id);
    await select('账户映射 ABC', 'account-a');
    await select('证券映射 ABC', 'listing-a');
    const prepare = async () => act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    await prepare();
    assert.ok(!host.querySelector('[aria-label="文件确认预览"]'), 'another source must not be reviewable');
    assert.match(host.querySelector('[role="alert"]')?.textContent ?? '', /预览.*不匹配/);
    await prepare();
    assert.ok(!host.querySelector('[aria-label="文件确认预览"]'), 'another account mapping must not be reviewable');
    assert.match(host.querySelector('[role="alert"]')?.textContent ?? '', /预览.*不匹配/);
    assert.deepEqual(calls, ['file_receipt', 'file_prepare', 'file_prepare']);
    await prepare();
    assert.ok(host.querySelector('[aria-label="文件确认预览"]'), 'the exact source and mapping can still be reviewed on retry');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('the confirmation preview exposes the destination account and freezes mapping while it loads', async () => {
  const file = { id: 'visible-source', name: 'visible.csv', raw_sha256: 'visible-hash', parser: 'canonical',
    groups: [{ id: 'visible-group', source_account: 'broker-cash', symbol: 'ABC', venue: 'XHKG', currency: 'HKD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const review = { id: 'visible-review', file, groups: [{ mapping: { group: 'visible-group', account: 'account-a', listing: 'listing-a' },
    batch_id: 'visible-batch', source_lines: [2], preview: { issues: [], rows: [] } }] };
  let resolvePreview;
  const pendingPreview = new Promise(resolve => { resolvePreview = resolve; });
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [
      { id: 'account-a', label: '港股现金账户', currency: 'HKD' }, { id: 'account-b', label: '另一个账户', currency: 'HKD' }],
      securities: [{ listing: 'listing-a', symbol: 'ABC', name: 'ABC 股票', currency: 'HKD', venue: 'XHKG', kind: 'stock' }],
      files: [file], request: async operation => {
        if (operation.action === 'file_receipt') return { file_receipt: null };
        if (operation.action === 'file_prepare') return pendingPreview;
        throw new Error(`unexpected ${operation.action}`);
      } } )));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`);
      control.value = value; control.dispatchEvent(new Event('change', { bubbles: true })); });
    await select('已保存来源', file.id);
    await select('账户映射 ABC', 'account-a');
    await select('证券映射 ABC', 'listing-a');
    await act(async () => { [...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).click();
      await new Promise(resolve => setTimeout(resolve, 0)); });
    assert.equal(host.querySelector('[aria-label="账户映射 ABC"]').disabled, true);
    assert.equal(host.querySelector('[aria-label="证券映射 ABC"]').disabled, true);
    await act(async () => { resolvePreview({ file_review: review }); await new Promise(resolve => setTimeout(resolve, 0)); });
    const preview = host.querySelector('[aria-label="文件确认预览"]');
    assert.ok(preview);
    assert.match(preview.textContent, /broker-cash/);
    assert.match(preview.textContent, /港股现金账户/);
    assert.match(preview.textContent, /HKD/);
    assert.match(preview.textContent, /ABC 股票/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a confirmed file receipt opens its exact imported trade from the current account', async () => {
  const file = { id: 'file-trade', name: 'source-trade.csv', raw_sha256: 'source-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const opened = [], openedAccounts = [], openedPortfolio = [];
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, {
      accounts: [{ id: 'account-1', label: '合成账户', currency: 'USD' }], securities: [], files: [file],
      onOpenTrade: target => opened.push(target),
      onOpenAccount: accountId => openedAccounts.push(accountId),
      onOpenPortfolio: () => openedPortfolio.push(true),
      request: async operation => {
        calls.push(operation.action);
        if (operation.action === 'file_receipt') return { file_receipt: { file_id: file.id, review_id: 'review-1', commits: [
          { imported: [{ id: 'trade-1', account: 'account-1', quantity: '2', side: 'buy' }], skipped: [] },
        ] } };
        throw new Error(`unexpected ${operation.action}`);
      },
    })));
    await act(async () => { const select = host.querySelector('[aria-label="已保存来源"]'); select.value = file.id;
      select.dispatchEvent(new Event('change', { bubbles: true })); });
    const openTrade = [...host.querySelectorAll('button')].find(button => button.textContent.includes('查看已导入成交'));
    assert.ok(openTrade, 'the saved receipt must offer an exact trade entry instead of only an imported count');
    await act(async () => openTrade.click());
    assert.deepEqual(opened, [{ accountId: 'account-1', tradeId: 'trade-1' }]);
    const accountButton=host.querySelector('[aria-label="查看已确认账户持仓 account-1"]');
    const portfolioButton=host.querySelector('[aria-label="读取资产估算"]');
    assert.ok(accountButton,'a confirmed imported trade offers its actual account ledger');
    assert.ok(portfolioButton,'the same receipt leads to the existing portfolio read');
    await act(async()=>{accountButton.click();portfolioButton.click();});
    assert.deepEqual(openedAccounts,['account-1']);
    assert.deepEqual(openedPortfolio,[true]);
    assert.deepEqual(calls, ['file_receipt'], 'opening a saved trade must not submit the file again');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a receipt without a current-account imported trade offers no holdings or portfolio handoff',async()=>{
  const file={id:'skip-file',name:'skip.csv',raw_sha256:'skip-hash',parser:'canonical',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(FileFlow,{accounts:[{id:'current',label:'当前账户',currency:'USD'}],securities:[],files:[file],onOpenAccount:()=>{},onOpenPortfolio:()=>{},request:async operation=>{
      assert.equal(operation.action,'file_receipt');return {file_receipt:{file_id:file.id,review_id:'review-skip',commits:[{imported:[{id:'foreign-trade',account:'other'}],skipped:['duplicate']}]}};
    }})));
    await act(async()=>{const select=host.querySelector('[aria-label="已保存来源"]');select.value=file.id;select.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.equal(host.querySelector('[aria-label="确认后核对持仓与资产"]'),null);
    assert.match(host.textContent,/文件已确认/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('reopening an already confirmed source reads its original receipt before offering a preview', async () => {
  const file = { id: 'file-confirmed', name: 'already-confirmed.csv', raw_sha256: 'confirmed-hash', parser: 'canonical',
    groups: [{ id: 'group-1', source_account: 'source', symbol: 'AAPL', venue: 'XNAS', currency: 'USD', lines: [2] }],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [{}] } };
  const calls = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, {
      accounts: [{ id: 'account-1', label: '合成账户', currency: 'USD' }],
      securities: [{ listing: 'listing-1', symbol: 'AAPL', currency: 'USD', name: '合成证券', venue: 'XNAS', kind: 'stock' }],
      files: [file], request: async operation => {
        calls.push(operation.action);
        if (operation.action === 'file_prepare') throw new Error('a confirmed source must not request another preview');
        if (operation.action === 'file_receipt') return { file_receipt: { file_id: file.id, review_id: 'review-original', commits: [{ imported: ['trade-1'], skipped: [] }] } };
        throw new Error(`unexpected ${operation.action}`);
      },
    })));
    const select = async (label, value) => act(async () => { const control = host.querySelector(`[aria-label="${label}"]`); control.value = value;
      control.dispatchEvent(new Event('change', { bubbles: true })); });
    await select('已保存来源', file.id);
    assert.match(host.textContent, /文件已确认：导入 1 条/);
    assert.equal(host.querySelector('[aria-label="文件确认预览"]'), null);
    assert.equal(host.querySelector('[aria-label="已保存来源"]').value, file.id);
    assert.equal([...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).disabled, true);
    assert.deepEqual(calls, ['file_receipt'], 'reopening a confirmed source must not request preview or confirmation');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('reopening a confirmed source shows only its historical cash checks, never a current matched claim', async () => {
  const file = { id: 'file-history', name: 'history.csv', raw_sha256: 'history-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [{ line: 4, currency: 'USD', as_of_utc: '2026-09-03T00:00:00Z', closing: '799' }], rows: [{}] } };
  const accounts = [{ id: 'account-history', label: '原币账户', currency: 'USD' }];
  const receipt = { file_id: file.id, review_id: 'review-history', commits: [{ imported: ['trade-1'], skipped: [] }] };
  const check = { file_id: file.id, account: accounts[0].id, currency: 'USD', raw_sha256: file.raw_sha256,
    cutoff_ms: Date.parse('2026-09-03T00:00:00Z'), source: '归档来源行 4', status: { status: 'matched', derived: '799' } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts, securities: [], files: [file],
      request: async operation => {
        assert.equal(operation.action, 'file_receipt');
        return { file_receipt: receipt, cash_reports: [
          check, { ...check, file_id: 'other-file' }, { ...check, account: 'other-account' },
          { ...check, raw_sha256: 'other-hash' },
        ] };
      } })));
    await act(async () => { const selector = host.querySelector('[aria-label="已保存来源"]'); selector.value = file.id;
      selector.dispatchEvent(new Event('change', { bubbles: true })); });
    const history = host.querySelector('[aria-label="本来源历史现金对账"]');
    assert.ok(history, 'the persisted check must be readable after reopening its source');
    assert.match(history.textContent, /原币账户.*matched.*799 USD.*归档来源行 4/s);
    assert.equal(history.querySelectorAll('li').length, 1, 'foreign source, account or hash must not appear');
    assert.match(history.textContent, /历史.*重新核对/s);
    assert.doesNotMatch(host.textContent, /现金对账：matched/, 'a saved historical match is not a fresh current check');
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('damaged historical cash records do not hide a valid confirmed receipt', async () => {
  const file = { id: 'file-damaged-history', name: 'damaged.csv', raw_sha256: 'damaged-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file],
      request: async operation => {
        assert.equal(operation.action, 'file_receipt');
        return { file_receipt: { file_id: file.id, review_id: 'review-damaged', commits: [{ imported: ['trade-1'], skipped: [] }] },
          cash_reports: [], cash_reports_error: '现金核对记录损坏' };
      } })));
    await act(async () => { const select = host.querySelector('[aria-label="已保存来源"]'); select.value = file.id;
      select.dispatchEvent(new Event('change', { bubbles: true })); });
    assert.match(host.textContent, /文件已确认：导入 1 条/);
    assert.match(host.textContent, /历史现金对账读取失败：现金核对记录损坏/);
    assert.equal(host.querySelector('[aria-label="本来源历史现金对账"]'), null);
    assert.equal([...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览')).disabled, true);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('a missing saved receipt state blocks preview until an explicit empty receipt is read', async () => {
  const file = { id: 'file-pending', name: 'pending.csv', raw_sha256: 'pending-hash', parser: 'canonical', groups: [],
    document: { issues: [], subtotal_lines: [], balances: [], rows: [] } };
  let lookups = 0;
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(h(FileFlow, { accounts: [], securities: [], files: [file], request: async operation => {
      assert.equal(operation.action, 'file_receipt');
      lookups++;
      if (lookups === 1) return {};
      return { file_receipt: null };
    } })));
    await act(async () => { const select = host.querySelector('[aria-label="已保存来源"]'); select.value = file.id;
      select.dispatchEvent(new Event('change', { bubbles: true })); });
    const preview = [...host.querySelectorAll('button')].find(button => button.textContent.includes('生成整文件预览'));
    assert.equal(preview.disabled, true, 'an unknown receipt state must not offer a potentially duplicate preview');
    assert.match(host.textContent, /原确认回执尚未核实/);
    await act(async () => [...host.querySelectorAll('button')].find(button => button.textContent.includes('读取文件确认回执')).click());
    assert.equal(lookups, 2);
    assert.equal(preview.disabled, false, 'a verified unconfirmed source may continue to preview');
  } finally { await act(async () => root.unmount()); host.remove(); }
});
