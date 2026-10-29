import assert from 'node:assert/strict';

async function ready(c,label){await c.waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled&&!x.closest('fieldset')?.disabled)`);assert.equal(await c.click(label),true);}
export async function prepareMixedIncome(c,s){
 await c.page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
 await c.waitFor(`!!document.querySelector('.ledger-form')&&!document.querySelector('.ledger-form')?.closest('fieldset')?.disabled`);
 for(const [label,value] of [['现金变化','102'],['事件时点','2026-09-20T00:00'],['同一时点的明确顺序','2'],['来源依据','Synthetic actual receipt: principal 100 + interest 3 - tax 1 - penalty 0 = 102 USD; rate not supplied']])assert.equal(await c.fillLedger(label,value),true);
 await c.page.evaluate(`document.querySelector('.ledger-form').closest('form').requestSubmit()`);await c.waitFor(`!!document.querySelector('.ledger-preview')`);await c.page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]').click()`);await ready(c,'确认写入');await c.waitFor(`!document.querySelector('.ledger-preview')`);
 await c.page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);
 const q='[aria-label="核对到期或提前支取"]';await c.waitFor(`!!document.querySelector('${q}')&&!document.querySelector('${q} fieldset')?.disabled`);await c.page.evaluate(`document.querySelector('${q}').open=true`);
 const deposit=await c.page.evaluate(`document.querySelector('${q} fieldset > label:nth-of-type(1) select option:not([value=""])').value`);assert.equal(await c.choose(`${q} fieldset > label:nth-of-type(1) select`,deposit),true);assert.equal(await c.choose(`${q} fieldset > label:nth-of-type(2) select`,'early_withdrawal'),true);
 const receipt=await c.page.evaluate(`[...document.querySelectorAll('${q} fieldset > label:nth-of-type(3) select option')].find(x=>x.textContent.includes('102'))?.value`);assert(receipt);assert.equal(await c.choose(`${q} fieldset > label:nth-of-type(3) select`,receipt),true);
 for(const [index,value] of [[1,'3'],[2,'1'],[3,'0']])assert.equal(await c.fill(`${q} .comparison-grid label:nth-child(${index}) input`,value),true);
 assert.equal(await c.fill(`${q} fieldset > label:nth-of-type(4) input`,'Synthetic confirmed receipt principal 100 interest 3 tax 1 penalty 0; actual net interest 2 USD; no supplied rate'),true);await c.page.evaluate(`document.querySelector('${q} input[type=checkbox]').click()`);await ready(c,'确认结清');await c.waitFor(`document.querySelector('[aria-label="定期存款"] article')?.innerText.includes('提前支取')`);
 await c.page.evaluate(`document.querySelector('button[aria-label="基金中心"]').click()`);await c.waitFor(`!!document.querySelector('[aria-label="手工抄录基金对账单"]')`);
 const fundAccount=await c.page.evaluate(`[...document.querySelectorAll('select[aria-label="本地基金账户"] option')].find(x=>x.textContent.includes('Synthetic mixed fund account'))?.value`);assert(fundAccount);assert.equal(await c.choose('select[aria-label="本地基金账户"]',fundAccount),true);
 await c.waitFor(`!document.querySelector('[aria-label="手工抄录基金对账单"]')?.innerText.includes('当前账户未启用手工抄录')&&!!document.querySelector('input[aria-label="抄录基金标识"]')&&!document.querySelector('input[aria-label="抄录基金标识"]').disabled`);await c.page.evaluate(`document.querySelector('[aria-label="手工抄录基金对账单"]').open=true`);
 for(const [label,value] of [['抄录基金标识','MIXED'],['抄录基金份额','10'],['抄录基金净值','3'],['抄录份额截止','2026-09-20'],['抄录净值日期','2026-09-20'],['抄录披露日期','2026-09-20'],['抄录原件来源','Synthetic next statement same confirmed 10 shares NAV 3 CNY; external unverified']])assert.equal(await c.fill(`input[aria-label="${label}"]`,value),true);
 assert.equal(await c.choose('select[aria-label="抄录净值状态"]','confirmed'),true);await c.page.evaluate(`document.querySelectorAll('[aria-label="手工抄录基金对账单"] input[type=checkbox]:not(:checked)').forEach(x=>x.click())`);
 const manual=await c.page.evaluate(`({account:document.querySelector('select[aria-label="本地基金账户"]').value,inputs:[...document.querySelectorAll('[aria-label="手工抄录基金对账单"] input')].map(x=>({label:x.getAttribute('aria-label'),value:x.type==='checkbox'?x.checked:x.value,disabled:x.disabled})),button:document.querySelector('[aria-label="手工抄录基金对账单"] button').disabled})`);console.log('G10 second statement normal form state:',JSON.stringify(manual));assert.equal(manual.button,false,'second statement must have ready normal confirmed controls');
 await ready(c,'归档并预览手工抄录');await c.waitFor(`!!document.querySelector('[aria-label="基金声明确认预览"]')`);await c.page.evaluate(`document.querySelector('[aria-label="基金声明确认预览"] input[type=checkbox]').click()`);await ready(c,'明确确认基金声明');await c.waitFor(`!document.querySelector('[aria-label="基金声明确认预览"]')`);
 s.income=true;s.total='1047';s.pnl='24';s.fundValue='6';s.cash='801';s.termPrincipal='0';
}
export async function visibleMixedContribution(c,s){
 const container=`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent==='收益冻结 ${s.positive.id}')`;
 await c.page.evaluate(`${container}.open=true`);
 for(const label of ['读取账户金额贡献','读取已结清定存净利息']){
  await c.waitFor(`!![...${container}.querySelectorAll('button')].find(x=>x.textContent===${JSON.stringify(label)}&&!x.disabled)`);
  await c.page.evaluate(`[...${container}.querySelectorAll('button')].find(x=>x.textContent===${JSON.stringify(label)}).click()`);
 }
 await c.waitFor(`${container}.innerText.includes('总金额贡献：24 USD')&&${container}.innerText.includes('已证明定存净利息小计：2 USD')`);
 const text=await c.page.evaluate(`${container}.querySelector('[aria-label="冻结收益账户贡献读取"]').innerText`);assert.match(text,/账本账户 .*：22 USD/);assert.match(text,/基金持仓 .*：2 USD/);assert.match(text,/原币利息 3、税费 1、罚金 0，净额 2 USD/);assert.match(text,/可加总归因保持未知/);return text;
}
