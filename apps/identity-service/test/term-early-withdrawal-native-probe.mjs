import assert from 'node:assert/strict';

async function ready(context,label){
 await context.waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled&&!x.closest('fieldset')?.disabled)`);
 assert.equal(await context.click(label),true);
}
async function read(context){
 await ready(context,'刷新存款与现金');
 await context.waitFor(`!!document.querySelector('[aria-label="定期存款"] article')&&![...document.querySelectorAll('[aria-label="定期存款"] button')].find(x=>x.textContent==='刷新存款与现金')?.disabled`);
 // Corroborating read only; all writes above/below go through normal GUI controls.
 await context.page.evaluate(`(()=>{window.__termRead={pending:true};(async()=>{const invoke=window.__TAURI_INTERNALS__.invoke;const session=await invoke('identity_action',{request:{action:'boot'}});const account=document.querySelector('select[aria-label="当前账户"]').value;const result=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation:{action:'term_deposit_read',account}}});window.__termRead={pending:false,result};})().catch(e=>window.__termRead={pending:false,error:String(e)});})()`);
 await context.waitFor(`window.__termRead?.pending===false`);
 const observed=await context.page.evaluate(`window.__termRead`);assert.equal(observed.error,undefined);
 assert.equal(observed.result.error,null);return observed.result.finance;
}
async function cash(context,amount,date,source){
 const {page,fillLedger,waitFor}=context;
 await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
 await waitFor(`!!document.querySelector('.ledger-form')&&!document.querySelector('.ledger-form')?.closest('fieldset')?.disabled`);
 for(const [label,value] of [['现金变化',amount],['事件时点',date],['来源依据',source]])assert.equal(await fillLedger(label,value),true);
 await page.evaluate(`document.querySelector('.ledger-form').closest('form').requestSubmit()`);
 await waitFor(`!!document.querySelector('.ledger-preview')`);
 await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]').click()`);
 await ready(context,'确认写入');
 await waitFor(`!document.querySelector('.ledger-preview')`);
}
export async function runTermEarlyProbe(context){
 const {page,waitFor,fill,choose}=context;
 const account=await page.evaluate(`document.querySelector('select[aria-label="当前账户"]').value`);
 assert.match(account,/^[0-9a-f]{32}$/);
 await cash(context,'-1000','2026-09-02T00:00','Synthetic early contract funding -1000 USD');
 await page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);
 await waitFor(`!!document.querySelector('[aria-label="定期存款"] select option:not([value=""])')&&!document.querySelector('[aria-label="定期存款"] fieldset')?.disabled`);
 await page.evaluate(`document.querySelector('[aria-label="定期存款"] details').open=true`);
 const funding=await page.evaluate(`document.querySelector('[aria-label="定期存款"] select option:not([value=""])').value`);
 assert.equal(await choose('[aria-label="定期存款"] select',funding),true);
 assert.equal(await fill('[aria-label="合同到期日（UTC 日期时间）"]','2026-10-02T00:00'),true);
 const contract='Synthetic term contract: principal 1000 USD; maturity 2026-10-02; rate not supplied; actual receipt allocation only';
 assert.equal(await fill('[aria-label="定期存款"] details input:not([type])',contract),true);
 assert.equal(await page.evaluate(`(()=>{const b=[...document.querySelectorAll('[aria-label="定期存款"] button')].find(x=>x.textContent==='确认登记');return b.disabled})()`),true);
 await page.evaluate(`document.querySelector('[aria-label="定期存款"] details input[type=checkbox]').click()`);
 await ready(context,'确认登记');
 await waitFor(`!!document.querySelector('[aria-label="定期存款"] article')||!!document.querySelector('[aria-label="定期存款"] [role="alert"]')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="定期存款"] [role="alert"]')?.textContent??''`),'');
 const opened=await read(context);const original=opened.term_deposits[0];
 assert.equal(original.terms.principal,'1000');assert.equal(original.terms.funding_cash_root,funding);
 assert.equal(original.terms.context.account,account);assert.equal(original.funding_cash.amount,'-1000');
 assert.equal(original.settlement,null);assert.equal(original.projection.outstanding_principal,'1000');
 assert.equal(opened.snapshot.view.cash,'0');
 await cash(context,'996','2026-09-16T00:00','Synthetic early receipt: principal 1000 + actual interest 1 - tax 0 - penalty 5 = 996 USD');
 await page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);
 const selector='[aria-label="核对到期或提前支取"]';
 await waitFor(`!!document.querySelector('${selector}')&&!document.querySelector('${selector} fieldset')?.disabled`);
 await page.evaluate(`document.querySelector('${selector}').open=true`);
 assert.equal(await choose(`${selector} fieldset > label:nth-of-type(1) select`,original.terms.id),true);
 assert.equal(await choose(`${selector} fieldset > label:nth-of-type(2) select`,'early_withdrawal'),true);
 const receipt=await page.evaluate(`document.querySelector('${selector} fieldset > label:nth-of-type(3) select option:not([value=""])').value`);
 assert.notEqual(receipt,funding);assert.equal(await choose(`${selector} fieldset > label:nth-of-type(3) select`,receipt),true);
 for(const [index,value] of [[1,'1'],[2,'0'],[3,'5']])assert.equal(await fill(`${selector} .comparison-grid label:nth-child(${index}) input`,value),true);
 const evidence='Synthetic early withdrawal receipt 996 USD; actual interest 1; tax 0; contractual penalty 5; rate unknown';
 assert.equal(await fill(`${selector} fieldset > label:nth-of-type(4) input`,evidence),true);
 assert.equal(await page.evaluate(`([...document.querySelectorAll('${selector} button')].find(x=>x.textContent==='确认结清')).disabled`),true);
 // Missing amount and inconsistent allocation must leave the original contract open.
 for(const invalidInterest of ['', '2']){
  assert.equal(await fill(`${selector} .comparison-grid label:nth-child(1) input`,invalidInterest),true);
  await page.evaluate(`document.querySelector('${selector} input[type=checkbox]').click()`);
  await ready(context,'确认结清');
  await waitFor(`!!document.querySelector('[aria-label="定期存款"] [role="alert"]')&&!document.querySelector('${selector} fieldset')?.disabled`);
  assert.equal(await page.evaluate(`document.querySelector('${selector} .comparison-grid label:nth-child(1) input').value`),invalidInterest);
  const rejected=await read(context);assert.deepEqual(rejected.term_deposits[0].terms,original.terms);
  assert.equal(rejected.term_deposits[0].settlement,null);assert.equal(rejected.snapshot.view.cash,'996');
  assert.equal(rejected.snapshot.cash_events.length,2);
 }
 assert.equal(await fill(`${selector} .comparison-grid label:nth-child(1) input`,'1'),true);
 await page.evaluate(`document.querySelector('${selector} input[type=checkbox]').click()`);
 await ready(context,'确认结清');
 await waitFor(`document.querySelector('[aria-label="定期存款"] article')?.innerText.includes('提前支取')||!!document.querySelector('[aria-label="定期存款"] [role="alert"]')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="定期存款"] [role="alert"]')?.textContent??''`),'');
 const final=await read(context);const row=final.term_deposits[0];
 assert.deepEqual(row.terms,original.terms);assert.deepEqual(row.funding_cash,original.funding_cash);
 assert.equal(row.projection.status,'closed_early');assert.equal(row.projection.outstanding_principal,'0');
 assert.equal(row.projection.actual_interest,'1');assert.equal(row.projection.net_interest,'-4');
 assert.equal(row.settlement.interest,'1');assert.equal(row.settlement.tax,'0');assert.equal(row.settlement.penalty,'5');
 assert.equal(row.settlement.receipt_cash_root,receipt);assert.equal(row.receipt_cash.amount,'996');
 assert.ok(Number(row.settlement.settled_ms)<Number(row.terms.maturity_ms));
 assert.equal(final.snapshot.view.cash,'996');assert.equal(final.snapshot.view.cash_fact_balance,'996');
 assert.equal(final.snapshot.account.opening,'1000');
 assert.equal((1000n+final.snapshot.cash_events.reduce((total,x)=>total+BigInt(x.event.action.fact.amount),0n)).toString(),'996');
 const visible=await page.evaluate(`document.querySelector('[aria-label="定存 ${row.terms.id}"]').innerText`);
 assert.match(visible,/提前支取/);assert.match(visible,/实际利息 1 · 税额 0 · 扣费 5 · 净利息 -4 USD/);
 await page.evaluate(`document.querySelector('[aria-label="定存 ${row.terms.id}"] details').open=true`);
 const sourceText=await page.evaluate(`document.querySelector('[aria-label="定存 ${row.terms.id}"]').innerText`);
 assert.ok(sourceText.includes(contract));assert.ok(sourceText.includes(evidence));
 assert.equal(Buffer.from(row.terms.evidence.raw).toString('utf8'),contract);
 assert.equal(Buffer.from(row.settlement.evidence.raw).toString('utf8'),evidence);
 assert.equal(final.snapshot.cash_events.length,2);
 assert.deepEqual(final.snapshot.cash_events.map(x=>x.event.action.fact.amount).sort(),['-1000','996']);
 return {account,row,cash:final.snapshot.cash_events,contract,evidence};
}
export async function verifyTermEarlyReopened(context,saved){
 const {page,waitFor,choose}=context;
 await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
 await waitFor(`!!document.querySelector('select[aria-label="当前账户"] option[value="${saved.account}"]')`);
 assert.equal(await choose('select[aria-label="当前账户"]',saved.account),true);
 await page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);
 await waitFor(`!!document.querySelector('[aria-label="定存 ${saved.row.terms.id}"]')`);
 const reread=await read(context);
 assert.deepEqual(reread.term_deposits,[saved.row]);assert.deepEqual(reread.snapshot.cash_events,saved.cash);
 assert.equal(reread.snapshot.view.cash,'996');assert.equal(reread.snapshot.view.cash_fact_balance,'996');
 const text=await page.evaluate(`document.querySelector('[aria-label="定存 ${saved.row.terms.id}"]').innerText`);
 assert.match(text,/提前支取/);assert.match(text,/实际到账 996/);
 await page.evaluate(`document.querySelector('[aria-label="定存 ${saved.row.terms.id}"] details').open=true`);
 const sourceText=await page.evaluate(`document.querySelector('[aria-label="定存 ${saved.row.terms.id}"]').innerText`);
 assert.ok(sourceText.includes(saved.contract));assert.ok(sourceText.includes(saved.evidence));
}
