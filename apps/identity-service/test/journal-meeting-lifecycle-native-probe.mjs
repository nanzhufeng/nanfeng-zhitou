import assert from 'node:assert/strict';

// Normal forms only: preserve the original financial period and append Journal versions.
export async function runMeetingLifecycleProbe({page,waitFor,fill,click,choose,planId,archiveId,reviewId,returnId}){
 const query=s=>`document.querySelector(${JSON.stringify(s)})`;
 const panel='details[aria-label="月季投资会议"]';
 const text=label=>page.evaluate(`${query(`[aria-label="${label}"]`)}?.textContent??''`);
 const snapshots=[];
 const original=await text(`会议归档 ${archiveId}`);
 const selectPlan=async id=>{await waitFor(`!${query('[aria-label="查看会议日历"]')}?.disabled`);assert.equal(await choose('[aria-label="查看会议日历"]',id),true);await waitFor(`${query('[aria-label="查看会议日历"]')}?.value===${JSON.stringify(id)}&&!${query('[aria-label="查看会议日历"]')}?.disabled`)};
 const save=async()=>{await waitFor(`!!${query('[aria-label="会议记录预览"]')}&&!${query('[aria-label="确认会议记录"]')}?.disabled`);await page.evaluate(`${query('[aria-label="确认会议记录"]')}.click()`);assert.equal(await click('确认保存会议记录'),true);await waitFor(`!${query('[aria-label="会议记录预览"]')}&&${query(panel+' [role="status"]')}?.textContent.includes('会议记录已保存')`)};
 const appendPlan=async(label,button)=>{
  assert.equal(await click(button),true);await waitFor(`!${query('[aria-label="会议计划名称"]')}?.closest('fieldset')?.disabled`);
  assert.equal(await fill('[aria-label="会议计划名称"]',label),true);
  assert.equal(await fill('[aria-label="会议计划说明"]','本人修订，原收益期间与归档保留'),true);
  assert.equal(await click('预览会议日历计划'),true);await save();
  assert.equal(await page.evaluate(`${query('[aria-label="会议计划名称"]')}?.value`),'');
  assert.equal(await page.evaluate(`${query('[aria-label="会议固定时差"]')}?.value`),'');
  const id=await page.evaluate(`[...document.querySelectorAll('[aria-label="查看会议日历"] option')].find(o=>o.textContent.startsWith(${JSON.stringify(label)}))?.value??''`);assert.match(id,/^[0-9a-f]{32}$/);return id;
 };
 await selectPlan(planId);
 const revisedId=await appendPlan('G04 revised August meeting','修订会议计划');await selectPlan(revisedId);
 assert.match(await text('会议计划版本状态'),/当前有效/);
 assert.equal(await fill('[aria-label="会议计划撤销理由"]','本人暂停会议，保留原自然月归档'),true);
 assert.equal(await click('预览撤销会议计划'),true);await save();await selectPlan(revisedId);
 assert.match(await text('会议计划版本状态'),/已撤销/);
 assert.equal(await page.evaluate(`${query('[aria-label="会议计划撤销理由"]')}!==null`),false);
 const cancelled=await text('会议计划版本状态');
 assert.match(cancelled,/本人暂停会议/);
 const restoredId=await appendPlan('G04 restored August meeting','恢复为新计划版本');await selectPlan(restoredId);
 assert.match(await text('会议计划版本状态'),/当前有效/);
 const newCandidates=await text('会议候选列表');assert.doesNotMatch(newCandidates,/已有归档/,'new plan does not inherit completed old candidates');
 snapshots.push({planId:restoredId,state:await text('会议计划版本状态')});
 await selectPlan(revisedId);snapshots.push({planId:revisedId,state:await text('会议计划版本状态')});
 assert.match(snapshots.at(-1).state,/历史已替代/);
 await selectPlan(planId);assert.equal(await text(`会议归档 ${archiveId}`),original);
 assert.equal(await click('从起始期间读取'),true);
 await waitFor(`[...document.querySelectorAll(${JSON.stringify(panel+' button')})].some(b=>b.textContent.trim()==='追加本期会议修订'&&!b.disabled)`);
 assert.equal(await click('追加本期会议修订'),true);
 assert.equal(await page.evaluate(`${query('[aria-label="会议复盘ID"]')}?.value`),reviewId);
 assert.equal(await fill('[aria-label="本人会议摘要"]','G04 corrected August archive; original missing sources remain'),true);
 assert.equal(await click('预览本期会议归档'),true);
 await waitFor(`!!${query('[aria-label="会议记录预览"]')}&&!${query('[aria-label="确认会议记录"]')}?.disabled`);
 const preview=await text('会议记录预览');assert.match(preview,new RegExp(returnId));assert.match(preview,new RegExp(reviewId));assert.match(preview,/Missing August source-backed prices and cash history/);
 await save();await selectPlan(planId);
 const correctedId=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议归档 "]')].find(x=>x.textContent.includes('G04 corrected August archive'))?.getAttribute('aria-label')?.replace('会议归档 ','')??''`);assert.match(correctedId,/^[0-9a-f]{32}$/);assert.notEqual(correctedId,archiveId);
 assert.equal(await text(`会议归档 ${archiveId}`),original);
 const corrected=await text(`会议归档 ${correctedId}`);assert.match(corrected,/归档第 2 版/);assert.match(corrected,new RegExp(reviewId));assert.match(corrected,new RegExp(returnId));
 snapshots.push({planId,state:await text('会议计划版本状态')});
 return {snapshots,planId,revisedId,restoredId,archiveId,correctedId,original,corrected,cancelled,reviewId,returnId};
}

export async function verifyMeetingLifecycleReopened({page,waitFor,choose,evidence}){
 const text=label=>page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="${label}"]`)})?.textContent??''`);
 for(const item of evidence.snapshots){
  await waitFor(`!document.querySelector('[aria-label="查看会议日历"]')?.disabled`);
  assert.equal(await choose('[aria-label="查看会议日历"]',item.planId),true);
  await waitFor(`document.querySelector('[aria-label="查看会议日历"]')?.value===${JSON.stringify(item.planId)}&&!document.querySelector('[aria-label="查看会议日历"]')?.disabled`);
  assert.equal(await text('会议计划版本状态'),item.state,'exact version and cancellation chain survives normal exit');
 }
 assert.equal(await text(`会议归档 ${evidence.archiveId}`),evidence.original);
 assert.equal(await text(`会议归档 ${evidence.correctedId}`),evidence.corrected);
 console.log('G04 normal meeting lifecycle:',JSON.stringify({planId:evidence.planId,revisedId:evidence.revisedId,restoredId:evidence.restoredId,archiveId:evidence.archiveId,correctedId:evidence.correctedId,reviewId:evidence.reviewId,returnId:evidence.returnId,original_chars:evidence.original.length,corrected_chars:evidence.corrected.length,exact_reopened:true,source_quality:'explicitly incomplete'}));
}
