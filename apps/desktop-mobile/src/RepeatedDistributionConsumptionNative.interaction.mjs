import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-repeat-cost-v7-consumption-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native v7 complete costs consume 23.5 once into 9.4 shares with zero pending and no external flow',async()=>{
 const original=JSON.stringify(dto),read=r=>readFrozenContribution(dto.frozen,async()=>({portfolio_return_contribution:r}));
 const result=await read(dto.contribution),factor=result.mixed_fund_factors,item=factor.items.find(i=>i.distribution);
 assert.equal(factor.total,'235.38');assert.equal(factor.nav_change,'94.23');assert.equal(item.distribution.consumptions[0].shares,'9.4');assert.equal(item.distribution.consumptions[0].consumption.net,'23.5');assert.equal(dto.sources.flows.length,0);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>root.render(h(ContributionResult,{report:result})));assert.match(host.textContent,/期末份额 NAV 价值 328.2 USD · 在途净额 0 USD/);assert.match(host.textContent,/内部再投核销 23.5 USD · 实际份额 9.4/);assert.match(host.textContent,/被冲销事件 native-fee-second/);
  for(const mutation of ['duplicate','net','shares','confirmation_date']){const r=structuredClone(dto.contribution),d=r.mixed_fund_factors.items.find(i=>i.distribution).distribution,p=d.consumptions[0];if(mutation==='duplicate')d.consumptions.push(structuredClone(p));if(mutation==='net')p.consumption.net='25';if(mutation==='shares')p.shares='10';if(mutation==='confirmation_date')p.consumption.confirmation_ms=247;await assert.rejects(()=>read(r),undefined,mutation);}
 }finally{await act(async()=>root.unmount());host.remove();}assert.equal(JSON.stringify(dto),original);
});
