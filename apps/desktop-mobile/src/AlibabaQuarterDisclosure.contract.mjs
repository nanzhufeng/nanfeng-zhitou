import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readAlibabaQuarter,buildAlibabaQuarter,saveAlibabaQuarter,supportsAlibabaQuarter}=await server.ssrLoadModule('/src/alibabaQuarterDisclosure.ts');
const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');
after(()=>server.close());
const raw=new Uint8Array(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread76/quarter-source/alibaba-june-2026.pdf'));
const expected=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread76/quarter-source/reviewed-fields.json','utf8')).fields;
const entry=parseSearch(readFileSync(new URL('./fixtures/sec-disclosures-20261102/alibaba/search.json',import.meta.url),'utf8')).find(e=>e.symbol==='9988.HK');
const now=Date.now()-10000,scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const base=()=>({loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:entry,research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{version:1,scope,checked_ms:now,supplements:[]}});
const balanceFields=['total_assets','total_liabilities','total_equity','current_assets','current_liabilities','cash_equivalents'];
const {financialSupplementId}=await server.ssrLoadModule('/src/companyFinancialSupplement.ts');
async function draftId(d){const {id,...body}=d;return financialSupplementId(body)}
async function legacyQuarter(){
 const d=base(),p=await buildAlibabaQuarter(d,raw,now),old=structuredClone(p.supplement);
 for(const f of balanceFields)delete old.values[f];old.id=await draftId(old);
 d.research.facts.push(p.original);d.cash.snapshots.push({...p.cash,recorded_ms:now});d.financial.supplements.push({draft:old,recorded_ms:now});return {d,p,old};
}
test('PDF pages 19/20: June CNY million column, parent equity excludes NCI and mezzanine',async()=>{
 const p=await buildAlibabaQuarter(base(),raw,now),v=p.supplement.values;
 assert.deepEqual(Object.fromEntries(balanceFields.map(f=>[f,v[f]])),{total_assets:'1962109000000',total_liabilities:'848215000000',total_equity:'1049038000000',current_assets:'724854000000',current_liabilities:'532257000000',cash_equivalents:'142914000000'});
 assert.equal(BigInt(v.total_assets)-BigInt(v.total_liabilities)-BigInt(v.total_equity),57272000000n+7584000000n);
 assert.equal(v.total_debt,undefined);assert.equal(v.nopat,undefined);
});
test('legacy quarter appends one balance supplement; original/cash and first observation stay exact',async()=>{
 const {d,p,old}=await legacyQuarter(),before=JSON.stringify(d),next=await buildAlibabaQuarter(d,raw,now+1000);
 assert.equal(JSON.stringify(d),before);assert.deepEqual(next.original,p.original);assert.deepEqual(next.cash,p.cash);assert.equal(next.supplement.previous_id,old.id);
 for(const [k,v] of Object.entries(old.values))assert.equal(next.supplement.values[k],v);
 d.financial.supplements.push({draft:next.supplement,recorded_ms:now+1});assert.deepEqual((await buildAlibabaQuarter(d,raw,now+2000)).supplement,next.supplement);
});
test('legacy manual EPS/cash values and removed fields survive balance enrichment and repeated import',async()=>{
 const {d,old}=await legacyQuarter();const manual={...structuredClone(old),previous_id:old.id,values:{...old.values,diluted_eps:'0.45',cash_equivalents:'140000000000'},eps:{accounting:'adjusted',unit:'currency_per_share'}};
 delete manual.values.income_tax;manual.id=await draftId(manual);d.financial.supplements.push({draft:manual,recorded_ms:now+1});
 const next=await buildAlibabaQuarter(d,raw,now+1000);assert.equal(next.supplement.previous_id,manual.id);assert.equal(next.supplement.values.diluted_eps,'0.45');assert.equal(next.supplement.values.cash_equivalents,'140000000000');assert.equal(next.supplement.values.income_tax,undefined);assert.deepEqual(next.supplement.eps,manual.eps);
 d.financial.supplements.push({draft:next.supplement,recorded_ms:now+2});const removed={...structuredClone(next.supplement),previous_id:next.supplement.id};delete removed.values.total_equity;removed.id=await draftId(removed);d.financial.supplements.push({draft:removed,recorded_ms:now+3});
 assert.deepEqual((await buildAlibabaQuarter(d,raw,now+2000)).supplement,removed);
});
test('confirmed legacy enrichment writes only the existing supplement owner; stale manual revision writes nothing',async()=>{
 const {d,old}=await legacyQuarter(),next=await buildAlibabaQuarter(d,raw,now+1000),s=store();
 s.response.research_view.facts=structuredClone(d.research.facts);s.response.cash_view.snapshots=structuredClone(d.cash.snapshots);s.response.financial_view.supplements=structuredClone(d.financial.supplements);
 const saved=await saveAlibabaQuarter('quarter-test',entry,d,next,s.invoke,()=>true,true);
 assert.equal(saved.financial.supplements.length,2);assert.equal(s.calls.filter(c=>c==='ordinary_financial_capture').length,1);assert.equal(s.calls.filter(c=>c==='ordinary_research_action'||c==='ordinary_cash_capture').length,0);assert.deepEqual(saved.financial.supplements[0].draft,old);
 const before=s.calls.length;await saveAlibabaQuarter('quarter-test',entry,saved,await buildAlibabaQuarter(saved,raw,now+2000),s.invoke,()=>true,true);assert.ok(s.calls.slice(before).every(c=>c==='ordinary_security_overview'));
 const stale=await legacyQuarter(),candidate=await buildAlibabaQuarter(stale.d,raw,now+1000),s2=store();s2.response.research_view.facts=stale.d.research.facts;s2.response.cash_view.snapshots=stale.d.cash.snapshots;s2.response.financial_view.supplements=structuredClone(stale.d.financial.supplements);
 const manual={...structuredClone(stale.old),previous_id:stale.old.id,values:{...stale.old.values,diluted_eps:'0.44'}};manual.id=await draftId(manual);s2.response.financial_view.supplements.push({draft:manual,recorded_ms:now+1});
 await assert.rejects(saveAlibabaQuarter('quarter-test',entry,stale.d,candidate,s2.invoke,()=>true,true),/已变化/);assert.ok(s2.calls.every(c=>c==='ordinary_security_overview'));
});
test('actual issuer PDF: consolidated CNY quarter, full CapEx and ordinary GAAP EPS match independent reviewed receipt',async()=>{
 const r=await readAlibabaQuarter(raw),p=await buildAlibabaQuarter(base(),raw,now);
 assert.equal(r.pages.length,25);assert.equal(r.cash.operating,expected.cash_from_operations);assert.equal(r.cash.cash_capex,expected.cash_capex_narrative);
 assert.equal(r.cash.diluted_shares,expected.diluted_weighted_average_ordinary_shares);assert.equal(r.cash.net_income,expected.net_income_consolidated);
 assert.equal(r.values.diluted_eps,expected.diluted_eps);assert.equal(r.values.basic_eps,expected.basic_eps);
 assert.equal(r.values.cost_of_revenue,expected.cost_of_revenue);assert.equal(r.values.income_tax,expected.income_tax);assert.equal(r.values.operating_income,expected.operating_income);
 assert.equal(BigInt(r.cash.operating)-BigInt(r.cash.cash_capex),-44733000000n);assert.notEqual((BigInt(r.cash.operating)-BigInt(r.cash.cash_capex)).toString(),expected.issuer_adjusted_fcf);
 assert.equal(p.cash.period.kind,'independent_quarter');assert.equal(p.cash.period.fiscal_year,'FY2027 Q1');assert.equal(p.cash.series.currency,'CNY');assert.equal(p.cash.share_compensation,null);
 assert.equal(p.cash.published_ms,Date.parse('2026-08-20T16:00:00Z'));assert.equal(p.cash.observed_ms,now);
 assert.deepEqual(p.original.fact.document,Array.from(raw));assert.notEqual(p.cash.series.provider,'SEC EDGAR · CIK0001577552');assert.equal(p.supplement.eps.accounting,'reported');
 writeFileSync(process.env.NANFENG_ALIBABA_QUARTER_PLAN??'../../.runtime/account-analysis-implementation-20261105/thread77/quarter-plan.json',JSON.stringify(p));
});
test('changed bytes, wrong counter, ADS, source permissions and pre-publication timestamps fail closed',async()=>{
 const changed=raw.slice();changed[100]^=1;await assert.rejects(readAlibabaQuarter(changed));await assert.rejects(readAlibabaQuarter(raw.subarray(1)));
 for(const change of [{symbol:'BABA',venue:'US',currency:'USD'},{symbol:'89988',currency:'CNY'},{currency:'USD'},{kind:'fund'}])assert.equal(supportsAlibabaQuarter({...entry,...change}),false);
 for(const change of [{cashCaptureAllowed:false},{financialCaptureAllowed:false},{loading:true},{security:{...entry,symbol:'MSFT',venue:'US',currency:'USD'}}])await assert.rejects(buildAlibabaQuarter({...base(),...change},raw,now));
 await assert.rejects(buildAlibabaQuarter(base(),raw,Date.parse('2026-08-20T12:00:00Z')));
});
test('reimport preserves first observation and a manual EPS correction/removal without extending the chain',async()=>{
 const d=base(),p=await buildAlibabaQuarter(d,raw,now);d.research.facts.push(p.original);d.cash.snapshots.push({...p.cash,recorded_ms:now});
 d.financial.supplements.push({draft:p.supplement,recorded_ms:now},{draft:{...p.supplement,id:'4'.repeat(32),previous_id:p.supplement.id,values:{diluted_eps:'0.45'}},recorded_ms:now+1});
 const next=await buildAlibabaQuarter(d,raw,now+1000);assert.deepEqual(next.cash,p.cash);assert.deepEqual(next.original,p.original);assert.deepEqual(next.supplement,d.financial.supplements[1].draft);
 assert.equal(next.supplement.values.cost_of_revenue,undefined);
});
function store(){
 const response={securities:[{...entry,catalog:scope.catalog,instrument:scope.entity,listing:'',timezone:'',from_ms:0,revision:1}],research_view:{scope,facts:[],questions:[],report:{publications:[],decisions:[]}},cash_view:{scope,checked_ms:Date.now(),snapshots:[]},financial_view:{version:1,scope,checked_ms:Date.now(),supplements:[]},cash_capture_allowed:true,financial_capture_allowed:true};
 const calls=[];let lost=true;
 const invoke=async(command,{request:r})=>{calls.push(command);
  if(command==='ordinary_security_overview')return response;
  if(command==='ordinary_research_action')response.research_view.facts.push(r.operation.fact);
  else if(command==='ordinary_cash_capture')response.cash_view.snapshots.push({...r.draft,recorded_ms:now});
  else if(command==='ordinary_financial_capture')response.financial_view.supplements.push({draft:r.draft,recorded_ms:now});
  else throw Error('unexpected command '+command);
  if(lost){lost=false;throw Error('committed but reply lost');}return {};
 };return {response,calls,invoke};
}
test('lost original receipt rereads exact value; all three owners save once and reimport writes nothing',async()=>{
 const d=base(),p=await buildAlibabaQuarter(d,raw,now),s=store();
 const saved=await saveAlibabaQuarter('quarter-test',entry,d,p,s.invoke,()=>true,true);
 assert.equal(saved.cash.snapshots.length,1);assert.equal(saved.financial.supplements.length,1);assert.equal(saved.research.facts.length,1);
 const again=await buildAlibabaQuarter(saved,raw,now+1000);await saveAlibabaQuarter('quarter-test',entry,saved,again,s.invoke,()=>true,true);
 for(const command of ['ordinary_research_action','ordinary_cash_capture','ordinary_financial_capture'])assert.equal(s.calls.filter(c=>c===command).length,1);
 assert.ok(!s.calls.includes('public_market_request'));
});
test('cancelled confirmation, company switch and a corrupt readback cannot be accepted as a save',async()=>{
 const d=base(),p=await buildAlibabaQuarter(d,raw,now),s=store();
 await assert.rejects(saveAlibabaQuarter('quarter-test',entry,d,p,s.invoke,()=>true,false));assert.equal(s.calls.length,0);
 await assert.rejects(saveAlibabaQuarter('quarter-test',entry,d,p,s.invoke,()=>false,true));assert.equal(s.calls.length,0);
 const corrupt=async(c,a)=>{const v=await s.invoke(c,a);if(c==='ordinary_security_overview'&&s.response.cash_view.snapshots.length)s.response.cash_view.snapshots[0].revenue='0';return v};
 await assert.rejects(saveAlibabaQuarter('quarter-test',entry,d,p,corrupt,()=>true,true));
});
