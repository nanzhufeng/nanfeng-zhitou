import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const fixture=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/earnings-capture-contract.json','utf8'));
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});after(()=>server.close());
const {buildEstimateCapture,checkedEstimateCapture,sameEstimateCapture}=await server.ssrLoadModule('/src/earningsCapture.ts'),{checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts'),{utcInputValue}=await server.ssrLoadModule('/src/reportingUtc.ts');
const {request,overview,response,now_ms:now}=fixture,entry=request.security,data=checkedOrdinaryOverview(request.namespace,entry,overview),d=request.draft;
const fields={source:d.source_record,metric:d.series.metric,year:d.series.fiscal_year,end:d.series.fiscal_end,definition:d.series.fiscal_definition,currency:d.series.currency,unit:d.series.unit,accounting:d.series.accounting_basis,shares:d.series.share_basis,provider:d.series.provider,timezone:d.series.timezone,observed:utcInputValue(String(d.observed_ms)),published:utcInputValue(String(d.published_ms)),value:d.value,analysts:String(d.analyst_count),quality:d.quality};
test('original Rust capture request and receipt match the frontend content identity and strict source binding',async()=>{
 const actual=await buildEstimateCapture(data,fields,now);assert.deepEqual(actual,d);assert.equal(sameEstimateCapture(checkedEstimateCapture(request.namespace,entry,data,actual,response),actual),true);assert.equal('recorded_ms' in actual,false);
 const normalized=await buildEstimateCapture(data,{...fields,value:'8.6100',analysts:'020'},now);assert.equal(normalized.id,d.id);
});
test('missing times, unknown sources and invalid decimals cannot become zero or a prepared capture',async()=>{
 for(const patch of [{observed:''},{observed:'nonsense'},{end:'2025-02-30'},{source:'8'.repeat(32)},{value:''},{value:'1e8'},{value:'79228162514264337593543950336'},{analysts:'-1'},{currency:'usd'},{timezone:'unknown/zone'}])await assert.rejects(()=>buildEstimateCapture(data,{...fields,...patch},now));
 await assert.rejects(()=>buildEstimateCapture({...data,estimateCaptureAllowed:false},fields,now));
});
test('a changed receipt, backdated fetched time or foreign source never unlocks the saved state',()=>{
 for(const change of [r=>r.estimate_capture.snapshot.id='8'.repeat(32),r=>r.estimate_capture.snapshot.value='9',r=>r.estimate_capture.snapshot.recorded_ms=now-50000,r=>r.estimate_capture.snapshot.series.scope.owner='8'.repeat(32),r=>r.estimate_capture.inserted='true']){const bad=structuredClone(response);change(bad);assert.throws(()=>checkedEstimateCapture(request.namespace,entry,data,d,bad));}
});
