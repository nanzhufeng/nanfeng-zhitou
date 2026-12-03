import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ValuationCandidateForm}=await server.ssrLoadModule('/src/ValuationCandidateForm.tsx');
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const anchor={evidence_id:'4'.repeat(32),fingerprint:'5'.repeat(64)};
const thesis={id:'6'.repeat(32),version:2,reference_fingerprint:'b'.repeat(64),frozen_candidate:{scope,title:'已审阅的正式研究',evidence:[{anchor}]}};
const publicFact={kind:'evidence',fact:{id:anchor.evidence_id,scope,kind:'public_fact',title:'已归档财务事实',applicable_from_ms:1,applicable_to_ms:null}};
test('valuation page registers raw form dirtiness, preserves a cancelled scope replacement and rejects same-ID wrong content',async()=>{
 let saved=null,wrong=true;const states=[];
 const security={catalog:scope.catalog,instrument:scope.entity,symbol:'FIX',currency:'USD'};
 const request=async operation=>{
  if(operation.action==='valuation_candidate'){saved=operation.candidate;return {valuation_calculation:{status:{status:'computed'}}}}
  if(operation.action==='valuation_view')return {valuation_view:{scope,thesis_fingerprints:{[thesis.id]:thesis.reference_fingerprint},research:[{kind:'publication',fact:thesis},publicFact],facts:saved?[{kind:'candidate',value:wrong?{...saved,reason:'wrong receipt'}:Object.fromEntries(Object.entries(saved).reverse())}]:[],calculations:[],reports:[]}};
  throw Error(`unexpected ${operation.action}`);
 };
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const click=async label=>{const button=[...container.querySelectorAll('button')].find(item=>item.textContent===label);assert.ok(button,label);assert.equal(button.disabled,false,label);await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,30))})};
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request,onDraftStateChange:state=>states.push(state)})));
  await change(container,'估值证券',scope.entity);await click('读取估值与机会');
  const clock=Date.now;try{Date.now=()=>clock()+120000;await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request,onDraftStateChange:state=>states.push(state)})));assert.equal(states.at(-1).dirty,false,'untouched default expiry must not become dirty as time advances')}finally{Date.now=clock}
  await fill(container);
  assert.equal(states.at(-1).dirty,true);
  await change(container,'机会观察审阅依据','unrelated opportunity draft');
  await change(container,'估值证券','');await click('继续编辑估值与机会');
  assert.equal(container.querySelector('[aria-label="估值证券"]').value,scope.entity);
  assert.equal(container.querySelector('[aria-label="估值保存理由"]').value,'新增本人审阅的估值候选');
  await submit(container);
  assert.equal(container.querySelector('[aria-label="估值保存理由"]').disabled,true);
  assert.equal(states.at(-1).uncertain,true);
  await click('核对估值候选保存状态');
  assert.equal(states.at(-1).uncertain,true);
  wrong=false;await click('核对估值候选保存状态');
  assert.equal(container.querySelector('[aria-label="估值保存理由"]').value,'');
  assert.equal(container.querySelector('[aria-label="机会观察审阅依据"]').value,'unrelated opportunity draft');
  assert.equal(states.at(-1).dirty,true);assert.equal(states.at(-1).uncertain,false);
  await change(container,'估值证券','');await click('丢弃草稿并切换公司');
  assert.equal(container.querySelector('[aria-label="估值证券"]').value,'');
  assert.equal(states.at(-1).dirty,false);
 }finally{await act(async()=>root.unmount());container.remove()}
});
async function change(container,label,value){const field=container.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{const proto=field.tagName==='SELECT'?window.HTMLSelectElement.prototype:field.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function mount(onSave,onVerify=async()=>false,theses=[thesis],research=[publicFact],publications=[],extra={}){const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);await act(async()=>root.render(createElement(ValuationCandidateForm,{scope,theses,research,publications,currency:'USD',disabled:false,onSave,onVerify,...extra})));return {container,close:async()=>{await act(async()=>root.unmount());container.remove()}}}
const localTime=ms=>{const date=new Date(ms),local=new Date(ms-date.getTimezoneOffset()*60000);return local.toISOString().slice(0,19)};
async function fill(container){
 await change(container,'估值正式研究',thesis.id);
 await change(container,'估值适用性理由','常态盈利为正，采用直接每股估值');
 await change(container,'估值时点',localTime(Date.now()-86400000));
 const evidence=container.querySelector(`[aria-label="财务证据 ${anchor.evidence_id}"]`);assert.ok(evidence,'explicit financial evidence selection');await act(async()=>evidence.click());
 await change(container,'估值有效期',localTime(Date.now()+30*86400000));
 for(const [index,name] of ['悲观','基准','乐观'].entries()){
  await change(container,`${name} 每股收益`,String(index+2));
  await change(container,`${name} P/E 倍数`,String((index+1)*10));
 }
 await change(container,'估值理想边际','0.2');
 await change(container,'估值吸引力边际','0.4');
 await change(container,'估值关键假设','收入增长\n利润率稳定');
 await change(container,'估值主要风险','需求下降');
 await change(container,'估值保存理由','新增本人审阅的估值候选');
}
test('opinion in a formal Thesis is not silently submitted as financial evidence',async()=>{
 const opinionAnchor={evidence_id:'7'.repeat(32),fingerprint:'8'.repeat(64)};
 const mixed={...thesis,frozen_candidate:{...thesis.frozen_candidate,evidence:[{anchor},{anchor:opinionAnchor}]}};
 const opinion={kind:'evidence',fact:{id:opinionAnchor.evidence_id,scope,kind:'author_opinion',title:'作者判断',applicable_from_ms:1,applicable_to_ms:null}};
 const saved=[];const mounted=await mount(async candidate=>saved.push(candidate),async()=>false,[mixed],[publicFact,opinion]);
 try{
  await fill(mounted.container);
  assert.equal(mounted.container.querySelector(`[aria-label="财务证据 ${opinionAnchor.evidence_id}"]`),null);
  await submit(mounted.container);
  assert.equal(saved.length,1);
  assert.deepEqual(saved[0].financial_evidence,[anchor]);
  assert.equal(saved[0].thesis.fingerprint,thesis.reference_fingerprint);
 }finally{await mounted.close()}
});
test('financial evidence must be explicitly selected and applicable at valuation time',async()=>{
 const futureAnchor={evidence_id:'9'.repeat(32),fingerprint:'a'.repeat(64)};
 const withFuture={...thesis,frozen_candidate:{...thesis.frozen_candidate,evidence:[{anchor},{anchor:futureAnchor}]}};
 const future={kind:'evidence',fact:{id:futureAnchor.evidence_id,scope,kind:'public_fact',title:'未来财报',applicable_from_ms:Date.now()+86400000,applicable_to_ms:null}};
 const saves=[];const mounted=await mount(async candidate=>saves.push(candidate),async()=>false,[withFuture],[publicFact,future]);
 try{
  await fill(mounted.container);
  assert.equal(mounted.container.querySelector(`[aria-label="财务证据 ${futureAnchor.evidence_id}"]`),null);
  await act(async()=>mounted.container.querySelector(`[aria-label="财务证据 ${anchor.evidence_id}"]`).click());
  await submit(mounted.container);
  assert.equal(saves.length,0);
  assert.match(mounted.container.querySelector('[role="status"]').textContent,/明确选择.*公共财务事实/);
 }finally{await mounted.close()}
});
test('valuation time supports seconds after a Thesis published within the current minute',async()=>{
 const fresh={...thesis,confirmed_ms:Date.now()-10000};
 const mounted=await mount(async()=>{},async()=>false,[fresh]);
 try{
  const field=mounted.container.querySelector('[aria-label="估值时点"]');
  assert.equal(field.step,'1');
  await fill(mounted.container);
  await change(mounted.container,'估值时点',localTime(Date.now()-2000));
  await submit(mounted.container);
  assert.equal(mounted.container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(mounted.container.querySelector('[role="status"]'),null);
 }finally{await mounted.close()}
});
async function submit(container){await act(async()=>container.querySelector('[aria-label="确认保存估值候选"]').click());const button=[...container.querySelectorAll('button')].find(item=>item.textContent==='保存估值候选');assert.ok(!button.disabled,`submit disabled: checked=${container.querySelector('[aria-label="确认保存估值候选"]').checked}; thesis=${container.querySelector('[aria-label="估值正式研究"]').value}`);await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,20))})}

test('P/E form requires manual values and saves a candidate tied to the exact formal Thesis and evidence',async()=>{
 const saves=[];const mounted=await mount(async candidate=>saves.push(candidate));
 try{
  const {container}=mounted;
  assert.equal(container.querySelector('[aria-label="悲观 每股收益"]').value,'');
  assert.equal(container.querySelector('button').disabled,true);
  await fill(container);
  await submit(container);
  assert.equal(saves.length,1);
  const candidate=saves[0];
  assert.equal(candidate.model,'price_earnings');
  assert.deepEqual(candidate.financial_evidence,[anchor]);
  assert.deepEqual(candidate.thesis,{id:thesis.id,fingerprint:thesis.reference_fingerprint});
  assert.deepEqual(candidate.per_share_scenarios,[{value:'2',multiple:'10'},{value:'3',multiple:'20'},{value:'4',multiple:'30'}]);
  assert.deepEqual(candidate.assumptions,['收入增长','利润率稳定']);
  assert.equal(candidate.scenarios[0].fcff,null);
  assert.equal(container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(container.querySelector('[role="status"]'),null);
 }finally{await mounted.close()}
});

test('revision form retains explicit inputs and binds the latest same-security valuation version without overwriting history',async()=>{
 const old={id:'c'.repeat(32),version:1,frozen_candidate:{scope,valuation_id:'d'.repeat(32),model:'price_earnings'}};
 const latest={...old,id:'e'.repeat(32),version:2};
 const foreign={...old,id:'f'.repeat(32),version:3,frozen_candidate:{...old.frozen_candidate,scope:{...scope,entity:'a'.repeat(32)}}};
 const publications=[old,latest,foreign],before=JSON.stringify(publications),saves=[];
 const mounted=await mount(async candidate=>saves.push(candidate),async()=>false,[thesis],[publicFact],publications);
 try{
  await fill(mounted.container);
  const selector=mounted.container.querySelector('[aria-label="修订基础估值版本"]');assert.ok(selector,'Existing valuation needs an explicit revision path');
  assert.deepEqual([...selector.options].map(option=>option.value),['',latest.id]);
  await change(mounted.container,'修订基础估值版本',latest.id);
  assert.equal(mounted.container.querySelector('[aria-label="估值保存理由"]').value,'新增本人审阅的估值候选');
  await submit(mounted.container);
  assert.equal(saves.length,1);assert.equal(saves[0].valuation_id,old.frozen_candidate.valuation_id);assert.equal(saves[0].base_publication,latest.id);
  assert.notEqual(saves[0].id,old.id);assert.equal(JSON.stringify(publications),before);
  assert.equal(mounted.container.querySelector('[aria-label="修订基础估值版本"]').value,'');
 }finally{await mounted.close()}
});

test('a newer publication arriving during revision preserves inputs and rejects the stale base before saving',async()=>{
 const base={id:'c'.repeat(32),version:1,frozen_candidate:{scope,valuation_id:'d'.repeat(32),model:'price_earnings'}};
 const publications=[base],saves=[];
 const mounted=await mount(async candidate=>saves.push(candidate),async()=>false,[thesis],[publicFact],publications);
 try{
  await fill(mounted.container);await change(mounted.container,'修订基础估值版本',base.id);
  publications.push({...base,id:'e'.repeat(32),version:2});
  await submit(mounted.container);
  assert.equal(saves.length,0);assert.match(mounted.container.textContent,/修订基础版本已变化/);
  assert.equal(mounted.container.querySelector('[aria-label="估值保存理由"]').value,'新增本人审阅的估值候选');
 }finally{await mounted.close()}
});

test('invalid scenario does not call save and preserves the form',async()=>{
 let calls=0;const mounted=await mount(async()=>{calls++});
 try{
  await change(mounted.container,'估值正式研究',thesis.id);
  await act(async()=>mounted.container.querySelector('[aria-label="确认保存估值候选"]').click());
  await act(async()=>[...mounted.container.querySelectorAll('button')].find(item=>item.textContent==='保存估值候选').click());
  assert.equal(calls,0);
  assert.match(mounted.container.querySelector('[role="status"]').textContent,/估值时点/);
  assert.equal(mounted.container.querySelector('[aria-label="估值正式研究"]').value,thesis.id);
 }finally{await mounted.close()}
});

test('valuation time before formal Thesis publication is rejected before save',async()=>{
 let calls=0;const mounted=await mount(async()=>{calls++},async()=>false,[{...thesis,confirmed_ms:Date.now()}]);
 try{
  await fill(mounted.container);await submit(mounted.container);
  assert.equal(calls,0);
  assert.match(mounted.container.querySelector('[role="status"]').textContent,/早于所选正式研究/);
 }finally{await mounted.close()}
});

test('equity P/FCF uses explicit per-share cash flow without enterprise cash or share bridge',async()=>{
 const saves=[];const mounted=await mount(async candidate=>saves.push(candidate));
 try{
  await fill(mounted.container);
  await change(mounted.container,'人工估值模型','equity_free_cash_flow_multiple');
  assert.ok(mounted.container.querySelector('[aria-label="悲观 每股自由现金流"]'));
  await submit(mounted.container);
  assert.equal(saves.length,1);
  assert.equal(saves[0].model,'equity_free_cash_flow_multiple');
  assert.equal(saves[0].excess_cash,null);
  assert.equal(saves[0].basic_shares,null);
  assert.deepEqual(saves[0].per_share_scenarios[0],{value:'2',multiple:'10'});
 }finally{await mounted.close()}
});

test('forward FCFF records explicit enterprise cash and share units without per-share input',async()=>{
 const saves=[];const mounted=await mount(async candidate=>saves.push(candidate));
 try{
  await fill(mounted.container);
  await change(mounted.container,'人工估值模型','fcff_forward_multiple');
  await change(mounted.container,'FCFF 金额单位','millions');
  await change(mounted.container,'FCFF 股数单位','millions');
  await change(mounted.container,'FCFF 超额现金','20');
  await change(mounted.container,'FCFF 有息债务','10');
  await change(mounted.container,'FCFF 基础股数','100');
  await change(mounted.container,'FCFF 增量稀释股数','5');
  assert.ok(mounted.container.querySelector('[aria-label="悲观 FCFF"]'));
  await submit(mounted.container);
  assert.equal(saves.length,1);
  assert.equal(saves[0].model,'fcff_forward_multiple');
  assert.equal(saves[0].monetary_unit,'millions');
  assert.equal(saves[0].share_unit,'millions');
  assert.equal(saves[0].per_share_scenarios,null);
  assert.deepEqual(saves[0].scenarios[0],{fcff:'2',multiple:'10'});
  assert.equal(saves[0].basic_shares,'100');
 }finally{await mounted.close()}
});

test('DCF records yearly paths, WACC and terminal growth with the matching forecast horizon',async()=>{
 const saves=[];const mounted=await mount(async candidate=>saves.push(candidate));
 try{
  await fill(mounted.container);
  await change(mounted.container,'人工估值模型','fcff_dcf');
  await change(mounted.container,'FCFF 超额现金','20');
  await change(mounted.container,'FCFF 有息债务','10');
  await change(mounted.container,'FCFF 基础股数','100');
  await change(mounted.container,'FCFF 增量稀释股数','5');
  await change(mounted.container,'DCF 折现率','0.1');
  for(const [index,name] of ['悲观','基准','乐观'].entries()){
   await change(mounted.container,`${name} 逐年 FCFF`,`${index+2}, ${index+3}`);
   await change(mounted.container,`${name} 永续增长率`,String((index+1)/100));
  }
  await submit(mounted.container);
  assert.equal(saves.length,1);
  assert.equal(saves[0].model,'fcff_dcf');
  assert.equal(saves[0].per_share_scenarios,null);
  assert.deepEqual(saves[0].dcf,{discount_rate:'0.1',scenarios:[{annual_fcff:['2','3'],terminal_growth:'0.01'},{annual_fcff:['3','4'],terminal_growth:'0.02'},{annual_fcff:['4','5'],terminal_growth:'0.03'}]});
  assert.equal(saves[0].forecast_end_ms-saves[0].forecast_start_ms,2*365*86400000);
 }finally{await mounted.close()}
});

test('uncertain write blocks another candidate until reread confirms the same candidate ID',async()=>{
 const ids=[];const checked=[];const mounted=await mount(async candidate=>{ids.push(candidate.id);throw Error('reply interrupted')},async id=>{checked.push(id);return true});
 try{
  await fill(mounted.container);await submit(mounted.container);
  assert.ok(ids.length===1,mounted.container.querySelector('[role="status"]')?.textContent??'no status');
  assert.equal([...mounted.container.querySelectorAll('button')].find(item=>item.textContent==='保存估值候选').disabled,true);
  await act(async()=>[...mounted.container.querySelectorAll('button')].find(item=>item.textContent==='核对估值候选保存状态').click());
  assert.deepEqual(checked,ids);
  assert.equal(mounted.container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(mounted.container.querySelector('[role="status"]'),null);
  assert.equal(ids.length,1);
 }finally{await mounted.close()}
});

test('missing Thesis receipt blocks save and preserves the manually filled candidate',async()=>{
 const saves=[];const mounted=await mount(async candidate=>saves.push(candidate),async()=>false,[{...thesis,reference_fingerprint:undefined}]);
 try{await fill(mounted.container);await submit(mounted.container);assert.equal(saves.length,0);assert.match(mounted.container.textContent,/未取得正式研究版本的核对指纹/);assert.equal(mounted.container.querySelector('[aria-label="估值保存理由"]').value,'新增本人审阅的估值候选');}finally{await mounted.close()}
});
test('normal valuation page reads, saves and rereads a P/E candidate before reporting success',async()=>{
 const calls=[];let saved=null;
 const security={editable:true,kind:'stock',catalog:scope.catalog,instrument:scope.entity,listing:'fixture',symbol:'FIX',name:'Fixture',venue:'fixture',currency:'USD',timezone:'UTC',from_ms:1,revision:1};
 const request=async operation=>{
  calls.push(operation.action);
  if(operation.action==='valuation_candidate'){saved=operation.candidate;return {valuation_calculation:{status:{status:'computed'}}}}
  if(operation.action==='valuation_view')return {valuation_view:{scope,thesis_fingerprints:{[thesis.id]:thesis.reference_fingerprint},research:[{kind:'publication',fact:Object.fromEntries(Object.entries(thesis).reverse())},publicFact],facts:saved?[{kind:'candidate',value:saved}]:[],calculations:[],reports:[]}};
  throw Error(`unexpected operation: ${operation.action}`);
 };
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request})));
  assert.equal(container.querySelector('[aria-label="透明估值与机会审阅"]').open,true);
  await change(container,'估值证券',scope.entity);
  await act(async()=>[...container.querySelectorAll('button')].find(item=>item.textContent==='读取估值与机会').click());
  assert.ok(container.querySelector('[aria-label="人工估值候选表单"]'));
  await fill(container);await submit(container);
  assert.ok(calls.length===3,container.querySelector('[aria-label="人工估值候选表单"] [role="status"]')?.textContent??'no status');
  assert.deepEqual(calls,['valuation_view','valuation_candidate','valuation_view']);
  assert.equal(saved.thesis.id,thesis.id);
  assert.equal(container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(container.querySelector('[aria-label="确认保存估值候选"]').checked,false);assert.equal(container.querySelector('[aria-label="人工估值候选表单"] [role="status"]'),null);
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('advanced valuation input does not manufacture financial evidence from every Thesis reference',async()=>{
 const security={editable:true,kind:'stock',catalog:scope.catalog,instrument:scope.entity,listing:'fixture',symbol:'FIX',name:'Fixture',venue:'fixture',currency:'USD',timezone:'UTC',from_ms:1,revision:1};
 const opinionAnchor={evidence_id:'7'.repeat(32),fingerprint:'8'.repeat(64)};
 const mixed={...thesis,frozen_candidate:{...thesis.frozen_candidate,evidence:[{anchor},{anchor:opinionAnchor}]}};
 const request=async operation=>({valuation_view:{scope,research:[{kind:'publication',fact:mixed},publicFact],facts:[],calculations:[],reports:[]}});
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request})));
  await change(container,'估值证券',scope.entity);
  await act(async()=>[...container.querySelectorAll('button')].find(item=>item.textContent==='读取估值与机会').click());
  assert.equal([...container.querySelectorAll('button')].some(item=>item.textContent==='填写合成估值候选'),false);
  assert.ok(container.querySelector('[aria-label="人工估值候选表单"]'));
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('normal valuation page with missing domain map cannot submit a candidate',async()=>{
 const calls=[];
 const security={editable:true,kind:'stock',catalog:scope.catalog,instrument:scope.entity,listing:'fixture',symbol:'FIX',name:'Fixture',venue:'fixture',currency:'USD',timezone:'UTC',from_ms:1,revision:1};
 const request=async operation=>{calls.push(operation.action);assert.equal(operation.action,'valuation_view');return {valuation_view:{scope,research:[{kind:'publication',fact:thesis},publicFact],facts:[],calculations:[],reports:[]}}};
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request})));
  await change(container,'估值证券',scope.entity);
  await act(async()=>[...container.querySelectorAll('button')].find(item=>item.textContent==='读取估值与机会').click());
  await fill(container);await submit(container);
  assert.deepEqual(calls,['valuation_view']);
  assert.match(container.querySelector('[aria-label="人工估值候选表单"] [role="status"]').textContent,/未取得正式研究版本的核对指纹/);
 }finally{await act(async()=>root.unmount());container.remove()}
});


test('ordinary pending valuation restores exact input without confirmation and rejects stale page writes',async()=>{
 const extra={ordinaryDraftNamespace:'valuation-recovery-test'},saved=[];
 const save=async candidate=>{saved.push(candidate);throw Error('lost reply')};
 const a=await mount(save,async()=>true,[thesis],[publicFact],[],extra),b=await mount(save,async()=>false,[thesis],[publicFact],[],extra);
 try{
  await fill(a.container);await fill(b.container);await change(b.container,'估值保存理由','另一页面输入');
  await submit(a.container);assert.equal(saved.length,1);
  await submit(b.container);assert.equal(saved.length,1);assert.match(b.container.textContent,/另一页面已修改/);
 }finally{await a.close();await b.close()}
 const restored=await mount(save,async(id,c)=>{assert.deepEqual(c,saved[0]);return id===saved[0].id},[thesis],[publicFact],[],extra);
 try{
  assert.equal(restored.container.querySelector('[aria-label="估值保存理由"]').value,'新增本人审阅的估值候选');
  assert.equal(restored.container.querySelector('[aria-label="确认保存估值候选"]').checked,false);assert.equal(saved.length,1);
  await act(async()=>[...restored.container.querySelectorAll('button')].find(x=>x.textContent==='核对估值候选保存状态').click());
  assert.equal(restored.container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(saved.length,1);
 }finally{await restored.close()}
 const cleared=await mount(save,async()=>false,[thesis],[publicFact],[],extra);
 try{assert.equal(cleared.container.querySelector('[aria-label="估值保存理由"]').value,'')}finally{await cleared.close()}
});

test('foreign ordinary checkpoint is preserved and never loaded by the private form',async()=>{
 const namespace='valuation-foreign-test',extra={ordinaryDraftNamespace:namespace},saved=[];
 const a=await mount(async c=>{saved.push(c);throw Error('lost reply')},async()=>false,[thesis],[publicFact],[],extra);
 try{await fill(a.container);await submit(a.container)}finally{await a.close()}
 const key=`nanfeng.ordinary-valuation-pending.v1:${namespace}:${scope.owner}:${scope.catalog}:${scope.entity}`;
 const record=JSON.parse(window.localStorage.getItem(key));record.scope.owner='f'.repeat(32);const bad=JSON.stringify(record);window.localStorage.setItem(key,bad);
 const foreign=await mount(async c=>saved.push(c),async()=>false,[thesis],[publicFact],[],extra),privateForm=await mount(async c=>saved.push(c));
 try{
  assert.match(foreign.container.textContent,/身份不匹配/);assert.equal([...foreign.container.querySelectorAll('button')].find(x=>x.textContent==='保存估值候选').disabled,true);
  assert.equal(privateForm.container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(window.localStorage.getItem(key),bad);assert.equal(saved.length,1);
 }finally{await foreign.close();await privateForm.close();window.localStorage.removeItem(key)}
});


test('private pending candidate persists before dispatch, restores exact inputs without consent, and clears only after verification',async()=>{
 const {PrivateDraftContext}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');
 let revision=0,snapshot=null,saved=null;const ops=[];
 const client={scope:'private-147',valuationRequest:async op=>{ops.push(structuredClone(op));if(op.action==='save_valuation'){assert.equal(op.expected_revision,revision);snapshot=structuredClone(op.snapshot);revision++}return {scope,revision,snapshot:structuredClone(snapshot)}}};
 const props={scope,theses:[thesis],research:[publicFact],currency:'USD',disabled:false,onSave:async candidate=>{assert.deepEqual(snapshot.candidate,candidate);saved=candidate;throw Error('lost reply')},onVerify:async(id,value)=>{assert.equal(id,saved.id);assert.deepEqual(value,saved);return true}};
 const make=async()=>{const container=document.createElement('div');document.body.append(container);const root=createRoot(container);await act(async()=>{root.render(createElement(PrivateDraftContext.Provider,{value:client},createElement(ValuationCandidateForm,props)));await new Promise(r=>setTimeout(r,15))});return{container,close:async()=>{await act(async()=>root.unmount());container.remove()}}};
 const localBefore=window.localStorage.length;let ui=await make();
 try{await fill(ui.container);await submit(ui.container);assert.ok(saved);assert.ok(snapshot);const checkpoint=structuredClone(snapshot);await ui.close();ui=await make();
  assert.equal(ui.container.querySelector('[aria-label="估值保存理由"]').value,checkpoint.input.reason);
  assert.equal(ui.container.querySelector('[aria-label="确认保存估值候选"]').checked,false);
  assert.equal(ui.container.querySelector('[aria-label="估值保存理由"]').disabled,true);
  const verify=[...ui.container.querySelectorAll('button')].find(x=>x.textContent==='核对估值候选保存状态');await act(async()=>verify.click());
  assert.equal(snapshot,null);assert.equal(ui.container.querySelector('[aria-label="估值保存理由"]').value,'');assert.equal(window.localStorage.length,localBefore);
 }finally{await ui.close()}
});

test('private checkpoint request in flight cannot dispatch candidate after unmount or identity replacement',async()=>{
 const {PrivateDraftContext}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');
 let release;let calls=0;const client={scope:'private-inflight',valuationRequest:async op=>{if(op.action==='read_valuation')return{scope,revision:0,snapshot:null};return new Promise(r=>{release=()=>r({scope,revision:1,snapshot:op.snapshot})})}};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 await act(async()=>root.render(createElement(PrivateDraftContext.Provider,{value:client},createElement(ValuationCandidateForm,{scope,theses:[thesis],research:[publicFact],currency:'USD',disabled:false,onSave:async()=>{calls++},onVerify:async()=>false}))));
 try{await fill(container);const consent=container.querySelector('[aria-label="确认保存估值候选"]');await act(async()=>consent.click());const save=[...container.querySelectorAll('button')].find(x=>x.textContent==='保存估值候选');await act(async()=>save.click());assert.ok(release);assert.equal(calls,0);await act(async()=>root.render(null));await act(async()=>release());assert.equal(calls,0);}finally{await act(async()=>root.unmount());container.remove()}
});

test('mapped valuation returns to its original editor after rejecting a company replacement',async()=>{
 const a={catalog:scope.catalog,instrument:scope.entity,symbol:'A',name:'原公司',currency:'USD'},b={...a,instrument:'9'.repeat(32),symbol:'B',name:'另一公司'};
 const reads=[];const request=async operation=>{assert.equal(operation.action,'valuation_view');reads.push(operation.selection.entity);return {valuation_view:{scope,thesis_fingerprints:{[thesis.id]:thesis.reference_fingerprint},research:[{kind:'publication',fact:thesis},publicFact],facts:[],calculations:[],reports:[]}}};
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const render=target=>act(async()=>{root.render(createElement(ValuationPanel,{readonly:false,confirmedLayout:true,securities:[a,b],request,ordinarySecurityTarget:target}));await new Promise(r=>setTimeout(r,20))});
 const click=async name=>{const button=[...container.querySelectorAll('button')].find(e=>e.textContent===name||e.getAttribute('aria-label')===name);assert.ok(button,name);assert.equal(button.disabled,false);await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20))})};
 try{
  await render({...a,revision:1,origin:'directory'});await click('编辑假设');await fill(container);
  await render({...b,revision:2,origin:'directory'});
  const continueButton=[...container.querySelectorAll('button')].find(e=>e.textContent==='继续编辑估值与机会');assert.ok(continueButton.closest('.workspace-form-actions'),'replacement uses shared readable capsule actions');
  await click('继续编辑估值与机会');
  const reason=container.querySelector('[aria-label="估值保存理由"]');assert.equal(reason.value,'新增本人审阅的估值候选');assert.equal(reason.closest('[hidden]'),null,'continue returns to the original visible editor');assert.deepEqual(reads,[a.instrument],'rejected replacement never reads the other company');
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('research navigation selects the exact publication only for untouched valuation input',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 const older={...thesis,id:'a'.repeat(32),version:1,frozen_candidate:{...thesis.frozen_candidate,title:'原正式版本'}};
 const props={scope,theses:[older,thesis],research:[publicFact],currency:'USD',disabled:false,privateDraftEnabled:false,onSave:async()=>{},onVerify:async()=>false};
 const render=async id=>act(async()=>root.render(createElement(ValuationCandidateForm,{...props,requestedThesisId:id})));
 try{
  await render(older.id);assert.equal(container.querySelector('[aria-label="估值正式研究"]').value,older.id);
  await render(thesis.id);assert.equal(container.querySelector('[aria-label="估值正式研究"]').value,thesis.id,'untouched navigation follows exact version, not latest sorting');
  await change(container,'估值保存理由','保留当前输入');await render(older.id);
  assert.equal(container.querySelector('[aria-label="估值正式研究"]').value,thesis.id);assert.equal(container.querySelector('[aria-label="估值保存理由"]').value,'保留当前输入');
  assert.match(container.textContent,/已保留当前估值输入/);
  await render('f'.repeat(32));assert.equal(container.querySelector('[aria-label="估值正式研究"]').value,thesis.id);assert.match(container.textContent,/未在当前估值来源中找到/);
 }finally{await act(async()=>root.unmount());container.remove()}
});
test('research navigation never selects a publication from another private owner',async()=>{
 const wrong={...thesis,frozen_candidate:{...thesis.frozen_candidate,scope:{...scope,owner:'f'.repeat(32)}}};
 const mounted=await mount(async()=>{},undefined,[wrong],[publicFact],[],{requestedThesisId:wrong.id,privateDraftEnabled:false});
 try{assert.equal(mounted.container.querySelector('[aria-label="估值正式研究"]').value,'');assert.match(mounted.container.textContent,/未在当前估值来源中找到/)}finally{await mounted.close()}
});
