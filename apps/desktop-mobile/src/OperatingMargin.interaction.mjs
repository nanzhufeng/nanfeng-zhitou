import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
import {Window} from 'happy-dom';
const browser=new Window({url:'http://operating-margin.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
globalThis.fetch=async()=>{throw Error('No network in source-bound financial replay')};
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {checkedReportedFinancials}=await server.ssrLoadModule('/src/reportedFinancialsRead.ts');
const replay=JSON.parse(readFileSync(process.env.NANFENG_OPERATING_REPLAY,'utf8'));
const {query,result}=replay,data={cash:{snapshots:replay.parents},financial:{supplements:replay.supplements}};
const check=r=>checkedReportedFinancials({reported_financials:{query,result:r}},query,data);
after(async()=>{await server.close();await browser.happyDOM.close()});
test('the exact archived report accepts the new Core operating margin and old receipts',()=>{
 assert.equal(check(result).operating_margin.percent,'4.89903973');
 for(const omitted of [['operating_margin'],['gross_margin'],['operating_margin','gross_margin']]){
  const old=structuredClone(result);for(const key of omitted)delete old[key];assert.equal(check(old).status,'available');
 }
});
test('malformed or unbound operating results cannot masquerade as source values',()=>{
 for(const value of [null,{status:'available',percent:'NaN'},{status:'available',percent:4.8},{status:'missing',percent:'0'},{status:'available',percent:'4.8',basis:'net_income'},{status:'invented',percent:null}])assert.throws(()=>check({...result,operating_margin:value}));
 assert.throws(()=>check({...result,unknown_ratio:'4.8'}));
 const unavailable={...result,status:'no_source',snapshot:null,supplement:null};delete unavailable.gross_margin;assert.throws(()=>check(unavailable));
 const foreign=structuredClone(result);foreign.supplement.draft.scope.entity='f'.repeat(32);assert.throws(()=>check(foreign));
 for(const field of ['revenue','operating_income']){
  const r=structuredClone(result),sources=structuredClone(data);
  if(field==='revenue'){r.snapshot.revenue=null;sources.cash.snapshots.find(p=>p.id===r.snapshot.id).revenue=null;}
  else{delete r.supplement.draft.values.operating_income;delete sources.financial.supplements.find(p=>p.draft.id===r.supplement.draft.id).draft.values.operating_income;}
  // Remove the unrelated gross result so only the operating source gate decides.
  delete r.gross_margin;
  assert.throws(()=>checkedReportedFinancials({reported_financials:{query,result:r}},query,sources),/营业利润率来源/);
 }
});
test('source results show exact percentages, negative and zero values without fake missing percentages',async()=>{
 const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
 const {OperatingMarginValue}=await server.ssrLoadModule('/src/OperatingMarginValue.tsx');
 const render=async(value,body)=>{const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(()=>root.render(h(OperatingMarginValue,{value})));body(host)}finally{await act(()=>root.unmount());host.remove()}};
 for(const percent of ['4.89903973','-12.5','0'])await render({status:'available',percent},host=>{assert.ok(host.textContent.includes(percent+'%'));assert.match(host.textContent,/同原件营业利润 ÷ 营业收入/);assert.match(host.textContent,/不年化/)});
 for(const status of ['missing','non_positive_revenue','overflow'])await render({status,percent:null},host=>{assert.match(host.textContent,/营业利润率/);assert.doesNotMatch(host.textContent,/%/)});
 await render(undefined,host=>assert.equal(host.textContent,''));
});
