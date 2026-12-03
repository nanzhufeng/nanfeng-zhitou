import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {buildSecFinancialCapture,buildSecFinancialHistory,captureSecFinancials}=await server.ssrLoadModule('/src/secFinancialCapture.ts');
const {refreshSecFinancials}=await server.ssrLoadModule('/src/secFinancialProvider.ts');
after(()=>server.close());
const raw=name=>readFileSync(new URL('./fixtures/sec-disclosures-20261102/'+name,import.meta.url),'utf8');
const now=Date.parse('2026-11-02T07:23:36Z'),scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const data={loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:{symbol:'MSFT',venue:'US',kind:'stock',currency:'USD'},research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{scope,supplements:[]}};
const receipts={submissions:raw('microsoft-submissions.json'),concepts:{NetCashProvidedByUsedInOperatingActivities:raw('microsoft-operating-cashflow.json')},observedMs:now};
test('a real official annual disclosure becomes a source-bound ordinary cash draft, never a thesis',async()=>{
 const p=await buildSecFinancialCapture(data,receipts);
 assert.equal(p.cash.period.start,'2025-07-01');assert.equal(p.cash.period.end,'2026-06-30');assert.equal(p.cash.operating,'182935000000');assert.equal(p.cash.diluted_shares,null);
 assert.equal(p.original.kind,'original');assert.equal(p.cash.source_record,p.original.fact.id);assert.equal(p.cash.document_sha256,p.original.fact.document_sha256);assert.equal(p.cash.observed_ms,now);assert.notEqual(p.original.fact.published_ms,now);
 assert.equal(p.cash.series.scope.owner,scope.owner);assert.equal(p.cash.series.provider,'SEC EDGAR · CIK0000789019');assert.ok(p.original.fact.document.length<=1048576);
 assert.ok(!('thesis' in p)&&!('valuation' in p));
 if(process.env.NANFENG_SEC_CAPTURE_PLAN)writeFileSync(process.env.NANFENG_SEC_CAPTURE_PLAN,JSON.stringify({now,plan:p}));
});
const full={...receipts,concepts:{...receipts.concepts,PaymentsToAcquirePropertyPlantAndEquipment:raw('microsoft-cash-capex.json'),WeightedAverageNumberOfDilutedSharesOutstanding:raw('microsoft-diluted-shares.json'),NetIncomeLoss:raw('microsoft-net-income.json'),RevenueFromContractWithCustomerExcludingAssessedTax:raw('microsoft-revenue.json'),ShareBasedCompensation:raw('microsoft-share-compensation.json'),OperatingIncomeLoss:raw('microsoft-operating-income.json'),Assets:raw('microsoft-assets.json'),Liabilities:raw('microsoft-liabilities.json'),StockholdersEquity:raw('microsoft-equity.json'),EarningsPerShareBasic:raw('microsoft-basic-eps.json'),EarningsPerShareDiluted:raw('microsoft-diluted-eps.json')}};
test('the same official filing supplies cash, shares and supplemental operating income without fiscal-year relabeling',async()=>{
 const p=await buildSecFinancialCapture(data,full);
 assert.equal(p.cash.cash_capex,'115948000000');assert.equal(p.cash.diluted_shares,'7453000000');assert.equal(p.cash.net_income,'133749000000');assert.equal(p.cash.revenue,'331839000000');assert.equal(p.cash.share_compensation,'12405000000');
 assert.deepEqual(p.supplement.values,{operating_income:'155237000000',total_assets:'758376000000',total_liabilities:'315989000000',total_equity:'442387000000',basic_eps:'18',diluted_eps:'17.95'});assert.equal(p.supplement.cash_snapshot_id,p.cash.id);assert.equal(p.supplement.previous_id,null);assert.equal(p.cash.period.fiscal_year,'期末2026-06-30');
 const originals={...data,research:{...data.research,facts:[p.original]},cash:{...data.cash,snapshots:[{...p.cash,recorded_ms:now}]}};
 const again=await buildSecFinancialCapture(originals,{...full,observedMs:now+86400000});assert.deepEqual(again,p,'identical official bytes retain first observation and the original capture IDs');
 if(process.env.NANFENG_SEC_CAPTURE_PLAN)writeFileSync(process.env.NANFENG_SEC_CAPTURE_PLAN,JSON.stringify({now,plan:p,history:await buildSecFinancialHistory(data,full)}));
});
test('a different filing never supplies a field to the chosen annual cash period',async()=>{
 const c=JSON.parse(full.concepts.OperatingIncomeLoss);for(const p of c.units.USD)if(p.end==='2026-06-30')p.accn='0001193125-26-999999';
 const p=await buildSecFinancialCapture(data,{...full,concepts:{...full.concepts,OperatingIncomeLoss:JSON.stringify(c)}});assert.equal(p.supplement.values.operating_income,undefined);
 await assert.rejects(buildSecFinancialCapture({...data,cashCaptureAllowed:false},full),/来源/);
 await assert.rejects(buildSecFinancialCapture({...data,security:{...data.security,symbol:'AAPL'}},full),/公司/);
});
test('switching source after archival prevents the following cash write',async()=>{
 const entry={id:'US:MSFT:USD:stock',name:'微软',symbol:'MSFT',venue:'US',currency:'USD',kind:'stock'},calls=[];let current=true;
 await assert.rejects(captureSecFinancials('guest',entry,data,full,async(command)=>{calls.push(command);current=false;return {};},()=>current),/切换/);
 assert.deepEqual(calls,['ordinary_research_action']);
});
function publicBoundary(){
 const entry={id:'US:MSFT:USD:stock',name:'微软',symbol:'MSFT',venue:'US',currency:'USD',kind:'stock'},calls=[];
 const response={securities:[{...entry,catalog:scope.catalog,instrument:scope.entity,listing:'',timezone:'',from_ms:0,revision:1}],research_view:{scope,facts:[],questions:[],report:{publications:[],decisions:[]}},cash_view:{scope,checked_ms:now,snapshots:[]},financial_view:{version:1,scope,checked_ms:now,supplements:[]},cash_capture_allowed:true,financial_capture_allowed:true};
 const invoke=async(command,{request:r})=>{calls.push({command,request:r});
  if(command==='public_market_request'){assert.equal(r.action,'secDisclosure');assert.equal(r.symbol,'MSFT');return {body:r.range==='submissions'?full.submissions:full.concepts[r.range],fetchedMs:now};}
  if(command==='ordinary_research_action'){assert.equal(r.operation.action,'research_save');assert.equal(r.operation.fact.kind,'original');response.research_view.facts.push(r.operation.fact);return {};}
  if(command==='ordinary_cash_capture'){response.cash_view.checked_ms=Math.max(response.cash_view.checked_ms,r.draft.observed_ms);response.financial_view.checked_ms=response.cash_view.checked_ms;response.cash_view.snapshots.push({...r.draft,recorded_ms:response.cash_view.checked_ms});return {};}
  if(command==='ordinary_financial_capture'){response.financial_view.supplements.push({draft:r.draft,recorded_ms:response.cash_view.checked_ms});return {};}
  assert.equal(command,'ordinary_security_overview');return response;
 };
 return {entry,calls,invoke,response};
}
test('public refresh archives, captures and reads back along the original IPC owners, then avoids another fetch within TTL',async()=>{
 const b=publicBoundary(),saved=await refreshSecFinancials('sec-provider-qa',b.entry,data,b.invoke,()=>true,now);
 assert.equal(saved.cash.snapshots.length,19);assert.equal(saved.cash.snapshots[0].operating,'182935000000');assert.equal(saved.financial.supplements[0].draft.values.operating_income,'155237000000');
 assert.equal(b.calls.filter(c=>c.command==='public_market_request').length,13);assert.equal(b.calls.filter(c=>c.command==='ordinary_research_action').length,2);assert.equal(b.calls.filter(c=>c.command==='ordinary_cash_capture').length,19);assert.equal(b.calls.at(-1).command,'ordinary_security_overview');
 const count=b.calls.length;const again=await refreshSecFinancials('sec-provider-qa',b.entry,saved,b.invoke,()=>true,now+1000);assert.equal(b.calls.length,count);assert.equal(again,saved);
});
test('five real annual periods share the exact archived response and keep the 2025 restated comparison in 2025',async()=>{
 const plans=await buildSecFinancialHistory(data,full);assert.deepEqual(plans.map(p=>p.cash.period.end),['2026-06-30','2025-06-30','2024-06-30','2023-06-30','2022-06-30']);assert.equal(new Set(plans.map(p=>p.original.fact.id)).size,1);assert.equal(plans[1].cash.operating,'136162000000');assert.equal(plans[1].cash.period.fiscal_year,'期末2025-06-30');
 if(process.env.NANFENG_SEC_CAPTURE_HISTORY)writeFileSync(process.env.NANFENG_SEC_CAPTURE_HISTORY,JSON.stringify({now,plans}));
});
test('offline refresh keeps existing data and bounds retry; a switched company stops before any archive',async()=>{
 const b=publicBoundary();let count=0;
 await assert.rejects(refreshSecFinancials('offline-qa',b.entry,data,async()=>{count++;throw Error('HTTP403');},()=>true,now),/403/);
 assert.equal(await refreshSecFinancials('offline-qa',b.entry,data,async()=>{count++;throw Error('unexpected');},()=>true,now+1000),data);assert.equal(count,1);
 let current=true;const commands=[];await assert.rejects(refreshSecFinancials('switch-qa',b.entry,data,async command=>{commands.push(command);current=false;return {body:full.submissions,fetchedMs:now};},()=>current,now),/切换/);assert.deepEqual(commands,['public_market_request']);
});
test('unrelated new filing metadata never duplicates the same annual and quarterly source archives and records',async()=>{
 const b=publicBoundary(),saved=await captureSecFinancials('semantic-qa',b.entry,data,full,b.invoke);b.calls.length=0;
 const company=JSON.parse(full.submissions);company.formerNames.push({name:'Metadata-only replay',from:'2026-01-01',to:'2026-01-02'});
 const concept=JSON.parse(full.concepts.Assets);concept.description+=' Metadata-only replay.';
 const again=await captureSecFinancials('semantic-qa',b.entry,saved,{...full,submissions:JSON.stringify(company),concepts:{...full.concepts,Assets:JSON.stringify(concept)},observedMs:now+1000},b.invoke);
 assert.equal(again.cash.snapshots.length,19);assert.deepEqual(again.cash.snapshots,saved.cash.snapshots);assert.deepEqual(b.calls.map(c=>c.command),['ordinary_security_overview','ordinary_security_overview']);
});
test('a changed official annual value appends a new source while preserving its earlier observation',async()=>{
 const b=publicBoundary(),saved=await captureSecFinancials('correction-qa',b.entry,data,full,b.invoke),before=structuredClone(saved.cash.snapshots);
 const tag='NetCashProvidedByUsedInOperatingActivities',concept=JSON.parse(full.concepts[tag]);for(const p of concept.units.USD)if(p.start==='2025-07-01'&&p.end==='2026-06-30'&&p.accn==='0001193125-26-323660')p.val=182936000000;
 const changed=await captureSecFinancials('correction-qa',b.entry,saved,{...full,concepts:{...full.concepts,[tag]:JSON.stringify(concept)},observedMs:now+1000},b.invoke);
 assert.equal(changed.cash.snapshots.length,24);assert.deepEqual(changed.cash.snapshots.slice(0,19),before);assert.equal(changed.cash.snapshots.find(p=>p.observed_ms===now+1000&&p.period.end==='2026-06-30').operating,'182936000000');
 assert.equal(changed.research.facts.filter(p=>p.kind==='original').length,3);
});

test('fresh annual-only legacy Store fetches quarters without re-recording annual history; complete restart uses persisted TTL',async()=>{
 const b=publicBoundary(),annual=await buildSecFinancialHistory(data,full);
 b.response.research_view.facts.push(annual[0].original);
 b.response.cash_view.snapshots.push(...annual.map(p=>({...p.cash,recorded_ms:now})));
 b.response.financial_view.supplements.push(...annual.filter(p=>p.supplement).map(p=>({draft:p.supplement,recorded_ms:now})));
 const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
 const legacy=checkedOrdinaryOverview('guest',b.entry,b.response),before=structuredClone(legacy.cash.snapshots);
 const saved=await refreshSecFinancials('legacy-quarter-upgrade',b.entry,legacy,b.invoke,()=>true,now+1000);
 assert.deepEqual(saved.cash.snapshots.slice(0,5),before);assert.equal(saved.cash.snapshots.length,19);
 assert.equal(b.calls.filter(c=>c.command==='ordinary_cash_capture').length,14);assert.equal(b.calls.filter(c=>c.command==='ordinary_research_action').length,1);
 b.calls.length=0;assert.equal(await refreshSecFinancials('restart-persisted',b.entry,saved,b.invoke,()=>true,now+2000),saved);assert.equal(b.calls.length,0);
 b.response.financial_view.supplements.pop();const partial=checkedOrdinaryOverview('guest',b.entry,b.response);
 const repaired=await refreshSecFinancials('restart-partial',b.entry,partial,b.invoke,()=>true,now+3000);
 assert.equal(repaired.financial.supplements.length,19);assert.equal(b.calls.filter(c=>c.command==='ordinary_financial_capture').length,1);assert.equal(b.calls.filter(c=>c.command==='ordinary_cash_capture').length,0);
});
