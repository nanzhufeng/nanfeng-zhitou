import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const log=await readFile(new URL('../../../.runtime/g10-mixed-factors-native-final.log',import.meta.url),'utf8');
assert.match(log,/1 passed; 0 failed; 0 ignored/);
const marker='G10_MIXED_FACTORS_NATIVE=';
const line=log.split(/\r?\n/).find(v=>v.includes(marker));assert.ok(line,'successful actual Native DTO required');
const dto=JSON.parse(line.slice(line.indexOf(marker)+marker.length));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {PortfolioReturnsPanel}=await server.ssrLoadModule('/src/PortfolioReturnsPanel.tsx');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});

test('actual Native mixed factors bind sources and reject amounts, identity, time and prefix substitution',async()=>{
 const original=JSON.stringify(dto);
 const request=async()=>({portfolio_return_contribution:dto.contribution});
 assert.equal((await readFrozenContribution(dto.frozen,request)).mixed_fund_factors.total,'210');
 for(const mutation of ['id','time','currency','known','owner','source','prefix','amount','component','endpoint','partial']){
  const report=structuredClone(dto.contribution),m=report.mixed_fund_factors;
  if(mutation==='id')m.frozen_id='other';if(mutation==='time')m.from_ms++;
  if(mutation==='currency')m.currency='USD';if(mutation==='known')m.known_ms++;
  if(mutation==='owner')m.coverage.owner='other';if(mutation==='source')m.source_fingerprint='other';
  if(mutation==='prefix')m.opening_prefix='{}';if(mutation==='amount')m.nav_change='999';
  if(mutation==='component')m.items[0].fx_change='999';if(mutation==='endpoint')m.items[0].opening.conversion.amount='999';
  if(mutation==='partial')m.items[0].total=null;
  await assert.rejects(readFrozenContribution(dto.frozen,async()=>({portfolio_return_contribution:report})),undefined,mutation);
 }
 assert.equal((await readFrozenContribution(dto.legacy,async()=>({portfolio_return_contribution:dto.legacy_contribution}))).mixed_fund_factors.total,null);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(ContributionResult,{report:dto.contribution})));
 assert.match(host.textContent,/NAV 变化 90；汇率变化 120；合计 210 EUR/);assert.match(host.textContent,/本人完整期间声明条件下/);
 await act(async()=>root.render(h(ContributionResult,{report:dto.legacy_contribution})));
 assert.match(host.textContent,/旧冻结没有本人完整期间声明/);assert.doesNotMatch(host.textContent,/NAV 变化 90/);
 await act(async()=>root.unmount());host.remove();assert.equal(JSON.stringify(dto),original);
});

test('existing freeze review submits actual owner scope knowledge and sources; cancellation writes no coverage',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),operations=[];
 const request=async op=>{operations.push(structuredClone(op));if(op.action==='portfolio_return_sources')return {portfolio_return_sources:dto.sources};if(op.action==='portfolio_return_prepare')return {portfolio_return_preview:dto.preview};if(op.action==='portfolio_return_finish'&&op.publish)return {portfolio_return_frozen:dto.frozen};return {};};
 const button=text=>[...host.querySelectorAll('button')].find(v=>v.textContent===text);
 const click=async element=>{assert.ok(element);assert.equal(element.disabled,false);await act(async()=>element.click());};
 const type=async(label,value)=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e);const proto=e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;await act(async()=>{Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}));e.dispatchEvent(new window.Event('change',{bubbles:true}));});};
 await act(async()=>root.render(h(PortfolioReturnsPanel,{query:dto.sources.closing.query,readonly:false,revision:0,request,context:{from_ms:200,label:'Native golden'}})));
 await click(button('读取范围收益来源'));await type('收益审阅说明',dto.preview.report.draft.reason);await click(host.querySelector('[aria-label="确认收益口径"]'));await click(button('预览范围收益'));
 assert.match(host.textContent,/本人完整期间覆盖审阅|完整期间覆盖 · 本人声明/);
 await click(host.querySelector('[aria-label="声明完整期间覆盖"]'));await click(host.querySelector('[aria-label="确认冻结收益"]'));
 assert.equal(button('冻结范围收益').disabled,true);
 await type('完整期间覆盖理由',dto.frozen.period_coverage.evidence);await click(button('冻结范围收益'));
 const sent=operations.find(v=>v.action==='portfolio_return_finish'&&v.publish);
 assert.ok(sent);for(const key of ['owner','scope_id','source_fingerprint','from_ms','to_ms','known_ms','complete_period_declared','source_refs','evidence'])assert.deepEqual(sent.period_coverage[key],dto.frozen.period_coverage[key],key);
 assert.ok(sent.period_coverage.declared_ms>=sent.period_coverage.known_ms);
 await click(button('读取范围收益来源'));
 assert.ok(operations.filter(v=>v.action==='portfolio_return_finish'&&!v.publish).every(v=>v.period_coverage===undefined));
 await act(async()=>root.unmount());host.remove();
});
