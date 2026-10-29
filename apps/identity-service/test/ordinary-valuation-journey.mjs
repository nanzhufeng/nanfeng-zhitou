import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {accountTruth} from './ordinary-research-journey.mjs';
import {runDcfFormProbe,readDcfForm,publishDcfCandidate,verifyDcfFormReopened} from './valuation-dcf-native-probe.mjs';

const progressPath='.runtime/g13-ordinary-valuation-progress.json';
const instrument='ef6fec4b008c8795497d2517d08cd440';
const thesis='f329f09350a5377f1c10ab2279257f2e';
const evidenceId='a691695aa75e4cbd8cb481efed99b4fb';
function crossReceipt(saved){
 const previous=JSON.parse(readFileSync('.runtime/g11-ordinary-research-native-receipt.research.json','utf8')).archives.find(a=>a.format==='pdf');
 assert.deepEqual(saved.source.thesis,previous.journey.second);
 assert.deepEqual(saved.source.evidence,[previous.journey.corrected]);
 assert.deepEqual(saved.source.original,[previous.saved.fact]);
 assert.equal(saved.read.fact.frozen_candidate.thesis.id,thesis);
 assert.deepEqual(saved.read.fact.frozen_candidate.financial_evidence.map(x=>x.evidence_id),[evidenceId]);
 assert.ok(!saved.read.sourceText.includes('1d203291eea2e626aa1b33390ae50f6c'));
}
export async function runOrdinaryValuation(context){
 const baseline=await accountTruth(context);
 assert.equal(baseline.owner,'73afa16fa57bc14536fa39203b377ee2');
 const existing=existsSync(progressPath);
 const options={thesis,evidenceId,onCandidateSaved:candidate=>writeFileSync(progressPath,JSON.stringify({instrument,candidate},null,2)),onPublished:publication=>writeFileSync(progressPath,JSON.stringify({instrument,publication},null,2))};
 let saved;
 if(existing){
  const progress=JSON.parse(readFileSync(progressPath,'utf8'));
  assert.equal(progress.instrument,instrument);
  if(progress.publication){
   assert.equal(progress.publication.frozen_candidate.thesis.id,thesis);
   saved=await readDcfForm(context,instrument,progress.publication.id);
   assert.deepEqual(saved.read.fact,progress.publication);
  }else{
   assert.equal(progress.candidate.thesis.id,thesis);
   await context.page.evaluate(`document.querySelector('button[aria-label="估值"]').click()`);
   await context.waitFor(`!!document.querySelector('[aria-label="估值证券"] option[value="${instrument}"]')`);
   assert.equal(await context.choose('[aria-label="估值证券"]',instrument),true);
   await context.waitFor(`[...document.querySelectorAll('button')].some(b=>b.textContent.trim()==='读取估值与机会'&&!b.disabled)`);
   assert.equal(await context.click('读取估值与机会'),true);
   saved=await publishDcfCandidate(context,instrument,progress.candidate.id,options);
  }
 }else{
  saved=await runDcfFormProbe(context,instrument,options);
 }
 crossReceipt(saved);
 assert.deepEqual(await accountTruth(context),baseline);
 return {baseline,baselineSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex'),saved,ordinaryRelease:true,probe:false,existingWritesFromPriorRedRun:existing,exactG11FrozenSource:true,transactionConfirmed:false};
}
export async function verifyOrdinaryValuationReopened(context,result){
 await verifyDcfFormReopened(context,result.saved);
 crossReceipt(result.saved);
 assert.deepEqual(await accountTruth(context),result.baseline);
 result.exactFactsOnReopen=true;
}
