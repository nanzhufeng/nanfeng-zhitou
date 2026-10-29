import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const log=await readFile(new URL('../../../.runtime/g10-reinvestment-costs-native-01.log',import.meta.url),'utf8');
assert.match(log,/1 passed; 0 failed; 0 ignored/);
const marker='G10_REINVESTMENT_COSTS_NATIVE=',line=log.split(/\r?\n/).find(v=>v.includes(marker));assert.ok(line);
const dto=JSON.parse(line.slice(line.indexOf(marker)+marker.length));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native v4 gross rights actual fee tax and net reinvestment bind to frozen originals',async()=>{
 const original=JSON.stringify(dto),read=(source,report)=>readFrozenContribution(source,async()=>({portfolio_return_contribution:report}));
 const result=await read(dto.frozen,dto.contribution),m=result.mixed_fund_factors;
 assert.deepEqual([m.nav_change,m.dividend,m.fee,m.tax,m.fx_change,m.total],['94.5','23.8','-0.85','-1.7','121.25','237']);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(ContributionResult,{report:result})));
 assert.match(host.textContent,/NAV 变化 94.5；分红 23.8；费用 -0.85；税款 -1.7；汇率变化 121.25；合计 237 EUR/);
 assert.match(host.textContent,/独立分红权益 28 USD · 实际新增份额 10/);assert.match(host.textContent,/明确费用 1、税款 2/);
 assert.match(host.textContent,/净再投金额 25 USD/);
 for(const mutation of ['version','fee','tax','coherent_cost_swap','negative_fee','negative_tax','gross','units','nav','fx','report_fee','report_tax','missing_fee','missing_tax','source_fee','source_tax','source_net','raw','owner','prefix','duplicate','unknown_fee','unknown_tax']){
  const report=structuredClone(dto.contribution),source=structuredClone(dto.frozen),m=report.mixed_fund_factors,fund=m.items.find(i=>i.fund),leg=fund.reinvestment_legs[0];
  if(mutation==='version')m.version='frozen-fund-cash-factors-v3';if(mutation==='fee')leg.fee='2';if(mutation==='tax')leg.tax='1';if(mutation==='negative_fee')leg.fee='-1';if(mutation==='negative_tax')leg.tax='-2';
  if(mutation==='coherent_cost_swap'){leg.fee='2';leg.tax='1';fund.fee=m.fee='-1.7';fund.tax=m.tax='-0.85';}
  if(mutation==='gross')leg.native='29';if(mutation==='units')leg.share_delta='11';if(mutation==='nav')leg.confirmation_nav='2.6';if(mutation==='fx')leg.conversion.rate='0.86';
  if(mutation==='report_fee')m.fee='-0.84';if(mutation==='report_tax')fund.tax='-1.6';if(mutation==='missing_fee')delete m.fee;if(mutation==='missing_tax')delete fund.tax;
  if(['source_fee','source_tax','source_net','raw','owner'].includes(mutation)){
   const src=JSON.parse(leg.confirmation_source),p=src.confirmed.preview;
   if(mutation==='source_fee')p.file.wire.distribution_rights.fee='0';if(mutation==='source_tax')p.file.wire.distribution_rights.tax='0';if(mutation==='source_net')p.confirmation.confirmed_value='28';if(mutation==='raw')p.file.raw[0]^=1;if(mutation==='owner')src.candidate.order.owner='22222222222222222222222222222222';
   leg.confirmation_source=JSON.stringify(src);
  }
  if(mutation==='prefix')m.closing_prefix='{}';if(mutation==='duplicate')fund.reinvestment_legs.push(structuredClone(leg));
  if(mutation.startsWith('unknown_')){m.issue='synthetic_unknown';m.nav_change=null;m.fx_change=null;m.total=null;}
  await assert.rejects(()=>read(source,report),undefined,mutation);
 }
 const legacy=await read(dto.legacy,dto.legacy_contribution);assert.equal(legacy.mixed_fund_factors.issue,'mixed_period_coverage_missing');assert.equal(legacy.mixed_fund_factors.fee,undefined);
 assert.equal(JSON.stringify(dto),original);await act(async()=>root.unmount());host.remove();
});
