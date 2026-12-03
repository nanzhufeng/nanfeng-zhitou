// Offline input for the Native public research contract. The scope is supplied
// by that Runtime's real initialization; financial values come from raw receipts.
import {readFileSync,writeFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {createServer} from 'vite';
const scope=JSON.parse(process.argv[2]),output=process.argv[3];
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{
 const {buildSecFinancialHistory,secAnnualConcepts,secSupplementConcepts}=await server.ssrLoadModule('/src/secFinancialCapture.ts');
 const now=Date.parse('2026-11-02T07:23:36Z');
 const raw=name=>readFileSync(resolve('src/fixtures/sec-disclosures-20261102/'+name),'utf8');
 const names={NetCashProvidedByUsedInOperatingActivities:'operating-cashflow',PaymentsToAcquirePropertyPlantAndEquipment:'cash-capex',WeightedAverageNumberOfDilutedSharesOutstanding:'diluted-shares',NetIncomeLoss:'net-income',RevenueFromContractWithCustomerExcludingAssessedTax:'revenue',ShareBasedCompensation:'share-compensation',OperatingIncomeLoss:'operating-income',Assets:'assets',Liabilities:'liabilities',StockholdersEquity:'equity',EarningsPerShareBasic:'basic-eps',EarningsPerShareDiluted:'diluted-eps'};
 const receipts={submissions:raw('microsoft-submissions.json'),concepts:Object.fromEntries([...new Set([...Object.values(secAnnualConcepts),...Object.values(secSupplementConcepts)])].map(tag=>[tag,raw('microsoft-'+names[tag]+'.json')])),observedMs:now};
 const data={loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:{symbol:'MSFT',venue:'US',kind:'stock',currency:'USD'},research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{scope,supplements:[]}};
 const annual=await buildSecFinancialHistory(data,receipts,'annual');
 const quarter=await buildSecFinancialHistory(data,receipts,'independent_quarter');
 writeFileSync(output,JSON.stringify({now,originals:[annual[0].original,quarter[0].original],plans:[...annual,...quarter].map(({cash,supplement})=>({cash,supplement}))}));
}finally{await server.close();}
