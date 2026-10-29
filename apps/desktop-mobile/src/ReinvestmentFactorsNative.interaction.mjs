import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const log=await readFile(new URL('../../../.runtime/g10-reinvestment-native-final.log',import.meta.url),'utf8');
assert.match(log,/1 passed; 0 failed; 0 ignored/);
const marker='G10_REINVESTMENT_FACTORS_NATIVE=',line=log.split(/\r?\n/).find(v=>v.includes(marker));assert.ok(line);
const dto=JSON.parse(line.slice(line.indexOf(marker)+marker.length));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native v3 independent rights and full original bind exact NAV dividend FX to frozen prefix',async()=>{
 const original=JSON.stringify(dto),read=(source,report)=>readFrozenContribution(source,async()=>({portfolio_return_contribution:report}));
 const result=await read(dto.frozen,dto.contribution);assert.equal(result.mixed_fund_factors.total,'237');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(ContributionResult,{report:result})));
 assert.match(host.textContent,/NAV 变化 94.5；分红 21.25；汇率变化 121.25；合计 237 EUR/);
 assert.match(host.textContent,/独立分红权益 25 USD · 实际新增份额 10/);assert.match(host.textContent,/确认 NAV 2.5/);
 assert.match(host.textContent,/明确费用 0、税款 0/);assert.match(host.textContent,/权益来源 independent original gross entitlement/);
 assert.match(host.textContent,/权益时点 1970-01-01T00:00:00.250Z/);
 assert.match(host.textContent,/再投确认时点 1970-01-01T00:00:00.250Z/);
 for(const mutation of ['version','missing','duplicate','component','cash_leg','rights','shares','nav','fee','tax','at','fx','sum','dividend','unknown_amount','source_empty','raw','sha','wire','owner','account','catalog','fund','currency','reference','rights_time','rights_source','rights_fee','confirmation','recorded','prefix','statement','projection','coherent_original_owner']){
  const report=structuredClone(dto.contribution),source=structuredClone(dto.frozen),m=report.mixed_fund_factors,fund=m.items.find(i=>i.fund),leg=fund.reinvestment_legs[0];
  if(mutation==='version')m.version='frozen-fund-cash-factors-v2';if(mutation==='missing')fund.reinvestment_legs=[];if(mutation==='duplicate')fund.reinvestment_legs.push(structuredClone(leg));
  if(mutation==='component')leg.fund_component_id='fund:other';if(mutation==='cash_leg'){fund.reinvestment_legs=[];m.items.find(i=>!i.fund).reinvestment_legs=[leg];}
  if(mutation==='rights')leg.native='26';if(mutation==='shares')leg.share_delta='11';if(mutation==='nav')leg.confirmation_nav='2.6';if(mutation==='fee')leg.fee='1';if(mutation==='tax')leg.tax='1';if(mutation==='at')leg.at_ms++;
  if(mutation==='fx')leg.conversion.amount='22';if(mutation==='sum')fund.fx_change='22';if(mutation==='dividend')fund.dividend='22';if(mutation==='unknown_amount')m.issue='mixed_reinvestment_source_invalid';if(mutation==='source_empty')leg.confirmation_source='';
  if(['raw','sha','wire','owner','account','catalog','fund','currency','reference','rights_time','rights_source','rights_fee','confirmation','recorded','prefix','statement','projection','coherent_original_owner'].includes(mutation)){
   const src=JSON.parse(leg.confirmation_source),p=src.confirmed.preview,file=p.file,w=file.wire,rights=w.distribution_rights;
   if(mutation==='raw')file.raw[0]=0;if(mutation==='sha')file.raw_sha256='0'.repeat(64);if(mutation==='wire')w.value='26';
   if(['owner','account','catalog','fund','currency'].includes(mutation))src.candidate.order[mutation]='other';if(mutation==='reference')rights.distribution_ref='other';if(mutation==='rights_time')rights.effective_ms++;
   if(mutation==='rights_source')rights.source='';if(mutation==='rights_fee')delete rights.fee;if(mutation==='confirmation')p.confirmation.confirmed_shares='11';if(mutation==='recorded')src.confirmed.recorded_ms=m.known_ms+1;
   if(mutation==='prefix')src.confirmed.order_end=source.report.sources.closing.cursor.funds.orders+1;if(mutation==='statement')src.candidate.draft.statement_id='other';if(mutation==='projection')p.projection.projection.owner='other';
   if(mutation==='coherent_original_owner'){
    file.owner='other';src.candidate.order.owner='other';rights.source='self-consistent replacement';file.raw=Array.from(new TextEncoder().encode(JSON.stringify(w)));
    file.raw_sha256=createHash('sha256').update(new Uint8Array(file.raw)).digest('hex');p.confirmation.evidence_fingerprint=file.raw_sha256;
   }
   leg.confirmation_source=JSON.stringify(src);
  }
  await assert.rejects(read(source,report),undefined,mutation);
 }
 await act(async()=>root.render(h(ContributionResult,{report:dto.legacy_contribution})));
 assert.match(host.textContent,/旧冻结没有本人完整期间声明/);assert.doesNotMatch(host.textContent,/独立分红权益 25/);
 await act(async()=>root.unmount());host.remove();assert.equal(JSON.stringify(dto),original);
});
