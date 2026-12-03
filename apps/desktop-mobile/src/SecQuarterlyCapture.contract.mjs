import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {buildSecFinancialCapture,buildSecFinancialHistory}=await server.ssrLoadModule('/src/secFinancialCapture.ts');
after(()=>server.close());
const now=Date.parse('2026-11-02T07:23:36Z'),scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const data={loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:{symbol:'MSFT',venue:'US',kind:'stock',currency:'USD'},research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{scope,supplements:[]}};
const names={NetCashProvidedByUsedInOperatingActivities:'operating-cashflow',PaymentsToAcquirePropertyPlantAndEquipment:'cash-capex',WeightedAverageNumberOfDilutedSharesOutstanding:'diluted-shares',NetIncomeLoss:'net-income',RevenueFromContractWithCustomerExcludingAssessedTax:'revenue',ShareBasedCompensation:'share-compensation',OperatingIncomeLoss:'operating-income',Assets:'assets',Liabilities:'liabilities',StockholdersEquity:'equity',EarningsPerShareBasic:'basic-eps',EarningsPerShareDiluted:'diluted-eps'};
const raw=name=>readFileSync(new URL('./fixtures/sec-disclosures-20261102/microsoft-'+name+'.json',import.meta.url),'utf8');
const receipts={submissions:raw('submissions'),concepts:Object.fromEntries(Object.entries(names).map(([tag,name])=>[tag,raw(name)])),observedMs:now};
test('actual SEC 10-Q direct quarter binds cash and EPS to the same filing without annual or YTD substitution',async()=>{
 const p=await buildSecFinancialCapture(data,receipts,undefined,'independent_quarter');
 assert.equal(p.cash.period.kind,'independent_quarter');assert.equal(p.cash.period.start,'2026-07-01');assert.equal(p.cash.period.end,'2026-09-30');assert.equal(p.cash.operating,'58000000000');assert.equal(p.cash.cash_capex,'39367000000');assert.equal(p.cash.diluted_shares,'7446000000');assert.equal(p.cash.revenue,'92279000000');assert.equal(p.supplement.values.operating_income,'45915000000');assert.equal(p.supplement.values.diluted_eps,'4.92');assert.notEqual(p.cash.published_ms,now);
 const plans=await buildSecFinancialHistory(data,receipts,'independent_quarter');assert.ok(plans.length>1);assert.ok(plans.every(p=>p.cash.period.kind==='independent_quarter'&&!p.cash.period.end.endsWith('06-30')));assert.equal(new Set(plans.map(p=>p.original.fact.id)).size,1);
 const annual=await buildSecFinancialHistory(data,receipts);assert.equal(annual.length,5);assert.notEqual(annual[0].original.fact.id,p.original.fact.id);
 if(process.env.NANFENG_SEC_QUARTER_PLAN)writeFileSync(process.env.NANFENG_SEC_QUARTER_PLAN,JSON.stringify({now,plans,annual}));
});
