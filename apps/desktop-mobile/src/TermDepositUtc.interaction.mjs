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

test('settled imported receipt keeps the same token when confirmation response is uncertain', async () => {
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const account={id:'a'.repeat(32),label:'Synthetic USD',currency:'USD'};
  const deposit='b'.repeat(32),funding='c'.repeat(32),receipt='d'.repeat(32),token='e'.repeat(32),file='f'.repeat(32);
  const opened=Date.UTC(2026,8,2,12),settled=Date.UTC(2026,8,10,12);
  const before={terms:{id:deposit,principal:'100',opened_ms:String(opened),maturity_ms:String(Date.UTC(2026,8,9)),funding_cash_root:funding,evidence:{source:'synthetic',natural_key:'original'}},funding_revisions:[],maturity_revisions:[],settled_cash_corrections:[],settlement_revisions:[],settlement:{id:'1'.repeat(32),settled_ms:String(settled),interest:'3',tax:'1',penalty:'0',receipt_cash_root:receipt,evidence:{source:'synthetic',natural_key:'settlement'}},projection:{status:'closed_matured',outstanding_principal:'0',actual_interest:'3',net_interest:'2'},funding_cash:{id:funding,amount:'-100',effective_ms:String(opened)},receipt_cash:{id:receipt,amount:'102',effective_ms:String(settled)}};
  const after={...before,settled_cash_corrections:[{id:token,previous_revision:before.settlement.id,previous_principal:'100',previous_opened_ms:String(opened),previous_funding_cash_root:funding,previous_settled_ms:String(settled),previous_receipt_cash_root:receipt,principal:'120',opened_ms:String(opened),funding_cash_root:'2'.repeat(32),settled_ms:String(settled),receipt_cash_root:'3'.repeat(32),recorded_ms:String(settled),evidence:{source:'synthetic',natural_key:'correction'}}],terms:{...before.terms,principal:'120',funding_cash_root:'2'.repeat(32)},settlement:{...before.settlement,receipt_cash_root:'3'.repeat(32)},funding_cash:{...before.funding_cash,amount:'-120'},receipt_cash:{...before.receipt_cash,amount:'122'}};
  const snapshot={account,cash_events:[],reversible_cash_ids:[funding],view:{cash:'1002'}};
  const source=(line,amount)=>({file_id:file,raw_sha256:'4'.repeat(64),source_line:line,source_account:'U_SYN',settlement_date:'2026-09-10',amount,currency:'USD',effective_ms:settled,offset_minutes:0,possible_duplicate_events:[]});
  const calls=[];
  const request=async operation=>{calls.push(operation);
    if(operation.action==='term_deposit_read')return {term_deposits:[before],snapshot};
    if(operation.action==='term_deposit_imported_settlement_correction_preview')return {term_imported_settlement_correction_preview:{token,before,after,cash_before:snapshot,cash_after:snapshot,funding_source:null,receipt_source:source(11,'122'),original_funding_source:null,original_receipt_source:source(10,'102')}};
    if(operation.action==='term_deposit_imported_settlement_correction_confirm'){
      if(calls.filter(call=>call.action===operation.action).length===1)throw Error('synthetic response lost');
      return {term_imported_settlement_correction_confirmation:{already_confirmed:true,view:after,snapshot},term_deposits:[after],snapshot};
    }
    throw Error(`unexpected ${operation.action}`);
  };
  const set=async(label,value,eventType='input')=>act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);const owner=input.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(owner,'value').set.call(input,value);input.dispatchEvent(new Event(eventType,{bubbles:true}));});
  try{
    await act(async()=>root.render(createElement(TermDepositPanel,{account,readonly:false,request})));
    const panel=host.querySelector('[aria-label="更正已结清定存导入现金来源"]');assert.ok(panel);
    await act(async()=>panel.querySelector('summary').click());
    await set('待更正含导入根定存',deposit,'change');
    await set('含导入根更正本金','120');
    await set('已结清替代到账文件 ID',file);await set('已结清替代到账原文行','11');
    await set('已结清替代到账偏移','0');await set('已结清替代到账映射依据','same U_SYN account');
    await set('已结清导入纠错依据','synthetic corrected bank receipt');
    await act(async()=>[...panel.querySelectorAll('button')].find(button=>button.textContent==='预览已结清导入来源两端更正').click());
    const draft=calls.find(call=>call.action==='term_deposit_imported_settlement_correction_preview')?.draft;
    assert.equal(draft.base.account,account.id);assert.equal(draft.funding_source,null);
    assert.equal(draft.receipt_source.source_line,11);assert.equal(draft.receipt_source.effective_ms,settled);
    assert.match(panel.textContent,/到账旧根.*原文行 10.*到账替代.*原文行 11/s);
    await act(async()=>panel.querySelector('[aria-label="本人确认已结清导入来源两端更正"]').click());
    const confirm=()=>[...panel.querySelectorAll('button')].find(button=>button.textContent.includes('确认已结清导入来源更正')||button.textContent.includes('按同一令牌核对已结清导入纠错回执'));
    await act(async()=>confirm().click());
    assert.equal(panel.querySelector('[aria-label="已结清导入来源两端纠错预览"] button:last-of-type').disabled,true,'uncertain result must not allow cancellation');
    await act(async()=>confirm().click());
    assert.deepEqual(calls.filter(call=>call.action==='term_deposit_imported_settlement_correction_confirm').map(call=>call.token),[token,token]);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('imported funding correction reviews an exact archived replacement row before confirmation', async () => {
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const account={id:'a'.repeat(32),label:'Synthetic USD',currency:'USD'};
  const deposit='b'.repeat(32),oldRoot='c'.repeat(32),newRoot='d'.repeat(32);
  const opened=Date.UTC(2026,8,1),replacementTime=Date.UTC(2026,8,2);
  const before={terms:{id:deposit,principal:'100',opened_ms:String(opened),maturity_ms:String(Date.UTC(2026,9,1)),funding_cash_root:oldRoot,evidence:{source:'synthetic',natural_key:'original'}},
    funding_revisions:[],maturity_revisions:[],settlement:null,settlement_revisions:[],projection:{status:'active',outstanding_principal:'100',actual_interest:null,net_interest:null},
    funding_cash:{id:oldRoot,amount:'-100',effective_ms:String(opened)},receipt_cash:null};
  const after={...before,terms:{...before.terms,principal:'120',opened_ms:String(replacementTime),funding_cash_root:newRoot},funding_cash:{id:newRoot,amount:'-120',effective_ms:String(replacementTime)},
    funding_revisions:[{id:'e'.repeat(32),previous_revision:deposit,previous_principal:'100',previous_opened_ms:String(opened),previous_cash_root:oldRoot,
      principal:'120',opened_ms:String(replacementTime),funding_cash_root:newRoot,recorded_ms:String(Date.UTC(2026,8,3)),evidence:{source:'synthetic',natural_key:'revision',raw:[...Buffer.from('corrected statement')]}}]};
  const snapshot={account,cash_events:[],reversible_cash_ids:[],view:{cash:'900'}};
  const calls=[];
  const request=async operation=>{calls.push(operation);
    if(operation.action==='term_deposit_read')return {term_deposits:[before],snapshot};
    if(operation.action==='term_deposit_imported_funding_preview')return {term_imported_funding_preview:{token:'e'.repeat(32),before,after,cash_before:snapshot,cash_after:{...snapshot,view:{cash:'880'}},
      source:{file_id:'f'.repeat(32),raw_sha256:'1'.repeat(64),source_line:9,source_account:'U_SYN',settlement_date:'2026-09-02',amount:'-120',currency:'USD',possible_duplicate_events:[]},
      original_source:{event_id:oldRoot,file_id:'f'.repeat(32),raw_sha256:'1'.repeat(64),source_line:8,source_account:'U_SYN',settlement_date:'2026-09-01',amount:'-100',currency:'USD',recorded_ms:String(opened)}}};
    if(operation.action==='term_deposit_imported_funding_confirm')return {term_imported_funding_confirmation:{already_confirmed:false,view:after,snapshot},term_deposits:[after],snapshot:{...snapshot,view:{cash:'880'}}};
    throw Error(`unexpected ${operation.action}`);
  };
  const set=async(label,value,eventType='input')=>act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);
    const owner=input.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(owner,'value').set.call(input,value);input.dispatchEvent(new Event(eventType,{bubbles:true}));});
  try{
    await act(async()=>root.render(createElement(TermDepositPanel,{account,readonly:false,request})));
    const panel=host.querySelector('[aria-label="更正定存导入现金开户来源"]');assert.ok(panel);
    await act(async()=>panel.querySelector('summary').click());
    await set('待更正导入定存',deposit,'change');
    await set('替代活动报表文件 ID','f'.repeat(32));await set('替代活动报表原文行号','9');
    await set('替代导入现金 UTC 时点','2026-09-02T00:00');await set('替代来源 UTC 偏移','0');
    await set('替代来源账户映射依据','same broker account');await set('导入开户纠错依据','corrected statement');
    await act(async()=>[...panel.querySelectorAll('button')].find(button=>button.textContent==='预览导入来源与定存更正').click());
    const draft=calls.find(call=>call.action==='term_deposit_imported_funding_preview')?.draft;
    assert.equal(draft.deposit_id,deposit);assert.equal(draft.source_line,9);assert.equal(draft.effective_ms,replacementTime);
    assert.match(panel.textContent,/原文行 8.*-100 USD.*原文行 9.*-120 USD/s);
    assert.equal(calls.filter(call=>call.action==='term_deposit_imported_funding_confirm').length,0);
    await act(async()=>panel.querySelector('[aria-label="本人确认导入来源更正"]').click());
    await act(async()=>[...panel.querySelectorAll('button')].find(button=>button.textContent==='确认导入来源与定存更正').click());
    assert.equal(calls.filter(call=>call.action==='term_deposit_imported_funding_confirm').length,1);
    assert.match(host.textContent,/开户本金与现金更正历史/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('manual funding correction previews original and replacement before one confirmation', async () => {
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
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'term_deposit_read') return { term_deposits: [before], snapshot };
    if (operation.action === 'term_deposit_funding_preview') return { term_funding_preview: { token: 'e'.repeat(32), before, after, cash_before: snapshot, cash_after: { ...snapshot, view: { cash: '880' } } } };
    if (operation.action === 'term_deposit_funding_confirm') return { term_funding_confirmation: { already_confirmed: false, view: after, snapshot }, term_deposits: [after], snapshot: { ...snapshot, view: { cash: '880' } } };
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
    assert.equal(calls.filter(call => call.action === 'term_deposit_funding_confirm').length, 1);
    assert.match(host.textContent, /开户本金与现金更正历史/);
    assert.match(host.textContent, /corrected bank statement/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('settled manual correction reviews both UTC cash roots before one confirmation', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const account = { id: 'a'.repeat(32), label: 'Synthetic account', currency: 'USD' };
  const deposit = 'c'.repeat(32), funding = 'b'.repeat(32), receipt = 'd'.repeat(32);
  const opened = Date.UTC(2026, 8, 1), settled = Date.UTC(2026, 9, 1);
  const before = { terms: { id: deposit, principal: '100', opened_ms: String(opened), maturity_ms: String(Date.UTC(2026, 8, 30)), funding_cash_root: funding, evidence: { source: 'synthetic', natural_key: 'original' } },
    funding_revisions: [], settled_cash_corrections: [], maturity_revisions: [], settlement_revisions: [],
    settlement: { id: 'f'.repeat(32), settled_ms: String(settled), interest: '3', tax: '1', penalty: '0', receipt_cash_root: receipt, evidence: { source: 'synthetic', natural_key: 'settlement' } },
    projection: { status: 'closed_matured', outstanding_principal: '0', actual_interest: '3', net_interest: '2' },
    funding_cash: { id: funding, amount: '-100', effective_ms: String(opened) }, receipt_cash: { id: receipt, amount: '102', effective_ms: String(settled) } };
  const after = { ...before, terms: { ...before.terms, principal: '120', funding_cash_root: '1'.repeat(32) },
    settlement: { ...before.settlement, receipt_cash_root: '2'.repeat(32) },
    funding_cash: { id: '1'.repeat(32), amount: '-120', effective_ms: String(opened) },
    receipt_cash: { id: '2'.repeat(32), amount: '122', effective_ms: String(settled) },
    settled_cash_corrections: [{ id: 'e'.repeat(32), previous_revision: before.settlement.id,
      previous_principal: '100', previous_opened_ms: String(opened), previous_funding_cash_root: funding,
      previous_settled_ms: String(settled), previous_receipt_cash_root: receipt,
      principal: '120', opened_ms: String(opened), funding_cash_root: '1'.repeat(32),
      settled_ms: String(settled), receipt_cash_root: '2'.repeat(32), recorded_ms: String(Date.UTC(2026, 9, 2)),
      evidence: { source: 'synthetic', natural_key: 'correction', raw: [...Buffer.from('original bank proof')] } }] };
  const snapshot = { account, cash_events: [], reversible_cash_ids: [funding, receipt], view: { cash: '1002' } };
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'term_deposit_read') return { term_deposits: [before], snapshot };
    if (operation.action === 'term_deposit_settlement_correction_preview') return { term_settlement_correction_preview: { token: 'e'.repeat(32), before, after, cash_before: snapshot, cash_after: { ...snapshot, view: { cash: '1002' } } } };
    if (operation.action === 'term_deposit_settlement_correction_confirm') return { term_settlement_correction_confirmation: { already_confirmed: false, view: after, snapshot }, term_deposits: [after], snapshot };
    throw Error(`unexpected operation ${operation.action}`);
  };
  const set = async (input, value, eventType = 'input') => act(async () => {
    const owner = input.tagName === 'SELECT' ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(owner, 'value').set.call(input, value);
    input.dispatchEvent(new Event(eventType, { bubbles: true }));
  });
  try {
    await act(async () => root.render(createElement(TermDepositPanel, { account, readonly: false, request })));
    const panel = host.querySelector('[aria-label="更正已结清定存两端人工现金"]');
    assert.ok(panel);
    await act(async () => panel.querySelector('summary').click());
    await set(panel.querySelector('select'), deposit, 'change');
    await set(panel.querySelector('[aria-label="已结清更正后本金"]'), '120');
    await set(panel.querySelector('[aria-label="已结清纠错原始凭证"]'), 'original bank proof');
    await act(async () => [...panel.querySelectorAll('button')].find(button => button.textContent === '预览两端现金与定存更正').click());
    const draft = calls.find(call => call.action === 'term_deposit_settlement_correction_preview')?.draft;
    assert.equal(draft.expected_funding_revision, deposit);
    assert.equal(draft.expected_settlement_revision, before.settlement.id);
    assert.equal(draft.opened_ms, opened);
    assert.equal(draft.settled_ms, settled);
    assert.equal(calls.filter(call => call.action === 'term_deposit_settlement_correction_confirm').length, 0);
    assert.match(panel.textContent, /结清到账 102 → 122/);
    await act(async () => panel.querySelector('[aria-label="本人确认两端现金更正"]').click());
    await act(async () => [...panel.querySelectorAll('button')].find(button => button.textContent === '确认两端现金与定存更正').click());
    assert.equal(calls.filter(call => call.action === 'term_deposit_settlement_correction_confirm').length, 1);
    assert.match(host.textContent, /已结清两端现金纠错历史/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('confirmed term-deposit maturity uses the labelled UTC time on an east-eight host', async () => {
  const oldTimezone = process.env.TZ;
  process.env.TZ = 'Asia/Shanghai';
  try {
    assert.equal(new Date('2026-10-01T00:00:00Z').getTimezoneOffset(), -480);
    const host = document.createElement('div'); document.body.append(host);
    const root = createRoot(host);
    const account = { id: 'a'.repeat(32), label: 'Synthetic account', currency: 'USD' };
    const funding = 'b'.repeat(32);
    const calls = [];
    const request = async operation => {
      calls.push(operation);
      if (operation.action === 'term_deposit_read') return { term_deposits: [], snapshot: { account, cash_events: [
        { root: funding, event: { action: { fact: { amount: '-100', effective_ms: String(Date.UTC(2026, 8, 1)) } } } },
      ] } };
      if (operation.action === 'term_deposit_open') return { term_deposits: [] };
      throw Error(`unexpected operation ${operation.action}`);
    };
    await act(async () => root.render(createElement(TermDepositPanel, { account, readonly: false, request })));
    const set = async (input, value, eventType) => act(async () => {
      Object.getOwnPropertyDescriptor(input.tagName === 'SELECT' ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(input, value);
      input.dispatchEvent(new Event(eventType, { bubbles: true }));
    });
    await set(host.querySelector('select'), funding, 'change');
    await set(host.querySelector('input[type="datetime-local"]'), '2026-10-01T00:00', 'input');
    await set([...host.querySelectorAll('label')].find(label => label.textContent.includes('存款凭证或来源依据')).querySelector('input'), 'synthetic bank deposit receipt', 'input');
    await act(async () => host.querySelector('input[type="checkbox"]').click());
    await act(async () => [...host.querySelectorAll('button')].find(button => button.textContent === '确认登记').click());
    const write = calls.find(operation => operation.action === 'term_deposit_open');
    assert.ok(write, 'the normal visible workflow must submit the reviewed deposit');
    assert.equal(write.maturity_ms, Date.UTC(2026, 9, 1), 'the host timezone must not shift the stated UTC maturity');
    await act(async () => root.unmount()); host.remove();
  } finally {
    if (oldTimezone === undefined) delete process.env.TZ; else process.env.TZ = oldTimezone;
  }
});

test('a reviewed maturity correction retains its exact prior revision and visible history', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const account = { id: 'a'.repeat(32), label: 'Synthetic account', currency: 'USD' };
  const deposit = 'c'.repeat(32);
  const original = Date.UTC(2026, 9, 1);
  const corrected = Date.UTC(2026, 9, 8);
  const base = { terms: { id: deposit, principal: '100', opened_ms: String(Date.UTC(2026, 8, 1)), maturity_ms: String(original), funding_cash_root: 'b'.repeat(32), evidence: { source: 'synthetic bank', natural_key: 'original' } }, maturity_revisions: [], settlement: null, projection: { status: 'active', outstanding_principal: '100', actual_interest: null, net_interest: null }, funding_cash: { id: 'b'.repeat(32), amount: '-100', effective_ms: String(Date.UTC(2026, 8, 1)) }, receipt_cash: null };
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'term_deposit_read') return { term_deposits: [base], snapshot: { account, cash_events: [] } };
    if (operation.action === 'term_deposit_revise_maturity') return { term_deposits: [{ ...base, terms: { ...base.terms, maturity_ms: String(corrected) }, maturity_revisions: [{ id: 'd'.repeat(32), previous_revision: deposit, previous_maturity_ms: String(original), maturity_ms: String(corrected), recorded_ms: String(Date.UTC(2026, 8, 20)), evidence: { source: 'synthetic correction', natural_key: 'revised', raw: [...Buffer.from('synthetic corrected contract')] } }] }] };
    throw Error(`unexpected operation ${operation.action}`);
  };
  try {
    await act(async () => root.render(createElement(TermDepositPanel, { account, readonly: false, request })));
    assert.match(host.textContent, /修订合同到期日/);
    const revise = [...host.querySelectorAll('details')].find(item => item.querySelector('summary')?.textContent === '修订合同到期日');
    assert.ok(revise);
    await act(async () => revise.querySelector('summary').click());
    const set = async (input, value, eventType) => act(async () => {
      Object.getOwnPropertyDescriptor(input.tagName === 'SELECT' ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(input, value);
      input.dispatchEvent(new Event(eventType, { bubbles: true }));
    });
    await set(revise.querySelector('select'), deposit, 'change');
    assert.match(revise.textContent, /2026-10-01 00:00:00\.000 UTC/);
    await set(revise.querySelector('input[type="datetime-local"]'), '2026-10-08T00:00', 'input');
    await set(revise.querySelector('input[type="text"]'), 'synthetic corrected contract', 'input');
    await act(async () => revise.querySelector('input[type="checkbox"]').click());
    await act(async () => [...revise.querySelectorAll('button')].find(button => button.textContent === '确认修订').click());
    const write = calls.find(operation => operation.action === 'term_deposit_revise_maturity');
    assert.ok(write);
    assert.equal(write.deposit_id, deposit);
    assert.equal(write.expected_revision, deposit);
    assert.equal(write.maturity_ms, corrected);
    assert.match(host.textContent, /原到期日/);
    assert.match(host.textContent, /2026-10-08 00:00:00\.000 UTC/);
    assert.match(host.textContent, /synthetic corrected contract/);
  } finally {
    await act(async () => root.unmount()); host.remove();
  }
});

test('settled deposit allocation correction keeps the same receipt and displays prior amounts', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const account = { id: 'a'.repeat(32), label: 'Synthetic account', currency: 'USD' };
  const deposit = 'c'.repeat(32), settlementId = 'd'.repeat(32), receipt = 'e'.repeat(32);
  const base = { terms: { id: deposit, principal: '100', opened_ms: '20', maturity_ms: '30', funding_cash_root: 'b'.repeat(32), evidence: { source: 'synthetic bank', natural_key: 'original' } }, maturity_revisions: [],
    settlement: { id: settlementId, settled_ms: '31', interest: '3', tax: '1', penalty: '0', receipt_cash_root: receipt, evidence: { source: 'synthetic bank', natural_key: 'settlement' } }, settlement_revisions: [],
    projection: { status: 'closed_matured', outstanding_principal: '0', actual_interest: '3', net_interest: '2' }, funding_cash: { id: 'b'.repeat(32), amount: '-100', effective_ms: '20' }, receipt_cash: { id: receipt, amount: '102', effective_ms: '31' } };
  const calls = [];
  const request = async operation => {
    calls.push(operation);
    if (operation.action === 'term_deposit_read') return { term_deposits: [base], snapshot: { account, cash_events: [] } };
    if (operation.action === 'term_deposit_revise_allocation') return { term_deposits: [{ ...base,
      settlement: { ...base.settlement, interest: '4', tax: '2' },
      projection: { ...base.projection, actual_interest: '4' },
      settlement_revisions: [{ id: 'f'.repeat(32), previous_revision: settlementId,
        previous_interest: '3', previous_tax: '1', previous_penalty: '0', interest: '4', tax: '2', penalty: '0', recorded_ms: '40',
        evidence: { source: 'synthetic correction', natural_key: 'revision', raw: [...Buffer.from('corrected gross interest and tax')] } }] }] };
    throw Error(`unexpected operation ${operation.action}`);
  };
  try {
    await act(async () => root.render(createElement(TermDepositPanel, { account, readonly: false, request })));
    const revise = host.querySelector('[aria-label="修订结清金额分配"]');
    assert.ok(revise, 'settled deposit needs a visible correction entry');
    await act(async () => revise.querySelector('summary').click());
    const set = async (input, value, eventType) => act(async () => {
      Object.getOwnPropertyDescriptor(input.tagName === 'SELECT' ? window.HTMLSelectElement.prototype : window.HTMLInputElement.prototype, 'value').set.call(input, value);
      input.dispatchEvent(new Event(eventType, { bubbles: true }));
    });
    await set(revise.querySelector('select'), deposit, 'change');
    assert.match(revise.textContent, /到账 102 USD/);
    await set(revise.querySelector('input[aria-label="修订实际利息"]'), '4', 'input');
    await set(revise.querySelector('input[aria-label="修订税额"]'), '2', 'input');
    await set(revise.querySelector('input[aria-label="修订凭证依据"]'), 'corrected gross interest and tax', 'input');
    await act(async () => revise.querySelector('input[type="checkbox"]').click());
    await act(async () => [...revise.querySelectorAll('button')].find(button => button.textContent === '确认结清分配修订').click());
    const write = calls.find(operation => operation.action === 'term_deposit_revise_allocation');
    assert.ok(write);
    assert.equal(write.deposit_id, deposit);
    assert.equal(write.expected_revision, settlementId);
    assert.deepEqual([write.interest, write.tax, write.penalty], ['4', '2', '0']);
    assert.match(host.textContent, /结清金额分配修订历史/);
    assert.match(host.textContent, /原利息 3.*原税额 1/s);
    assert.match(host.textContent, /corrected gross interest and tax/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
