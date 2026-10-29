import assert from 'node:assert/strict';

// Only normal forms and original history; this probe never writes through native calls.
export async function runJournalSellDraftProbe({page,waitFor,fill,click,planId,decisionId,reviewId,restart}){
 const select=s=>`document.querySelector(${JSON.stringify(s)})`;
 await waitFor(`${select('[aria-label="卖出后复盘跟踪"] [role="status"]')}?.textContent.includes('已保存并精确重读')`);
 for(const label of ['跟踪原卖出理由','跟踪当时可得信息','卖出后的计划','跟踪固定时差'])assert.equal(await page.evaluate(`${select(`[aria-label="${label}"]`)}?.value`),'',label+' clears after exact save');
 assert.equal(await page.evaluate(`${select('[aria-label="决定标题"]')}?.value`),'');
 assert.equal(await page.evaluate(`${select('[aria-label="复盘标题"]')}?.value`),'');
 assert.equal(await page.evaluate(`${select('[aria-label="规范成交关联理由"]')}!==null`),false,'saved execution form is clean');
 assert.equal(await page.evaluate(`${select('[aria-label="会议计划名称"]')}?.value`),'G04 independent unsaved meeting','sell save must preserve another journal form');
 const text=async label=>page.evaluate(`${select(`[aria-label="${label}"]`)}?.textContent ?? ''`);
 const labels=[`决定版本 ${decisionId}`,`复盘版本 ${reviewId}`,`卖后计划 ${planId}`];
 const before=await Promise.all(labels.map(text));
 assert.ok(before.every(v=>v.length>0));
 await page.evaluate(`document.querySelector('button[aria-label="首页"]')?.click()`);
 await waitFor(`document.querySelector('button[aria-label="首页"]')?.getAttribute('aria-current')==='page'`);
 await page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]')?.click()`);
 await waitFor(`document.querySelector('button[aria-label="投资日志与会议"]')?.getAttribute('aria-current')==='page'`);
 assert.equal(await page.evaluate(`${select('[aria-label="会议计划名称"]')}?.value`),'G04 independent unsaved meeting');
 // The first normal close must retain the independent draft when the user continues.
 await restart({continueEditing:true});
 assert.equal(await page.evaluate(`${select('[aria-label="会议计划名称"]')}?.value`),'G04 independent unsaved meeting');
 assert.equal(await fill('input[aria-label="会议计划名称"]',''),true);
 await waitFor(`!document.querySelector('[aria-label="会议计划名称"]')?.closest('fieldset')?.disabled`);
 page=await restart({continueEditing:false});
 const readNormal=async label=>{await waitFor(`[...document.querySelectorAll('.ledger-shell button')].some(b=>b.textContent.trim()===${JSON.stringify(label)}&&!b.disabled)`);assert.equal(await click(label),true)};
 await readNormal('读取决定与执行关联');
 await waitFor(`${select(`[aria-label="决定版本 ${decisionId}"]`)}!==null`);
 await readNormal('读取复盘与收益来源');
 await waitFor(`${select(`[aria-label="复盘版本 ${reviewId}"]`)}!==null`);
 await readNormal('读取卖后跟踪');
 await waitFor(`${select(`[aria-label="卖后计划 ${planId}"]`)}!==null`);
 const after=await Promise.all(labels.map(text));
 assert.deepEqual(after,before,'exact decision, execution link, review and sell plan survive clean normal exit');
 await readNormal('读取会议日历');
 await waitFor(`!!document.querySelector('[aria-label="会议计划名称"]')`);
 for(const label of ['决定标题','复盘标题','会议计划名称','跟踪原卖出理由'])assert.equal(await page.evaluate(`${select(`[aria-label="${label}"]`)}?.value`),'',label+' has no stale draft after login');
 console.log('G04 normal journal sell draft lifecycle:',JSON.stringify({decisionId,reviewId,planId,record_chars:after.map(v=>v.length),cross_page:true,continue_editing:true,clean_exit:true,exact_reopened:true}));
}
