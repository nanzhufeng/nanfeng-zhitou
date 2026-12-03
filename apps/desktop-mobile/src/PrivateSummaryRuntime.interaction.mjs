import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {writeFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {CurrencySummaryPanel}=await server.ssrLoadModule('/src/CurrencySummaryPanel.tsx');
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const out='../../.runtime/account-analysis-implementation-20261105/thread143';
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent.trim()===text);assert.ok(el,text);assert.equal(el.disabled,false,text);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,100))})}
async function check(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>el.click())}
test('production private summary and opportunity forms dispatch to current mobile Runtime and cold read identical facts',async()=>{
 const child=spawn('/Users/nanzhufeng/Library/Caches/nanfeng-zhitou/target/debug/mobile-broker-source-contract',['--private-opportunity','--private-summary-rpc']);
 const queue=[],waiters=[];let stderr='';child.stderr.on('data',x=>stderr+=x);const lines=createInterface({input:child.stdout});
 lines.on('line',line=>{let v;try{v=JSON.parse(line)}catch{return}if(waiters.length)waiters.shift()(v);else queue.push(v)});
 const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('RPC timeout '+stderr)),15000);waiters.push(v=>{clearTimeout(timer);resolve(v)})});
 const trace=[];const rpc=async operation=>{child.stdin.write(JSON.stringify(operation)+'\n');const reply=await next();trace.push({operation,reply});return reply};
 let failCancel=false;const request=async operation=>{if(failCancel&&operation.action==='valuation_observation_finish'&&!operation.publish)throw Error('Isolated pre-dispatch transport failure');const reply=await rpc(operation);if(reply.error)throw Error(reply.error);return reply.finance};
 const c=document.createElement('div');document.body.append(c);let root=createRoot(c);
 try{
  const ready=await next();assert.equal(ready.ready,true);
  const initial=await request({action:'valuation_view',selection:{catalog:ready.scope.catalog,entity:ready.scope.entity}});
  const security=initial.securities.find(s=>s.instrument===ready.scope.entity);assert.ok(security);
  await act(async()=>root.render(h(CurrencySummaryPanel,{owner:ready.scope.owner,accounts:[{id:ready.account,currency:'USD'}],reportCurrency:'USD',readonly:false,revision:0,request})));
  await change(c,'汇总业务时点',new Date(ready.at).toISOString().slice(0,23));await change(c,'汇总UTC偏移',String(ready.offset));
  await click(c,'读取跨币汇总');assert.ok(c.querySelector('[aria-label="当前跨币汇总"]'),c.textContent.slice(-1200));
  const freezeCheck=[...c.querySelectorAll('label')].find(x=>x.textContent.includes('确认冻结上述参数')).querySelector('input');await act(async()=>freezeCheck.click());await click(c,'确认冻结汇总');
  const frozen=trace.find(x=>x.operation.action==='summary_freeze');assert.ok(frozen.operation.expected_net_worth);assert.ok(frozen.reply.finance.summary_frozen);
  const summary=frozen.reply.finance.summary_frozen;
  await act(async()=>root.unmount());root=createRoot(c);
  await act(async()=>root.render(h(ValuationPanel,{readonly:false,storageKind:'identity',securities:[security],request})));
  await change(c,'估值证券',ready.scope.entity);await click(c,'读取估值与机会');await click(c,'读取本人冻结汇总');await change(c,'机会组合冻结汇总',summary.id);await click(c,'读取所选证券的冻结组合来源');
  await change(c,'观察所用正式估值',ready.valuation.id);await change(c,'机会观察审阅依据','Same-chain synthetic review');await check(c,'确认人工机会条件');await click(c,'预览人工机会观察条件');
  assert.ok(c.querySelector('[aria-label="机会观察预览"]'),c.textContent.slice(-1600));
  const source=trace.find(x=>x.operation.action==='valuation_portfolio_source').reply.finance.valuation_portfolio_source;
  assert.equal(source.investable_cash,'980');assert.equal(source.portfolio_value,'1000');assert.equal(source.position_value,'20');
  failCancel=true;await change(c,'机会观察审阅依据','Retained edited review');assert.ok(c.querySelector('[aria-label="机会观察预览"]'));assert.match(c.textContent,/取消结果未确认/);
  failCancel=false;await click(c,'取消机会观察');assert.equal(c.querySelector('[aria-label="机会观察预览"]'),null);
  assert.equal((await request({action:'valuation_view',selection:{catalog:ready.scope.catalog,entity:ready.scope.entity}})).valuation_view.reports.length,0);
  const mapping=[...c.querySelectorAll('label')].find(x=>x.textContent.includes('将上述完整类别映射用于集中度门禁')).querySelector('input');await act(async()=>mapping.click());await change(c,`类别 ${security.symbol}`,'Synthetic sector');
  await check(c,'确认人工机会条件');await click(c,'预览人工机会观察条件');assert.ok(c.querySelector('[aria-label="机会观察预览"]'),c.textContent.slice(-1600));await check(c,'确认人工机会观察');await click(c,'确认保存机会观察');
  assert.ok(trace.some(x=>x.operation.action==='valuation_observation_from_summary_concentration_prepare'));
  const before=await request({action:'valuation_view',selection:{catalog:ready.scope.catalog,entity:ready.scope.entity}});assert.equal(before.valuation_view.reports.length,1);
  await rpc({control:'reopen'});const cold=await request({action:'valuation_view',selection:{catalog:ready.scope.catalog,entity:ready.scope.entity}});for(const key of ['observation','valuation','thesis','calculation'])assert.deepEqual(cold.valuation_view.reports[0][key],before.valuation_view.reports[0][key]);
 }finally{writeFileSync(out+'/same-chain-trace.json',JSON.stringify(trace,null,2));await act(async()=>root.unmount());c.remove();child.stdin.end();await new Promise(resolve=>child.once('exit',resolve));writeFileSync(out+'/rpc-stderr.log',stderr)}
});
