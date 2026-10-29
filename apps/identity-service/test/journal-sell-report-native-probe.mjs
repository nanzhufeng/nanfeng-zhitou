import assert from 'node:assert/strict';

export async function runSellReportLifecycleProbe({page,waitFor,fill,click,planId,decisionId,reviewId,restart}){
 const selector=s=>`document.querySelector(${JSON.stringify(s)})`;
 const plan=`details[aria-label="卖后计划 ${planId}"]`;
 const reportRows=()=>page.evaluate(`[...document.querySelectorAll('[aria-label="卖后确认报告历史"] details')].map(d=>({id:d.querySelector('summary')?.textContent.split(' · ').at(-1),text:d.textContent}))`);
 const fields=[['原卖出理由是否成立','仅复核原仓位控制理由，缺个股结果资料'],['当时信息与事后结果的区分','保留原决定知识截止，补充复盘不替代当时信息'],['是否受短期波动影响','尚无完整规范行情，不能判定短期波动'],['规则复核建议（不自动生效）','本人建议暂不修改规则'],['绝对表现未评估说明','缺规范个股三端价格，绝对表现未评估'],['基准表现未评估说明','缺基准来源，基准表现未评估'],['卖后复盘资料缺口','Missing source-backed individual prices and benchmark; no zero return'],['卖后复盘本版原因','本人到期初版']];
 await waitFor(`${selector('[aria-label="卖出后复盘跟踪"] [role="status"]')}?.textContent.includes('已保存并精确重读')`);
 const dueButton=await page.evaluate(`(()=>{const p=${selector(plan)};p.open=true;const b=[...p.querySelectorAll('button')].find(b=>b.textContent==='填写到期卖后复盘'&&!b.disabled);if(!b)return false;b.click();return true})()`);assert.equal(dueButton,true,'existing August sale has a naturally due one-month candidate');
 for(const [label,value] of fields)assert.equal(await fill(`[aria-label="${label}"]`,value),true,label);
 assert.equal(await fill('[aria-label="卖后补充复盘ID"]',reviewId),true);
 const save=async()=>{
  assert.equal(await click('预览到期卖后报告'),true);
  await waitFor(`!!${selector('[aria-label="卖后跟踪预览"]')}&&!${selector('[aria-label="确认卖后跟踪"]')}?.disabled`);
  const preview=await page.evaluate(`${selector('[aria-label="卖后跟踪预览"]')}?.textContent??''`);
  assert.match(preview,new RegExp(reviewId));assert.match(preview,/未冻结规范价格或基准表现/);assert.match(preview,/Missing source-backed individual prices/);
  await page.evaluate(`${selector('[aria-label="确认卖后跟踪"]')}.click()`);assert.equal(await click('确认保存卖后跟踪'),true);
  await waitFor(`!${selector('[aria-label="卖后跟踪预览"]')}&&!${selector('[aria-label="原卖出理由是否成立"]')}&&${selector('[aria-label="卖出后复盘跟踪"] [role="status"]')}?.textContent.includes('已保存并精确重读')`);
 };
 await save();const first=await reportRows();assert.equal(first.length,1);assert.match(first[0].text,/第 1 版/);
 const candidateText=await page.evaluate(`${selector(plan)}?.textContent??''`);assert.match(candidateText,/1 个月[\s\S]*已有确认报告/);
 const clickPlan=async(id,label)=>{const scope=`details[aria-label="卖后计划 ${id}"]`;await waitFor(`[...${selector(scope)}.querySelectorAll('button')].some(b=>b.textContent===${JSON.stringify(label)}&&!b.disabled)`);assert.equal(await page.evaluate(`(()=>{const p=${selector(scope)};p.open=true;const b=[...p.querySelectorAll('button')].find(b=>b.textContent===${JSON.stringify(label)}&&!b.disabled);if(!b)return false;b.click();return true})()`),true)};
 const appendPlan=async(id,label,reason)=>{
  const before=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="卖后计划 "]')].map(p=>p.getAttribute('aria-label'))`);
  await clickPlan(id,label);await waitFor(`!!${selector('[aria-label="卖后计划纠错理由"]')}&&!${selector('[aria-label="卖后计划纠错理由"]')}?.closest('fieldset')?.disabled`);
  assert.equal(await fill('[aria-label="卖后计划纠错理由"]',reason),true);
  assert.equal(await click('预览卖后计划'),true);await waitFor(`!!${selector('[aria-label="卖后跟踪预览"]')}&&!${selector('[aria-label="确认卖后跟踪"]')}?.disabled`);
  await page.evaluate(`${selector('[aria-label="确认卖后跟踪"]')}.click()`);assert.equal(await click('确认保存卖后跟踪'),true);
  await waitFor(`!${selector('[aria-label="卖后跟踪预览"]')}&&${selector('[aria-label="卖出后复盘跟踪"] [role="status"]')}?.textContent.includes('已保存并精确重读')`);
  const added=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="卖后计划 "]')].map(p=>p.getAttribute('aria-label')).filter(id=>!${JSON.stringify(before)}.includes(id))`);assert.equal(added.length,1);return added[0].replace('卖后计划 ','');
 };
 const revisedId=await appendPlan(planId,'修订卖后计划','本人补充跟踪计划版本，原报告保留');
 const revisedPlan=`details[aria-label="卖后计划 ${revisedId}"]`;
 assert.equal(await fill(`${revisedPlan} [aria-label="卖后计划撤销理由"]`,'本人暂停跟踪，保留原确认报告'),true);
 await clickPlan(revisedId,'预览撤销卖后计划');await waitFor(`!!${selector('[aria-label="卖后跟踪预览"]')}&&!${selector('[aria-label="确认卖后跟踪"]')}?.disabled`);
 await page.evaluate(`${selector('[aria-label="确认卖后跟踪"]')}.click()`);assert.equal(await click('确认保存卖后跟踪'),true);
 await waitFor(`!${selector('[aria-label="卖后跟踪预览"]')}&&${selector(revisedPlan+' [aria-label="卖后计划版本状态"]')}?.textContent.includes('已撤销')`);
 const restoredId=await appendPlan(revisedId,'恢复为新卖后计划版本','本人恢复为新版本，原到期候选与报告不继承完成');
 const restoredPlan=`details[aria-label="卖后计划 ${restoredId}"]`;
 const restoredText=await page.evaluate(`${selector(restoredPlan)}?.textContent??''`);assert.match(restoredText,/当前有效/);assert.doesNotMatch(restoredText,/已有确认报告/,'new plan candidates do not inherit original completed reports');
 assert.equal((await reportRows()).find(r=>r.id===first[0].id)?.text,first[0].text);
 assert.match(await page.evaluate(`${selector(plan+' [aria-label="卖后计划版本状态"]')}?.textContent??''`),/历史版本/);
 assert.equal(await page.evaluate(`(()=>{const b=[...${selector(plan)}.querySelectorAll('button')].find(b=>b.textContent==='追加卖后报告修订'&&!b.disabled);if(!b)return false;b.click();return true})()`),true);
 assert.equal(await page.evaluate(`${selector('[aria-label="卖后补充复盘ID"]')}?.value`),reviewId,'revision keeps original supplemental review');
 assert.equal(await page.evaluate(`${selector('[aria-label="原卖出理由是否成立"]')}?.value`),fields[0][1]);
 assert.equal(await fill('[aria-label="原卖出理由是否成立"]','第二版补充本人纪律判断，原价格缺口不消失'),true);
 assert.equal(await fill('[aria-label="卖后复盘本版原因"]','本人追加纠错，不覆盖初版'),true);
 await save();const both=await reportRows();assert.equal(both.length,2);assert.equal(both.find(r=>r.id===first[0].id)?.text,first[0].text,'old report is immutable');
 const second=both.find(r=>r.id!==first[0].id);assert.match(second.text,/第 2 版/);assert.match(second.text,new RegExp(reviewId));
 // Re-enter the candidate: it must locate the latest report, not the old revision.
 assert.equal(await page.evaluate(`(()=>{const b=[...${selector(plan)}.querySelectorAll('button')].find(b=>b.textContent==='追加卖后报告修订'&&!b.disabled);if(!b)return false;b.click();return true})()`),true);
 assert.equal(await page.evaluate(`${selector('[aria-label="原卖出理由是否成立"]')}?.value`),'第二版补充本人纪律判断，原价格缺口不消失');
 const planSnapshots=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="卖后计划 "]')].map(p=>({id:p.getAttribute('aria-label'),text:p.textContent}))`);
 // This deliberately opened revision is an ordinary unsaved draft, explicitly discarded through normal exit.
 page=await restart({discardDraft:true});
 await waitFor(`[...document.querySelectorAll('.ledger-shell button')].some(b=>b.textContent==='读取卖后跟踪'&&!b.disabled)`);assert.equal(await click('读取卖后跟踪'),true);
 await waitFor(`${selector(plan)}!==null&&document.querySelectorAll('[aria-label="卖后确认报告历史"] details').length===2`);
 const reopened=await reportRows();assert.deepEqual(reopened,both,'both report bodies and frozen sources survive normal exit and login');
 assert.deepEqual(await page.evaluate(`[...document.querySelectorAll('details[aria-label^="卖后计划 "]')].map(p=>({id:p.getAttribute('aria-label'),text:p.textContent}))`),planSnapshots,'original source, plan revision and cancellation chain remain exact');
 const reopenedPlan=await page.evaluate(`${selector(plan)}?.textContent??''`);assert.match(reopenedPlan,new RegExp(decisionId));
 console.log('G04 normal sell report lifecycle:',JSON.stringify({planId,revisedId,restoredId,decisionId,reviewId,reportIds:both.map(r=>r.id),record_chars:both.map(r=>r.text.length),plan_chars:planSnapshots.map(p=>p.text.length),historical_report_revision:true,candidate_latest:true,exact_reopened:true,source_quality:'individual and benchmark prices explicitly unavailable'}));
}
