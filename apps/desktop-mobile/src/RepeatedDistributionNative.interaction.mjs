import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-repeat-cost-v7-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native v7 repeated debits and reversal bind each event to its first original',async()=>{
 const original=JSON.stringify(dto),read=(f,r)=>readFrozenContribution(f,async()=>({portfolio_return_contribution:r}));
 const result=await read(dto.frozen,dto.contribution);assert.equal(result.mixed_fund_factors.total,'231.15');assert.equal(result.mixed_fund_factors.fee,'-2.0805');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(ContributionResult,{report:result})));
 assert.match(host.textContent,/独立权益原件/);assert.match(host.textContent,/在途净额 23.5 USD/);assert.match(host.textContent,/冲销/);assert.match(host.textContent,/native-fee-reversal/);assert.match(host.textContent,/native-fee-second/);
 for(const mutation of ['event_id','event_source','event_sha','reversal','event_date','missing_event','parent']){
  const r=structuredClone(dto.contribution),d=r.mixed_fund_factors.items.find(i=>i.fund).distribution,e=d.events.find(e=>e.event_id==='native-fee-reversal');
  if(mutation==='event_id')e.event_id='fake-reversal';if(mutation==='event_source')e.original_id=d.originals.at(-1).publication.original_id;if(mutation==='event_sha')e.original_sha256='0'.repeat(64);if(mutation==='reversal')delete e.reverses;if(mutation==='event_date')e.at_ms++;if(mutation==='missing_event')d.events.splice(d.events.indexOf(e),1);if(mutation==='parent')d.originals.at(-1).publication.supersedes_original_id=d.originals[0].publication.original_id;
  await assert.rejects(()=>read(dto.frozen,r),undefined,mutation);
 }
 await act(async()=>root.unmount());host.remove();assert.equal(JSON.stringify(dto),original);
});
