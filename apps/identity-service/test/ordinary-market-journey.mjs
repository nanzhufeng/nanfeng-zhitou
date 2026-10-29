import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {accountTruth} from './ordinary-research-journey.mjs';

const path='.runtime/g19-ordinary-market-progress.json';
const instrument='ef6fec4b008c8795497d2517d08cd440';
const catalog='ddddddddddddddddddddddddddddddd1';
const title='G19 ordinary source review candidate';
const url='https://example.test/g19-ordinary-source';
const text='Synthetic G19 original: revenue grew 10%; operating costs grew 15%. This isolated source is not a real filing or a quote.';
const reason='Synthetic source needs original and contrary evidence review; no formal conclusion.';
const label=s=>`[aria-label="${s}"]`;
const q=s=>`document.querySelector(${JSON.stringify(s)})`;
async function read(c,operation){
 const r=await c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});if(!s.profile||!s.access_id)throw Error('Synthetic owner locked');return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}});})()`);
 assert.equal(r.error,null);assert.equal(r.finance.unlocked,true);return r.finance;
}
async function button(c,text,scope=''){
 const s=scope?scope+' button':'button';
 await c.waitFor(`[...document.querySelectorAll(${JSON.stringify(s)})].some(b=>b.textContent.trim()===${JSON.stringify(text)}&&!b.disabled)`);
 assert.equal(await c.page.evaluate(`(()=>{const b=[...document.querySelectorAll(${JSON.stringify(s)})].find(b=>b.textContent.trim()===${JSON.stringify(text)}&&!b.disabled);if(!b)return false;b.click();return true;})()`),true);
}
async function change(c,selector,value){await c.waitFor(`!!${q(selector)}&&!${q(selector)}.disabled&&!${q(selector)}.closest('fieldset')?.disabled`);assert.equal(await c.fill(selector,value),true,selector);}
async function openMarket(c){
 await c.page.evaluate(`document.querySelector('button[aria-label="市场观察台"]').click()`);
 await c.waitFor(`document.querySelectorAll('.market-tool-card').length===6&&!!${q('.market-tool-card button:not(:disabled)')}`);
 await button(c,'重读本地线索',label('市场线索候选'));
}
const card=`[...document.querySelectorAll('.market-insight-card')].find(x=>x.querySelector('h3')?.textContent===${JSON.stringify(title)})`;
async function handoff(c){
 await c.waitFor(`!!${card}&&[...${card}.querySelectorAll('button')].some(b=>b.textContent==='到公司研究核对原文'&&!b.disabled)`);
 assert.equal(await c.page.evaluate(`(()=>{const b=[...${card}.querySelectorAll('button')].find(b=>b.textContent==='到公司研究核对原文');if(!b||b.disabled)return false;b.click();return true;})()`),true);
 await c.waitFor(`${q(label('市场线索研究交接'))}?.innerText.includes(${JSON.stringify(title)})`);
 await button(c,'选择线索关联证券',label('市场线索研究交接'));
 await c.waitFor(`${q(label('研究证券'))}?.value===${JSON.stringify(instrument)}&&!!${q(label('已有研究'))}?.querySelector('option:not([value=""])')&&!${q(label('已有研究'))}.disabled`);
 const study=JSON.parse(readFileSync('.runtime/g11-ordinary-research-native-receipt.research.json','utf8')).archives.find(a=>a.format==='pdf').journey.study;
 assert.equal(await c.choose(label('已有研究'),study),true);
 await c.waitFor(`!!${q(label('线索与原文持久关联'))}`);
 assert.match(await c.page.evaluate(`${q(label('市场线索研究交接'))}.innerText`),/不是原文、证据或正式 Thesis/);
}
async function frozen(c){
 const scope={catalog,entity:instrument,thesis_id:'0'.repeat(32),branch:'main'};
 const research=(await read(c,{action:'research_view',selection:scope})).research_view;
 const valuation=(await read(c,{action:'valuation_view',selection:{catalog,entity:instrument}})).valuation_view;
 const journal=(await read(c,{action:'typed_decision_view'})).typed_decision_view;
 assert.ok(research?.facts&&valuation?.facts&&journal?.decisions);
 return {research:research.facts,valuation:valuation.facts,decisions:journal.decisions,links:journal.links};
}
async function preserved(c,before,originalId){
 const after=await frozen(c);
 assert.deepEqual(after.research.filter(r=>r.fact.id!==originalId),before.research);
 assert.deepEqual(after.valuation,before.valuation);assert.deepEqual(after.decisions,before.decisions);assert.deepEqual(after.links,before.links);
 return after;
}
async function saved(c,ids){
 await openMarket(c);
 const list=await read(c,{action:'market_insight_list'}),notes=(await read(c,{action:'market_tool_notes'})).market_tool_notes;
 const insight=list.market_insights.find(r=>r.draft.id===ids.insight.draft.id);
 const review=list.market_insight_reviews.find(r=>r.draft.id===ids.review.draft.id);
 const link=list.market_insight_original_links.find(r=>r.draft.id===ids.link.draft.id);
 const note=notes.find(r=>r.tool_id==='multi-asset');
 assert.deepEqual(insight,ids.insight);assert.deepEqual(review,ids.review);assert.deepEqual(link,ids.link);assert.deepEqual(note,ids.note);
 assert.equal(insight.status,'verifying');assert.equal(note.last_health_check_ms,null);
 await c.page.evaluate(`(()=>{for(const d of ${card}.querySelectorAll('details'))if(!d.open)d.querySelector('summary').click()})()`);
 const visible=await c.page.evaluate(`${card}.innerText`);assert.ok(visible.includes(reason));assert.ok(visible.includes('验证中'));
 const toolVisible=await c.page.evaluate(`document.querySelector('.market-tool-card').innerText`);assert.ok(toolVisible.includes(ids.note.note));assert.ok(toolVisible.includes('未验证 · 从未检查'));
 assert.equal(await c.page.evaluate(`document.querySelectorAll('[aria-label^="在系统浏览器打开外部工具"]').length`),6);
 const linkVisible=await c.page.evaluate(`${q(label('线索原文关联'))}.innerText`);assert.ok(linkVisible.includes(ids.original.id));
 await handoff(c);await c.waitFor(`${q(label('线索与原文持久关联'))}?.innerText.includes('已关联，可追溯')`);
 const facts=await frozen(c),original=facts.research.find(r=>r.kind==='original'&&r.fact.id===ids.original.id);
 assert.deepEqual(original.fact,ids.original);assert.deepEqual(Buffer.from(original.fact.document).toString('utf8'),text);
 assert.equal(original.fact.document_sha256,createHash('sha256').update(Buffer.from(text)).digest('hex'));
 const persistentLinkVisible=await c.page.evaluate(`${q(label('线索与原文持久关联'))}.innerText`);
 assert.ok(persistentLinkVisible.includes('不升级为证据或 Thesis'));
 return {insight,review,link,note,original:original.fact,visible,toolVisible,linkVisible,persistentLinkVisible};
}
export async function runOrdinaryMarket(c){
 const baseline=await accountTruth(c),prior=await frozen(c),existing=existsSync(path);
 assert.equal(baseline.owner,'73afa16fa57bc14536fa39203b377ee2');
 let ids=existing?JSON.parse(readFileSync(path,'utf8')):{prior};
 const checkpoint=()=>writeFileSync(path,JSON.stringify(ids,null,2));
 await openMarket(c);
 if(!ids.note){
  const notes=(await read(c,{action:'market_tool_notes'})).market_tool_notes;
  const already=notes.find(r=>r.tool_id==='multi-asset'&&r.note==='Synthetic G19 local note only; no website check or credentials.');
  if(already)ids.note=already;
  else{
   await button(c,'登记本人使用情况','.market-tool-card');
   await change(c,'.market-tool-editor input[maxlength="60"]','synthetic-g19-v1');await change(c,'.market-tool-editor select','unknown');
   await change(c,'.market-tool-editor input[maxlength="120"]','公司研究 · G11P');
   await change(c,'.market-tool-editor label:nth-of-type(4) input','Local note only; no remote permission granted');
   await change(c,'.market-tool-editor textarea','Synthetic G19 local note only; no website check or credentials.');
   await button(c,'保存本人登记','.market-tool-editor');
   await c.waitFor(`${q(label('市场工具登记'))}?.innerText.includes('工具说明已保存到当前身份')`);
   ids.note=(await read(c,{action:'market_tool_notes'})).market_tool_notes.find(r=>r.tool_id==='multi-asset');
  }assert.ok(ids.note);checkpoint();
 }
 if(!ids.insight){
  ids.insight=(await read(c,{action:'market_insight_list'})).market_insights.find(r=>r.draft.title===title);
  if(!ids.insight){
   await c.page.evaluate(`(()=>{const d=document.querySelector('.market-insight-form').closest('details');if(!d.open)d.querySelector('summary').click()})()`);
   await change(c,'.market-insight-form input[maxlength="160"]',title);await change(c,'.market-insight-form input[type="url"]',url);
   await change(c,'.market-insight-form textarea[required]','Synthetic personal viewpoint; verify original and opposing material before research.');
   await change(c,'.market-insight-form select',catalog+'/'+instrument);
   await button(c,'保存观察候选','.market-insight-form');
   await c.waitFor(`${q(label('市场线索候选'))}?.innerText.includes('线索已保存为“观察中”候选')`);
   ids.insight=(await read(c,{action:'market_insight_list'})).market_insights.find(r=>r.draft.title===title);
  }assert.ok(ids.insight);checkpoint();
 }
 if(!ids.review){
  const list=await read(c,{action:'market_insight_list'});
  ids.review=list.market_insight_reviews.find(r=>r.draft.insight_id===ids.insight.draft.id&&r.draft.reason===reason);
  if(!ids.review){
   assert.equal(await c.page.evaluate(`(()=>{[...${card}.querySelectorAll('button')].find(b=>b.textContent==='人工修订状态').click();return true})()`),true);
   await change(c,'.market-insight-review textarea',reason);await button(c,'保存修订','.market-insight-review');
   await c.waitFor(`${q(label('市场线索候选'))}?.innerText.includes('人工状态修订已保存')`);
   ids.review=(await read(c,{action:'market_insight_list'})).market_insight_reviews.find(r=>r.draft.insight_id===ids.insight.draft.id&&r.draft.reason===reason);
  }
  ids.insight=(await read(c,{action:'market_insight_list'})).market_insights.find(r=>r.draft.id===ids.insight.draft.id);assert.ok(ids.review);checkpoint();
 }
 await handoff(c);
 if(!ids.original){
  ids.original=(await frozen(c)).research.find(r=>r.kind==='original'&&r.fact.canonical_source.url===url)?.fact;
  if(!ids.original){
   await c.page.evaluate(`(()=>{const d=[...document.querySelectorAll('details')].find(d=>d.querySelector(':scope > summary')?.textContent.includes('本地原文／证据／人工候选输入'));if(d&&!d.open)d.querySelector('summary').click();const o=${q(label('本人原报告录入'))};if(o&&!o.open)o.querySelector('summary').click()})()`);
   await button(c,'采用线索来源（不覆盖已输入正文）',label('本人原报告录入'));
   assert.equal(await c.page.evaluate(`${q(label('原报告正文'))}.value`),'','viewpoint must not become original');
   assert.equal(await c.page.evaluate(`${q(label('原报告来源'))}.value`),url);
   await change(c,label('原报告UTC发布时间'),'2026-09-01T00:00');await change(c,label('原报告正文'),text);
   await button(c,'生成原报告待核对内容',label('本人原报告录入'));
   await c.waitFor(`${q(label('研究事实 JSON'))}?.value.includes(${JSON.stringify(url)})`);
   const prepared=await c.page.evaluate(`JSON.parse(${q(label('研究事实 JSON'))}.value)`);assert.equal(prepared.kind,'original');
   assert.equal(await c.page.evaluate(`(()=>{const e=[...document.querySelectorAll('label')].find(l=>l.textContent.includes('确认有本地存储展示权限')).querySelector('input');if(!e.checked)e.click();return e.checked})()`),true);
   await button(c,'保存研究事实');
   await c.waitFor(`${q(label('本地研究证据链'))}?.innerText.includes('研究事实已保存并精确重新读取')`);
   ids.original=(await frozen(c)).research.find(r=>r.kind==='original'&&r.fact.id===prepared.fact.id).fact;
  }assert.ok(ids.original);checkpoint();
 }
 if(!ids.link){
  ids.link=(await read(c,{action:'market_insight_list'})).market_insight_original_links.find(r=>r.draft.insight_id===ids.insight.draft.id&&r.draft.original_id===ids.original.id);
  if(!ids.link){
   await button(c,'确认关联此原文',label('线索与原文持久关联'));
   await c.waitFor(`${q(label('线索与原文持久关联'))}?.innerText.includes('已关联，可追溯')`);
   ids.link=(await read(c,{action:'market_insight_list'})).market_insight_original_links.find(r=>r.draft.insight_id===ids.insight.draft.id&&r.draft.original_id===ids.original.id);
  }assert.ok(ids.link);checkpoint();
 }
 const before=await saved(c,ids);assert.deepEqual(await accountTruth(c),baseline);
 await preserved(c,ids.prior,ids.original.id);
 return {baseline,baselineSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex'),ids,before,ordinaryRelease:true,probe:false,existingWritesFromPriorRedRun:existing,externalWebsiteOpened:false,remoteSourceVerified:false,transactionConfirmed:false};
}
export async function verifyOrdinaryMarketReopened(c,result){
 assert.deepEqual(await accountTruth(c),result.baseline);
 const after=await saved(c,result.ids);assert.deepEqual(after,result.before);
 await preserved(c,result.ids.prior,result.ids.original.id);
 result.after=after;result.exactObjectsAndVisibleContentOnReopen=true;result.exactPriorResearchValuationDecisions=true;result.exactAccountTruthOnReopen=true;
}
