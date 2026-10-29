import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const log=await readFile(new URL('../../../.runtime/g10-capital-factors-native-final.log',import.meta.url),'utf8');
assert.match(log,/1 passed; 0 failed; 0 ignored/);
const marker='G10_CAPITAL_FACTORS_NATIVE=',line=log.split(/\r?\n/).find(v=>v.includes(marker));assert.ok(line);
const dto=JSON.parse(line.slice(line.indexOf(marker)+marker.length));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native v2 principal binds frozen receipt cash record and exact independent NAV FX gold',async()=>{
 const original=JSON.stringify(dto),read=(source,report)=>readFrozenContribution(source,async()=>({portfolio_return_contribution:report}));
 const result=await read(dto.frozen,dto.contribution);assert.equal(result.mixed_fund_factors.total,'217.2');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(ContributionResult,{report:result})));
 assert.match(host.textContent,/NAV 变化 97.2；汇率变化 120；合计 217.2 EUR/);
 assert.match(host.textContent,/FX 21.66/);assert.match(host.textContent,/FX 98.34/);
 assert.match(host.textContent,/份额变化 20/);assert.match(host.textContent,/份额变化 -10/);assert.match(host.textContent,/实际到账/);assert.match(host.textContent,/到账凭据/);
 for(const mutation of ['version','missing_leg','principal','shares','nav','at','owner','component','fx','receipt_owner','cash_record','confirmed','fee','flow_proof','flow_source','sum','partial']){
  const report=structuredClone(dto.contribution),source=structuredClone(dto.frozen),m=report.mixed_fund_factors,fund=m.items.find(i=>i.fund),leg=fund.capital_legs[0];
  if(mutation==='version')m.version='frozen-fund-cash-factors-v1';if(mutation==='missing_leg')fund.capital_legs.pop();
  if(mutation==='principal')leg.native='51';if(mutation==='shares')leg.share_delta='21';if(mutation==='nav')leg.confirmation_nav='2.6';if(mutation==='at')leg.at_ms++;
  if(mutation==='owner')leg.conversion.request.owner='other';if(mutation==='component')leg.fund_component_id='fund:other';if(mutation==='fx')leg.conversion.amount='99';if(mutation==='sum')fund.fx_change='22.14';if(mutation==='partial')fund.total=null;
  if(['receipt_owner','cash_record','confirmed','fee'].includes(mutation)){
   const receipt=JSON.parse(leg.receipt_source);
   if(mutation==='receipt_owner')receipt.preview.owner='other';if(mutation==='cash_record')receipt.cash_record.event.evidence.natural_key='other';
   if(mutation==='confirmed')receipt.preview.confirmation.confirmed_value='51';if(mutation==='fee')receipt.preview.amounts.fee_amount=null;
   leg.receipt_source=JSON.stringify(receipt);
  }
  if(mutation==='flow_proof')source.report.sources.flows[0].proof='other';if(mutation==='flow_source'){const record=JSON.parse(source.report.sources.flows[0].source);record.event.evidence.natural_key='other';source.report.sources.flows[0].source=JSON.stringify(record);}
  await assert.rejects(read(source,report),undefined,mutation);
 }
 await act(async()=>root.render(h(ContributionResult,{report:dto.legacy_contribution})));
 assert.match(host.textContent,/旧冻结没有本人完整期间声明/);assert.doesNotMatch(host.textContent,/NAV 变化 97.2/);
 await act(async()=>root.unmount());host.remove();assert.equal(JSON.stringify(dto),original);
});
