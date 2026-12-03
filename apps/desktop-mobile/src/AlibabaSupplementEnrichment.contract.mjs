import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
after(()=>server.close());
const api=await server.ssrLoadModule('/src/secAlibabaInline.ts');
const {buildSecFinancialHistory,hasRecentSecFinancialCoverage,captureSecFinancials,enrichArchivedSecFinancials}=await server.ssrLoadModule('/src/secFinancialCapture.ts');
const body=readFileSync(process.env.NANFENG_ALIBABA_INLINE??'../../.runtime/account-analysis-implementation-20261105/thread57/alibaba-2026-official-inline.htm');
const envelope=JSON.stringify({format:'sec-issuer-inline-gzip-v1',url:api.alibabaInlineSource.url,sha256:api.alibabaInlineSource.sha256,original_bytes:body.length,gzip_base64:gzipSync(body).toString('base64')});
const raw=n=>readFileSync(new URL('./fixtures/sec-disclosures-20261102/alibaba/'+n+'.json',import.meta.url),'utf8');
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},now=Date.parse('2026-11-07T03:00:00Z');
const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');
const entry=parseSearch(raw('search')).find(e=>e.symbol==='9988.HK'&&e.venue==='HK');
const data={loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:entry,research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{scope,supplements:[]}};
const tags=['NetCashProvidedByUsedInOperatingActivities','WeightedAverageNumberOfDilutedSharesOutstanding','NetIncomeLoss','Revenues','OperatingIncomeLoss','Assets','Liabilities','StockholdersEquity','EarningsPerShareBasic','EarningsPerShareDiluted'];
const receipts={submissions:raw('submissions'),concepts:Object.fromEntries(tags.map(t=>[t,raw(t)])),observedMs:now};

const inline=await api.readAlibabaInlineReceipt(envelope),input={...receipts,issuerInline:inline};
const {refreshSecFinancials}=await server.ssrLoadModule('/src/secFinancialProvider.ts');
const {financialSupplementId}=await server.ssrLoadModule('/src/companyFinancialSupplement.ts');
const supplementId=({id,...body})=>financialSupplementId(body);
async function legacy(){const plans=await buildSecFinancialHistory(data,input),supplements=[];for(const p of plans){const draft=structuredClone(p.supplement);delete draft.values.cost_of_revenue;delete draft.values.income_tax;draft.id=await supplementId(draft);supplements.push({draft,recorded_ms:now})}return {plans,stored:{...data,research:{...data.research,facts:[plans[0].original]},cash:{...data.cash,snapshots:plans.map(p=>({...p.cash,recorded_ms:now}))},financial:{...data.financial,supplements}}}}
test('original complete annual filing supplies exact consolidated CNY cost and tax, no gross-profit substitute',async()=>{
 const rows=api.alibabaInlineAmounts(inline.body);assert.equal(rows.find(r=>r.end==='2026-03-31').cost_of_revenue,'616136000000');assert.equal(rows.find(r=>r.end==='2026-03-31').income_tax,'30045000000');
 const plans=await buildSecFinancialHistory(data,input),latest=plans[0];assert.equal(latest.supplement.values.cost_of_revenue,'616136000000');assert.equal(latest.supplement.values.income_tax,'30045000000');assert.equal(latest.supplement.values.gross_profit,undefined);assert.equal(latest.supplement.values.total_debt,undefined);
 const archive=await api.decodeSecArchive(Uint8Array.from(latest.original.fact.document));assert.equal(archive.archive.issuer_inline.body,body.toString());
});
test('existing source and cash IDs remain exact while missing fields append to the latest supplement',async()=>{
 const {plans,stored}=await legacy(),before=JSON.stringify(stored),updated=await buildSecFinancialHistory(stored,input);
 assert.equal(JSON.stringify(stored),before);for(let i=0;i<updated.length;i++){assert.deepEqual(updated[i].cash,plans[i].cash);assert.deepEqual(updated[i].original,plans[i].original);const prior=stored.financial.supplements[i].draft;if(updated[i].cash.period.end>='2024-03-31'){assert.equal(updated[i].supplement.previous_id,prior.id);for(const [k,v] of Object.entries(prior.values))assert.equal(updated[i].supplement.values[k],v)}else assert.deepEqual(updated[i].supplement,prior)}
});
test('manual values and explicitly removed fields survive enrichment; repeated planning is idempotent',async()=>{
 const {stored}=await legacy(),root=stored.financial.supplements[0].draft,manual={...structuredClone(root),previous_id:root.id,values:{...root.values,operating_income:'123456'}};manual.id=await supplementId(manual);stored.financial.supplements.push({draft:manual,recorded_ms:now+1});
 const plans=await buildSecFinancialHistory(stored,input),next=plans[0].supplement;assert.equal(next.previous_id,manual.id);assert.equal(next.values.operating_income,'123456');assert.equal(next.values.cost_of_revenue,'616136000000');stored.financial.supplements.push({draft:next,recorded_ms:now+2});
 assert.deepEqual((await buildSecFinancialHistory(stored,input))[0].supplement,next);
 const removed={...structuredClone(next),previous_id:next.id};delete removed.values.income_tax;removed.id=await supplementId(removed);stored.financial.supplements.push({draft:removed,recorded_ms:now+3});assert.deepEqual((await buildSecFinancialHistory(stored,input))[0].supplement,removed);
});
test('all missing supplemental fields are appended through the original owner with no archive/cash replacement',async()=>{
 const {stored}=await legacy(),calls=[],response={securities:[{...entry,catalog:scope.catalog,instrument:scope.entity,listing:'',timezone:'',from_ms:0,revision:1}],research_view:{scope,facts:stored.research.facts,questions:[],report:{publications:[],decisions:[]}},cash_view:stored.cash,financial_view:{...stored.financial,version:1,checked_ms:now+1000},cash_capture_allowed:true,financial_capture_allowed:true};
 const invoke=async(command,{request:r})=>{calls.push(command);if(command==='ordinary_financial_capture'){response.financial_view.supplements.push({draft:r.draft,recorded_ms:now+1000});return {}}assert.equal(command,'ordinary_security_overview');return response};
 const before=JSON.stringify(stored.cash.snapshots),result=await refreshSecFinancials('offline-supplement-enrichment',entry,stored,invoke,()=>true,now+1000);assert.equal(calls.filter(c=>c==='ordinary_financial_capture').length,3);assert.equal(JSON.stringify(result.cash.snapshots),before);assert.equal(result.financial.supplements.length,8);assert.ok(result.financial.supplements.slice(5).every(s=>s.draft.previous_id));
 calls.length=0;assert.equal(await enrichArchivedSecFinancials('guest',entry,result,invoke),result);assert.deepEqual(calls,[]);
});

test('altered archived original and company switch never start an enrichment write',async()=>{
 const {stored}=await legacy();let calls=0;const invoke=async()=>{calls++;throw Error('unexpected write')};
 await assert.rejects(enrichArchivedSecFinancials('guest',entry,stored,invoke,()=>false),/切换/);assert.equal(calls,0);
 const broken=structuredClone(stored);broken.research.facts[0].fact.document[30]^=1;await assert.rejects(enrichArchivedSecFinancials('guest',entry,broken,invoke),/校验/);assert.equal(calls,0);
});
