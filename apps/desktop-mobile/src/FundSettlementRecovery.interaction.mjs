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
const { FundSettlementPanel } = await server.ssrLoadModule('/src/FundSettlementPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

const wire = { confirmation_id: 'confirmation-1', currency: 'CNY', source: 'synthetic-bank', source_ref: 'cash-1' };
const source = { owner:'local-synthetic-owner', id: 'file-1', order_id: 'order-1', name: 'settlement.json', wire, issues: [], raw: [] };
const preview = {
  id: 'token-1', owner:'local-synthetic-owner', file: source, context: { owner:'local-synthetic-owner', account: 'cash-1', currency: 'CNY' },
  draft: { file_id:'file-1',cash_account:'cash-1',choice: { mode: 'create', business_order: 1, order_domain: 'fund-settlement-local-order-v1' }, reason: '本人核对' },
  amounts: { confirmed_amount: '22', actual_amount: '22', cash_amount: '-22', fee_amount: null,
    difference_from_confirmation: '0', unexplained_difference: null, settlement_ms: 1000, confirmation_ms: 900 },
  prepared_ms: 1100,
};
const account = { id: 'cash-1', label: '合成现金', currency: 'CNY', opening_ms: 0 };
const snapshot = { account, view: { cash: '978' }, cash_events: [] };
const receipt = { receipt: { preview, cash_record: { event: { id: 'event-1' }, seq: '1', recorded_ms: '1200' }, recorded_ms: 1200 }, cash_status: 'linked_current' };

function choose(element, value) {
  element.value = value;
  element.dispatchEvent(new window.Event('change', { bubbles: true }));
}
function enter(element, value) {
  const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
  setter.call(element, value);
  element.dispatchEvent(new window.Event('input', { bubbles: true }));
}

test('lost settlement response locks its token until authoritative history confirms the exact receipt', async () => {
  const calls = [];
  let stored = false;
  let failRead = false;
  let wrongContent = false;
  const request = async operation => {
    calls.push(operation.action);
    if (operation.action === 'fund_orders_view') return { accounts: [account], fund_orders_view: { rows: [] } };
    if (operation.action === 'fund_settlement_view') {
      if (failRead) throw new Error('read unavailable');
      const saved=wrongContent?{...receipt,receipt:{...receipt.receipt,preview:{...preview,draft:{...preview.draft,reason:'different source review'}}}}:receipt;
      return { accounts: [account], fund_settlement_view: { files: [source], receipts: stored ? [saved] : [] } };
    }
    if (operation.action === 'read') return { accounts: [account], snapshot };
    if (operation.action === 'fund_settlement_prepare') return { accounts: [account], fund_settlement_preview: preview };
    if (operation.action === 'fund_settlement_finish') { stored = true; throw new Error('reply lost after commit'); }
    throw new Error(`unexpected ${operation.action}`);
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(FundSettlementPanel, { readonly: false, request })));
    await act(async () => host.querySelector('button').click());
    const selectSource = [...host.querySelectorAll('button')].find(x => x.textContent === '选择此结算来源');
    await act(async () => selectSource.click());
    await act(async () => choose(host.querySelector('[aria-label="结算现金账户"]'), account.id));
    await act(async () => enter(host.querySelector('[aria-label="结算核对理由"]'), '本人核对'));
    await act(async () => [...host.querySelectorAll('button')].find(x => x.textContent === '预览基金现金衔接').click());
    await act(async () => host.querySelector('[aria-label="基金现金衔接预览"] input[type="checkbox"]').click());
    await act(async () => [...host.querySelectorAll('button')].find(x => x.textContent === '明确保存基金现金衔接').click());
    assert.match(host.textContent, /原令牌 token-1 的写入结果未确定/);
    assert.equal(host.querySelector('fieldset').disabled, true);
    assert.equal(calls.filter(x => x === 'fund_settlement_finish').length, 1);

    failRead = true;
    await act(async () => [...host.querySelectorAll('button')].find(x => x.textContent === '按原令牌核对结算回执').click());
    assert.equal(host.querySelector('fieldset').disabled, true);
    assert.match(host.textContent, /仍禁止再次写入/);

    failRead = false;
    wrongContent = true;
    await act(async () => [...host.querySelectorAll('button')].find(x => x.textContent === '按原令牌核对结算回执').click());
    assert.equal(host.querySelector('fieldset').disabled, true);
    assert.match(host.textContent, /内容或唯一性不一致/);
    assert.equal(host.querySelector('[aria-label="结算核对理由"]').value,'本人核对');
    wrongContent = false;
    await act(async () => [...host.querySelectorAll('button')].find(x => x.textContent === '按原令牌核对结算回执').click());
    assert.equal(host.querySelector('fieldset').disabled, false);
    assert.match(host.textContent, /已核对原令牌 token-1/);
    assert.equal(host.querySelector('[aria-label="结算核对理由"]').value,'');
    assert.equal(calls.filter(x => x === 'fund_settlement_finish').length, 1);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('lost settlement archive preserves a separate settlement draft until exact raw source is read back',async()=>{
 let stored=false,wrong=false,writes=0;
 const raw=[123,125],saved={...source,id:'archive-file',name:'archive.json',raw};
 const request=async o=>{
  if(o.action==='fund_orders_view')return {accounts:[account],fund_orders_view:{rows:[{candidate:{id:'order-1',order:{source_fingerprint:'fp'}},confirmation:null,lifecycle:{state:'pending'}}]}};
  if(o.action==='fund_settlement_view')return {accounts:[account],fund_settlement_view:{files:[source,...(stored?[wrong?{...saved,raw:[123,32,125]}:saved]:[])],receipts:[]}};
  if(o.action==='read')return {accounts:[account],snapshot};
  if(o.action==='fund_settlement_archive'){stored=true;writes++;throw new Error('lost archive response')}
  throw new Error('unexpected '+o.action);
 };
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async text=>act(async()=>{const e=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false);e.click()});
 try{
  await act(async()=>root.render(createElement(FundSettlementPanel,{readonly:false,request})));
  await click('读取基金结算与现金');await click('选择此结算来源');
  await act(async()=>choose(host.querySelector('[aria-label="结算现金账户"]'),account.id));
  await act(async()=>enter(host.querySelector('[aria-label="结算核对理由"]'),'另一个结算草稿保留'));
  await act(async()=>choose(host.querySelector('[aria-label="结算订单"]'),'order-1'));
  const file=host.querySelector('[aria-label="独立结算文件"]');
  await act(async()=>{Object.defineProperty(file,'files',{configurable:true,value:[{name:'archive.json',size:2,arrayBuffer:async()=>Uint8Array.from(raw).buffer}]});file.dispatchEvent(new window.Event('change',{bubbles:true}))});
  await act(async()=>[...host.querySelectorAll('label')].find(e=>e.textContent.includes('确认具有结算原文')).querySelector('input').click());
  await click('归档基金结算文件');assert.equal(host.querySelector('fieldset').disabled,true);
  wrong=true;await click('核对结算原文归档');assert.equal(host.querySelector('fieldset').disabled,true);
  wrong=false;await click('核对结算原文归档');assert.equal(host.querySelector('fieldset').disabled,false);assert.equal(host.querySelector('[aria-label="结算订单"]').value,'');assert.equal(host.querySelector('[aria-label="结算核对理由"]').value,'另一个结算草稿保留');assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('split settlement receipts show pending progress until every cash leg is present', async () => {
  const split = { part_count: 2, total_actual_amount: '22', total_fee_amount: '2' };
  const first = { ...receipt, receipt: { ...receipt.receipt, preview: { ...preview, file: { ...source, wire: { ...wire, split: { ...split, part_index: 1 } } }, amounts: { ...preview.amounts, actual_amount: '11', cash_amount: '-11', fee_amount: '1' } } } };
  const second = { ...first, receipt: { ...first.receipt, preview: { ...first.receipt.preview, id: 'token-2', file: { ...source, id: 'file-2', wire: { ...wire, source_ref: 'cash-2', split: { ...split, part_index: 2 } } } } } };
  let complete = false;
  const request = async operation => operation.action === 'fund_settlement_view'
    ? { fund_settlement_view: { files: [], receipts: complete ? [first, second] : [first] } }
    : { fund_orders_view: { rows: [] } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(FundSettlementPanel, { readonly: true, request })));
    await act(async () => host.querySelector('button').click());
    assert.match(host.textContent, /已保存 1\/2 笔独立结算/);
    assert.match(host.textContent, /尚未齐全/);
    complete = true;
    await act(async () => host.querySelector('button').click());
    assert.match(host.textContent, /已保存 2\/2 笔独立结算/);
    assert.doesNotMatch(host.textContent, /尚未齐全/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('merged debit shows one cash root and allocation progress across orders', async () => {
  const merge = { allocation_count: 2, cash_source: 'bank', cash_source_ref: 'debit-1', total_actual_amount: '22', total_fee_amount: '2' };
  const first = { ...receipt, receipt: { ...receipt.receipt, preview: { ...preview, file: { ...source, wire: { ...wire, source: 'allocation', source_ref: 'order-1', merge: { ...merge, allocation_index: 1 } } }, amounts: { ...preview.amounts, actual_amount: '11', cash_amount: '-22', fee_amount: '1' } } } };
  const second = { ...first, receipt: { ...first.receipt, preview: { ...first.receipt.preview, id: 'token-2', file: { ...source, id: 'file-2', order_id: 'order-2', wire: { ...wire, source: 'allocation', source_ref: 'order-2', merge: { ...merge, allocation_index: 2 } } } } } };
  let complete = false;
  const request = async operation => operation.action === 'fund_settlement_view'
    ? { fund_settlement_view: { files: [], receipts: complete ? [first, second] : [first] } }
    : { fund_orders_view: { rows: [] } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(FundSettlementPanel, { readonly: true, request })));
    await act(async () => host.querySelector('button').click());
    assert.match(host.textContent, /已分配 1\/2 个订单/);
    assert.match(host.textContent, /同一现金事件/);
    assert.match(host.textContent, /尚未齐全/);
    complete = true;
    await act(async () => host.querySelector('button').click());
    assert.match(host.textContent, /已分配 2\/2 个订单/);
    assert.doesNotMatch(host.textContent, /尚未齐全/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
