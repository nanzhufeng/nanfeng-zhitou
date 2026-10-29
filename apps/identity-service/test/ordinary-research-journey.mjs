import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {runResearchPdfProbe,readPdfFact} from './research-pdf-native-probe.mjs';
import {runResearchDocxProbe,readDocxFact} from './research-docx-native-probe.mjs';
import {runResearchPublicationProbe,prepareDocxPublicationEvidence,verifyResearchPublicationReopened,readPublicationSources} from './research-publication-native-probe.mjs';

export function createOrdinaryResearchContext(page,wait){
 const change=async(selector,value)=>page.evaluate(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});if(!e||e.disabled)return false;const type=e.tagName==='TEXTAREA'?HTMLTextAreaElement:e.tagName==='SELECT'?HTMLSelectElement:HTMLInputElement;Object.getOwnPropertyDescriptor(type.prototype,'value').set.call(e,${JSON.stringify(value)});e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));return true;})()`);
 return {page,waitFor:wait,fill:change,choose:change,click:async text=>page.evaluate(`(()=>{const b=[...document.querySelectorAll('button')].find(x=>x.textContent.trim()===${JSON.stringify(text)}&&!x.disabled);if(!b)return false;b.click();return true;})()`)};
}
export async function accountTruth(context){
 const {page}=context;
 const response=await page.evaluate(`(async()=>{const state=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});if(!state.profile||!state.access_id)throw Error('Synthetic owner is locked');const key=state.profile.authority+'-'+state.profile.user_id;const read=operation=>window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key,access_id:state.access_id,operation}});const inventory=await read({action:'accounts'});if(inventory.error||inventory.finance.accounts.length!==1)throw Error('Expected one existing synthetic account');return read({action:'read',account:inventory.finance.accounts[0].id});})()`);
 assert.equal(response.error,null);assert.equal(response.finance.unlocked,true);
 const {as_of_ms,...snapshot}=response.finance.snapshot;assert(Number.isSafeInteger(as_of_ms));
 assert.equal(snapshot.account.label,'G03 synthetic owned account');assert.equal(snapshot.view.cash,'1234.56');
 // Securities and archived files are explicit additions in this journey. The
 // original account, source, cash events, trades and projections stay exact.
 const {securities,...account}=snapshot;
 return {owner:response.profile.user_id,location:response.finance.location,accounts:response.finance.accounts,snapshot:account};
}
async function selectResearch(context,instrument){
 const {page,waitFor,choose}=context;
 await page.evaluate(`document.querySelector('button[aria-label="公司研究"]').click()`);
 await waitFor(`!!document.querySelector('[aria-label="研究证券"] option[value="${instrument}"]')&&!document.querySelector('[aria-label="研究证券"]')?.disabled`);
 assert.equal(await choose('[aria-label="研究证券"]',instrument),true);
 await waitFor(`document.querySelector('[aria-label="研究证券"]')?.value===${JSON.stringify(instrument)}&&!document.querySelector('[aria-label="研究证券"]')?.disabled`);
}
async function ensureSyntheticSecurity(context,symbol){
 const {page,waitFor,click,fill,choose}=context;
 await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
 await waitFor(`!!document.querySelector('[aria-label="报表成交日期格式"]')`);
 assert.equal(await choose('[aria-label="报表成交日期格式"]','rfc3339'),true);
 await waitFor(`!!document.querySelector('[aria-label="选择 CSV 文件"]')&&!document.querySelector('[aria-label="选择 CSV 文件"]')?.disabled`);
 const csv=`Trades,Header,Reference,Symbol,Exchange,Currency,Side,Quantity,Price,Fee,Tax,TradeUTC,SettlementUTC,Description\nTrades,Data,G11-${symbol},${symbol},XNAS,USD,buy,1,1,0,0,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,synthetic research mapping only\n`;
 assert.equal(await page.evaluate(`(()=>{const e=document.querySelector('[aria-label="选择 CSV 文件"]');const t=new DataTransfer();t.items.add(new File([${JSON.stringify(csv)}],'synthetic-g11-${symbol}.csv',{type:'text/csv'}));e.files=t.files;e.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`),true);
 await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.textContent.includes('synthetic-g11-${symbol}.csv')&&!document.querySelector('[aria-label="选择 CSV 文件"]')?.disabled`);
 await waitFor(`!!document.querySelector('[aria-label="证券映射 ${symbol}"]')`);
 let instrument=await page.evaluate(`document.querySelector('[aria-label="研究证券"] option')&&[...document.querySelectorAll('[aria-label="研究证券"] option')].find(x=>x.textContent.includes(${JSON.stringify(symbol)}))?.value`);
 if(!instrument){
  assert.equal(await click('建立该证券映射'),true);
  await waitFor(`!!document.querySelector('[aria-label="市场代码 MIC"]')`);
  assert.equal(await fill('[aria-label="市场代码 MIC"]','XNAS'),true);
  assert.equal(await choose('[aria-label="资产类型"]','stock'),true);
  assert.equal(await choose('[aria-label="交易时区"]','America/New_York'),true);
  assert.equal(await fill('[aria-label="代码有效起点 UTC 日期时间"]','2026-01-01T00:00'),true);
  await waitFor(`[...document.querySelectorAll('button')].some(x=>x.textContent==='确认建立证券映射'&&!x.disabled)`);
  assert.equal(await click('确认建立证券映射'),true);
 }
 await waitFor(`!!document.querySelector('[aria-label="证券映射 ${symbol}"] option:not([value=""])')`);
 // No account mapping, transaction preview or transaction confirmation follows.
 await page.evaluate(`document.querySelector('button[aria-label="公司研究"]').click()`);
 await waitFor(`[...document.querySelectorAll('[aria-label="研究证券"] option')].some(x=>x.textContent.includes(${JSON.stringify(symbol)}))`);
 instrument=await page.evaluate(`[...document.querySelectorAll('[aria-label="研究证券"] option')].find(x=>x.textContent.includes(${JSON.stringify(symbol)})).value`);
 await selectResearch(context,instrument);return instrument;
}
export async function runOrdinaryResearch(context){
 await context.page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
 await context.waitFor(`!!document.querySelector('[aria-label="当前账户"]')&&!document.querySelector('[aria-label="当前账户"]')?.disabled`);
 const baseline=await accountTruth(context),archives=[];
 if(process.env.NANFENG_NATIVE_RESEARCH_EXISTING_RECEIPT){
  // The earlier run completed both writes and a normal close, then failed in a
  // read selector. Reuse its exact IDs; never replay a saved original to get green.
  const records=JSON.parse(readFileSync(process.env.NANFENG_NATIVE_RESEARCH_EXISTING_RECEIPT,'utf8'));
  assert.deepEqual(records.map(x=>x.format),['pdf','docx']);
  for(const record of records){
   await context.page.evaluate(`document.querySelector('button[aria-label="公司研究"]').click()`);
   const symbol=record.format==='pdf'?'G11P':'G11D';
   await context.waitFor(`[...document.querySelectorAll('[aria-label="研究证券"] option')].some(x=>x.textContent.includes(${JSON.stringify(symbol)}))`);
   const instrument=await context.page.evaluate(`[...document.querySelectorAll('[aria-label="研究证券"] option')].find(x=>x.textContent.includes(${JSON.stringify(symbol)})).value`);
   await selectResearch(context,instrument);
   await context.waitFor(`!!document.querySelector('[aria-label="已有研究"] option:not([value=""])')`);
   const study=await context.page.evaluate(`document.querySelector('[aria-label="已有研究"] option:not([value=""])').value`);
   assert.equal(await context.choose('[aria-label="已有研究"]',study),true);
   await context.waitFor(`!!document.querySelector('[aria-label="正式版本引用来源 ${record.second}"]')`);
   const publication=id=>context.page.evaluate(`JSON.parse([...document.querySelector('[aria-label="正式版本引用来源 ${id}"]').parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
   const first=await publication(record.first),second=await publication(record.second);
   assert.equal(first.version,1);assert.equal(second.version,2);assert.equal(second.frozen_candidate.base_publication,first.id);
   const fact=id=>context.page.evaluate(`JSON.parse([...document.querySelector('[aria-label="当前证券研究档案"] [aria-label="研究正文 ${id}"]').parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
   const evidence=await fact(record.old_evidence),corrected=await fact(record.new_evidence);
   assert.equal(corrected.supersedes,evidence.id);assert.deepEqual(evidence.locator,record.old_locator);assert.deepEqual(corrected.locator,record.new_locator);
   assert.deepEqual(first.frozen_candidate.evidence.map(x=>[x.anchor.evidence_id,x.stance]),[[evidence.id,'support']]);
   assert.deepEqual(second.frozen_candidate.evidence.map(x=>[x.anchor.evidence_id,x.stance]),[[corrected.id,'counter']]);
   assert.equal(corrected.original_report_id,evidence.original_report_id);
   const original=await (record.format==='pdf'?readPdfFact:readDocxFact)({...context,id:evidence.original_report_id});
   const bytes=readFileSync(new URL(record.format==='pdf'?'../../../.runtime/pdf-general-fixtures/reportlab-cjk.pdf':'../../../.runtime/g11-synthetic-report.docx',import.meta.url));
   assert.deepEqual(original.fact.document,[...bytes]);assert.equal(original.fact.document_sha256,createHash('sha256').update(bytes).digest('hex'));
   const saved={...original,id:original.fact.id,instrument,evidence:{id:evidence.id,fact:evidence},original_sha256:original.fact.document_sha256};
   const journey={first,second,corrected,source:record.source,study,before:await readPublicationSources(context,first,evidence,original.fact),after:await readPublicationSources(context,second,corrected,original.fact)};
   archives.push({format:record.format,saved,journey});
  }
  assert.deepEqual(await accountTruth(context),baseline);
  return {baseline,baselineSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex'),archives,ordinaryRelease:true,probe:false,normalFileChange:true,transactionConfirmed:false,existingWritesFromPriorRedRun:true};
 }
 for(const format of ['pdf','docx']){
  const instrument=await ensureSyntheticSecurity(context,format==='pdf'?'G11P':'G11D');
  let saved=await (format==='pdf'?runResearchPdfProbe:runResearchDocxProbe)(context);
  assert.equal(saved.instrument,instrument);
  if(format==='docx')saved=await prepareDocxPublicationEvidence(context,saved);
  const journey=await runResearchPublicationProbe(context,saved);
  archives.push({format,saved,journey});
  assert.deepEqual(await accountTruth(context),baseline,'research must preserve the existing account truth');
 }
 return {baseline,baselineSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex'),archives,ordinaryRelease:true,probe:false,normalFileChange:true,transactionConfirmed:false};
}
export async function verifyOrdinaryResearchReopened(context,result){
 await context.page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
 await context.waitFor(`!!document.querySelector('[aria-label="当前账户"]')&&!document.querySelector('[aria-label="当前账户"]')?.disabled`);
 assert.deepEqual(await accountTruth(context),result.baseline);
 for(const {format,saved,journey} of result.archives){
  await selectResearch(context,saved.instrument);
  await verifyResearchPublicationReopened(context,saved,journey);
  const original=await (format==='pdf'?readPdfFact:readDocxFact)({...context,id:saved.id});
  assert.deepEqual(original.fact,saved.fact);assert.equal(original.visible,saved.visible);
 }
 result.exactOriginalEvidencePublicationsOnReopen=true;result.exactAccountTruthOnReopen=true;
}
