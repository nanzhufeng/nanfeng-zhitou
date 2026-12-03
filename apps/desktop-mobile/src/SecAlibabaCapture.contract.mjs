import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {buildSecFinancialCapture,buildSecFinancialHistory,supportsSecFinancials}=await server.ssrLoadModule('/src/secFinancialCapture.ts');
const {readSecAnnualDisclosure}=await server.ssrLoadModule('/src/secDisclosures.ts');
const {refreshSecFinancials}=await server.ssrLoadModule('/src/secFinancialProvider.ts');
after(()=>server.close());
const raw=name=>readFileSync(new URL('./fixtures/sec-disclosures-20261102/alibaba/'+name+'.json',import.meta.url),'utf8');
const now=Date.parse('2026-11-02T09:10:00Z'),scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');
const entry=parseSearch(raw('search')).find(e=>e.symbol==='9988.HK'&&e.venue==='HK');assert.ok(entry);
const data={loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:entry,research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{scope,supplements:[]}};
const tags=['NetCashProvidedByUsedInOperatingActivities','WeightedAverageNumberOfDilutedSharesOutstanding','NetIncomeLoss','Revenues','OperatingIncomeLoss','Assets','Liabilities','StockholdersEquity','EarningsPerShareBasic','EarningsPerShareDiluted'];
const receipts={submissions:raw('submissions'),concepts:Object.fromEntries(tags.map(t=>[t,raw(t)])),observedMs:now};
test('official Alibaba 20-F binds CNY ordinary-share facts to HK09988 without ADS or currency conversion',async()=>{
 const p=await buildSecFinancialCapture(data,receipts);
 assert.equal(p.cash.period.start,'2025-04-01');assert.equal(p.cash.period.end,'2026-03-31');
 assert.equal(p.cash.series.currency,'CNY');assert.match(p.cash.series.share_basis,/ordinary/);
 assert.equal(p.cash.operating,'76213000000');assert.equal(p.cash.revenue,'1023670000000');assert.equal(p.cash.diluted_shares,'19235000000');
 assert.equal(p.cash.cash_capex,null);assert.equal(p.cash.share_compensation,null);
 assert.equal(p.supplement.values.diluted_eps,'5.5');assert.equal(p.supplement.values.basic_eps,'5.7');assert.equal(p.supplement.values.operating_income,'50150000000');
 const archive=JSON.parse(new TextDecoder().decode(Uint8Array.from(p.original.fact.document)));
 assert.equal(archive.cik,'0001577552');assert.equal(archive.latest_form,'20-F');assert.equal(archive.listing_binding.symbol,'9988.HK');assert.equal(archive.listing_binding.ads_ordinary_ratio,8);assert.equal(archive.listing_binding.conversion_performed,false);
 assert.ok(p.original.fact.document.length<=1048576);
 if(process.env.NANFENG_ALIBABA_CAPTURE_PLAN)writeFileSync(process.env.NANFENG_ALIBABA_CAPTURE_PLAN,JSON.stringify({now,security:entry,plan:p,history:await buildSecFinancialHistory(data,receipts)}));
});
test('the verified ordinary profile refuses ADS, RMB counter, wrong issuer and changed trading currency',async()=>{
 for(const changed of [{symbol:'09988'},{symbol:'9988'},{symbol:'BABA',venue:'US',currency:'USD'},{symbol:'89988',currency:'CNY'},{currency:'CNY'}])assert.equal(supportsSecFinancials({...entry,...changed}),false);
 const company=JSON.parse(receipts.submissions);company.cik='0000789019';
 await assert.rejects(buildSecFinancialCapture(data,{...receipts,submissions:JSON.stringify(company)}),/公司|身份/);
});
test('HK automatic refresh requests only its verified issuer concepts and reads all five partial years back',async()=>{
 const calls=[],response={securities:[{...entry,catalog:scope.catalog,instrument:scope.entity,listing:'',timezone:'',from_ms:0,revision:1}],research_view:{scope,facts:[],questions:[],report:{publications:[],decisions:[]}},cash_view:{scope,checked_ms:now,snapshots:[]},financial_view:{version:1,scope,checked_ms:now,supplements:[]},cash_capture_allowed:true,financial_capture_allowed:true};
 const invoke=async(command,{request:r})=>{calls.push({command,request:r});
  if(command==='public_market_request'){if(r.range==='annual-inline-2026'){const {alibabaInlineSource}=await server.ssrLoadModule('/src/secAlibabaInline.ts');const bytes=readFileSync('../../.runtime/account-analysis-implementation-20261105/thread57/alibaba-2026-official-inline.htm');return {body:JSON.stringify({format:'sec-issuer-inline-gzip-v1',url:alibabaInlineSource.url,sha256:alibabaInlineSource.sha256,original_bytes:bytes.length,gzip_base64:gzipSync(bytes).toString('base64')}),fetchedMs:now};}assert.equal(r.symbol,'BABA');assert.ok(r.range==='submissions'||tags.includes(r.range));return {body:r.range==='submissions'?receipts.submissions:receipts.concepts[r.range],fetchedMs:now};}
  if(command==='ordinary_research_action'){response.research_view.facts.push(r.operation.fact);return {};}
  if(command==='ordinary_cash_capture'){response.cash_view.snapshots.push({...r.draft,recorded_ms:now});return {};}
  if(command==='ordinary_financial_capture'){response.financial_view.supplements.push({draft:r.draft,recorded_ms:now});return {};}
  assert.equal(command,'ordinary_security_overview');return response;
 };
 const saved=await refreshSecFinancials('alibaba-qa',entry,data,invoke,()=>true,now);
 assert.equal(calls.filter(c=>c.command==='public_market_request').length,12);assert.equal(saved.cash.snapshots.length,5);
 assert.ok(saved.cash.snapshots.every(p=>p.series.currency==='CNY'));assert.equal(saved.cash.snapshots[0].cash_capex,'126063000000');assert.equal(saved.cash.snapshots[0].share_compensation,'14821000000');
 assert.equal(saved.financial.supplements[0].draft.values.diluted_eps,'5.5');
 const count=calls.length;assert.equal(await refreshSecFinancials('alibaba-qa',entry,saved,invoke,()=>true,now+1000),saved);assert.equal(calls.length,count);
});

test('20-F support requires an explicitly bound issuer and does not loosen the default 10-K adapter',()=>{
 const tag='NetCashProvidedByUsedInOperatingActivities';
 assert.equal(readSecAnnualDisclosure(receipts.submissions,receipts.concepts[tag],'BABA',{tag,unit:'CNY'},now).annual.length,0);
 assert.throws(()=>readSecAnnualDisclosure(receipts.submissions,receipts.concepts[tag],'BABA',{tag,unit:'CNY',issuer:{cik:'0000789019',annualForm:'20-F'}},now),/公司身份/);
});

test('the actual public search declaration enters the same financial profile without a display-code alias',async()=>{
 const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');const selected=parseSearch(raw('search')).find(e=>e.venue==='HK');
 assert.equal(selected.symbol,'9988.HK');assert.equal(selected.currency,'HKD');
 const plan=await buildSecFinancialCapture({...data,security:selected},receipts);assert.equal(plan.cash.series.currency,'CNY');assert.equal(plan.supplement.values.diluted_eps,'5.5');
});
