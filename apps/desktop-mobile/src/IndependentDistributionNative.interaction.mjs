import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-independent-native-actual-03.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native independent pending endpoints, originals, costs and consumption remain bound to frozen v6',async()=>{
 const original=JSON.stringify(dto),host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 for(const [sample,gold] of [[dto,'237'],...dto.cross_endpoints.map((s,i)=>[s,['69','76.79','123.75'][i]])]){
  const read=(source,report)=>readFrozenContribution(source,async()=>({portfolio_return_contribution:report}));
  const result=await read(sample.frozen,sample.contribution);assert.equal(result.mixed_fund_factors.total,gold);
  await act(async()=>root.render(h(ContributionResult,{report:result})));
  assert.match(host.textContent,/独立权益原件/);assert.match(host.textContent,/在途净额/);assert.match(host.textContent,/实际扣费/);assert.match(host.textContent,/实际扣税/);
  if(gold==='69'){assert.match(host.textContent,/期末份额 NAV 价值 200 USD · 在途净额 25 USD/);}
  if(gold==='76.79'){assert.match(host.textContent,/期初份额 NAV 价值 200 USD · 在途净额 28 USD/);assert.match(host.textContent,/期末份额 NAV 价值 275 USD · 在途净额 0 USD/);assert.equal(result.mixed_fund_factors.dividend,'0');}
  for(const mutation of ['raw','sha','owner','parent','seq','known','event_time','event_amount','event_missing','event_duplicate','prefix','coverage','pending','summary_pending','consumption','consumption_raw','consumption_owner','consumption_duplicate']){
   const r=structuredClone(sample.contribution),f=structuredClone(sample.frozen),m=r.mixed_fund_factors,i=m.items.find(i=>i.fund),d=i.distribution,p=d.originals[1].publication;
   if(mutation==='raw')d.originals[0].document[0]=0;if(mutation==='sha')p.original_sha256='0'.repeat(64);if(mutation==='owner')p.identity.owner='a'.repeat(32);
   if(mutation==='parent')p.supersedes_original_id='0'.repeat(32);if(mutation==='seq')p.seq='9007199254740993';if(mutation==='known')p.known_ms=String(m.known_ms+1);
   if(mutation==='event_time'&&d.events.length)d.events[0].at_ms++;if(mutation==='event_amount'&&d.events.length)d.events[0].amount='999';if(mutation==='event_missing')d.events.pop();if(mutation==='event_duplicate'&&d.events.length)d.events.push(structuredClone(d.events[0]));
   if(mutation==='prefix')d.closing_end++;if(mutation==='coverage')f.period_coverage.source_refs=f.period_coverage.source_refs.filter(s=>!s.startsWith('distribution-'));
   if(mutation==='pending')i.opening.native='999';
   if(mutation==='summary_pending')f.report.sources.opening.fund_portfolio.rows[0].pending_distribution.amount='999';
   if(mutation.startsWith('consumption')&&!d.consumptions.length)continue;
   if(mutation==='consumption')d.consumptions[0].consumption.net='26';
   if(mutation==='consumption_raw'||mutation==='consumption_owner'){const s=JSON.parse(d.consumptions[0].source);if(mutation==='consumption_raw')s.confirmed.preview.file.raw[0]=0;else s.candidate.order.owner='a'.repeat(32);d.consumptions[0].source=JSON.stringify(s);}
   if(mutation==='consumption_duplicate')d.consumptions.push(structuredClone(d.consumptions[0]));
   await assert.rejects(()=>read(f,r),undefined,mutation);
  }
 }
 await act(async()=>root.unmount());host.remove();assert.equal(JSON.stringify(dto),original);
});
