import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const log=await readFile(new URL('../../../.runtime/g10-cross-date-v5-native-01.log',import.meta.url),'utf8');
assert.match(log,/1 passed; 0 failed; 0 ignored/);
const marker='G10_CROSS_DATE_NATIVE=',line=log.split(/\r?\n/).find(v=>v.includes(marker));assert.ok(line);
const dto=JSON.parse(line.slice(line.indexOf(marker)+marker.length));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native v5 binds independent entitlement confirmation fee and tax dates',async()=>{
 const original=JSON.stringify(dto),read=(source,report)=>readFrozenContribution(source,async()=>({portfolio_return_contribution:report}));
 const result=await read(dto.frozen,dto.contribution),m=result.mixed_fund_factors;
 assert.deepEqual([m.nav_change,m.dividend,m.fee,m.tax,m.fx_change,m.total],['94.5','22.96','-0.83','-1.68','122.05','237']);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(ContributionResult,{report:result})));
 assert.match(host.textContent,/独立分红权益 28 USD/);assert.match(host.textContent,/权益时点 1970-01-01T00:00:00.225Z/);assert.match(host.textContent,/再投确认时点 1970-01-01T00:00:00.250Z/);assert.match(host.textContent,/净再投金额 25 USD/);
 assert.match(host.textContent,/扣费时点 1970-01-01T00:00:00.230Z · 实际 1 USD · 换算 0.83 EUR · FX 来源/);
 assert.match(host.textContent,/扣税时点 1970-01-01T00:00:00.240Z · 实际 2 USD · 换算 1.68 EUR · FX 来源/);
 for(const mutation of ['version','remove_confirmation_date','redundant_date','before_entitlement','after_end','remove_fee_fx','remove_tax_fx','fee_owner','tax_known','fee_currency','fee_value','coherent_fee_date_fx','source_fee_time','source_tax_time','remove_source_fee_time','raw','prefix','duplicate','entitlement_fx']){
  const report=structuredClone(dto.contribution),source=structuredClone(dto.frozen),m=report.mixed_fund_factors,fund=m.items.find(i=>i.fund),leg=fund.reinvestment_legs[0];
  if(mutation==='version')m.version='frozen-fund-cash-factors-v4';
  if(mutation==='remove_confirmation_date')delete leg.reinvestment_at_ms;
  if(mutation==='redundant_date')leg.reinvestment_at_ms=225;
  if(mutation==='before_entitlement')leg.reinvestment_at_ms=224;
  if(mutation==='after_end')leg.reinvestment_at_ms=401;
  if(mutation==='remove_fee_fx')delete leg.fee_conversion;if(mutation==='remove_tax_fx')delete leg.tax_conversion;
  if(mutation==='fee_owner')leg.fee_conversion.request.owner='22222222222222222222222222222222';
  if(mutation==='tax_known')leg.tax_conversion.request.known_ms++;
  if(mutation==='fee_currency')leg.fee_conversion.request.base='EUR';
  if(mutation==='fee_value')leg.fee_conversion.native_amount='2';
  if(mutation==='coherent_fee_date_fx'){leg.fee_conversion.request.at_ms=240;leg.fee_conversion.rate='0.84';leg.fee_conversion.amount='0.84';fund.fee=m.fee='-0.84';fund.fx_change='22.06';m.fx_change='122.06';}
  if(['source_fee_time','source_tax_time','remove_source_fee_time','raw'].includes(mutation)){
   const src=JSON.parse(leg.confirmation_source),p=src.confirmed.preview;
   if(mutation==='source_fee_time')p.file.wire.distribution_rights.fee_effective_ms=240;
   if(mutation==='source_tax_time')p.file.wire.distribution_rights.tax_effective_ms=251;
   if(mutation==='remove_source_fee_time')delete p.file.wire.distribution_rights.fee_effective_ms;
   if(mutation==='raw')p.file.raw[0]^=1;
   leg.confirmation_source=JSON.stringify(src);
  }
  if(mutation==='prefix')m.closing_prefix='{}';if(mutation==='duplicate')fund.reinvestment_legs.push(structuredClone(leg));
  if(mutation==='entitlement_fx')leg.conversion.request.at_ms=250;
  await assert.rejects(()=>read(source,report),undefined,mutation);
 }
 await read(dto.legacy,dto.legacy_contribution);assert.equal(JSON.stringify(dto),original);
 await act(async()=>root.unmount());host.remove();
});
