import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {PortfolioReturnsPanel}=await server.ssrLoadModule('/src/PortfolioReturnsPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});

test('reviewing an imported activity cash flow shows its exact archive reference without deciding the return boundary',async()=>{
 const file='a'.repeat(32),hash='b'.repeat(64);
 const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'cash-scope',nav_max_age_ms:1000}};
 const sources={opening:{total:'100',query:{...query,at_ms:1790503190000}},closing:{total:'110',query},flows:[{id:'event-1',account:'account-1',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:`activity-cash:${file}:${hash}:8`}],issues:[],fingerprint:'synthetic-sources'};
 const opened=[];
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:1790503190000,label:'Synthetic cash scope'},onOpenActivityCashSource:target=>opened.push(target),request:async operation=>{assert.equal(operation.action,'portfolio_return_sources');return {portfolio_return_sources:sources};}})));
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取范围收益来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.match(host.textContent,new RegExp(`IBKR 活动报表存取款.*${file}.*原文行 8.*${hash}`,'s'));
  assert.match(host.textContent,/范围判断 待本人分类/);
  assert.doesNotMatch(host.textContent,/范围判断 内部流/);
  const categories=host.querySelector('[aria-label="现金流类别 1"]');
  assert.equal(categories.value,'unknown');
  assert.match(categories.textContent,/范围外入金\/出金/);
  assert.match(categories.textContent,/范围内双边转账/);
  await act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes('打开此原归档行'));assert.ok(button,'a verified source reference should open its exact archived line');button.click();});
  assert.deepEqual(opened,[{fileId:file,rawSha256:hash,sourceLine:8}]);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a source response from the previous scope cannot reopen cash review after the scope changes',async()=>{
 const base={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3'};
 const first={...base,fund_scope:{id:'first-scope',nav_max_age_ms:1000}};
 const second={...base,fund_scope:{id:'second-scope',nav_max_age_ms:1000}};
 let resolveSource;
 const sourcePending=new Promise(resolve=>{resolveSource=resolve});
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const props={readonly:false,revision:0,context:{from_ms:1790503190000,label:'Current scope'},request:async operation=>{assert.equal(operation.action,'portfolio_return_sources');return sourcePending}};
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{...props,query:first})));
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取范围收益来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  await act(async()=>root.render(h(PortfolioReturnsPanel,{...props,query:second})));
  await act(async()=>{resolveSource({portfolio_return_sources:{opening:{total:'100'},closing:{total:'110',query:first},flows:[{id:'old-flow',account:'old-account',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:null}],issues:[],fingerprint:'old-scope'}});await new Promise(resolve=>setTimeout(resolve,0));});
  assert.doesNotMatch(host.textContent,/old-flow|old-account/);
  assert.doesNotMatch(host.textContent,/需审阅 1 笔现金流/);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a preview completed for an old scope is cancelled without offering its freeze action',async()=>{
 const base={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3'};
 const first={...base,fund_scope:{id:'first-scope',nav_max_age_ms:1000}};
 const second={...base,fund_scope:{id:'second-scope',nav_max_age_ms:1000}};
 let resolvePreview;
 const previewPending=new Promise(resolve=>{resolvePreview=resolve});
 const calls=[];
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const props={readonly:false,revision:0,context:{from_ms:1790503190000,label:'Current scope'},request:async operation=>{calls.push(operation);if(operation.action==='portfolio_return_sources')return {portfolio_return_sources:{opening:{total:'100',query:{...first,at_ms:1790503190000}},closing:{total:'100',query:first},flows:[],issues:[],fingerprint:'first-scope'}};if(operation.action==='portfolio_return_prepare')return previewPending;return {}}};
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{...props,query:first})));
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取范围收益来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  await act(async()=>{const input=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('收益审阅说明'));Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'已核对合成范围');input.dispatchEvent(new Event('input',{bubbles:true}));host.querySelector('[aria-label="确认收益口径"]').click();});
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('预览范围收益')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.equal(calls.filter(item=>item.action==='portfolio_return_prepare').length,1);
  await act(async()=>root.render(h(PortfolioReturnsPanel,{...props,query:second})));
  await act(async()=>{resolvePreview({portfolio_return_preview:{id:'stale-preview'}});await new Promise(resolve=>setTimeout(resolve,0));});
  assert.deepEqual(calls.filter(item=>item.action==='portfolio_return_finish'),[{action:'portfolio_return_finish',token:'stale-preview',publish:false,confirmed:false}]);
  assert.doesNotMatch(host.textContent,/确认冻结收益|冻结范围收益/);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a return-source response for another scope cannot be reviewed or previewed',async()=>{
 const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
 const wrong={...query,fund_scope:{...query.fund_scope,id:'other-scope'}};
 const from=1790503190000;
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Chosen scope'},request:async operation=>{
    assert.equal(operation.action,'portfolio_return_sources');
    return {portfolio_return_sources:{opening:{total:'100',query:{...wrong,at_ms:from}},closing:{total:'110',query:wrong},flows:[{id:'wrong-flow',account:'other-account',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:null}],issues:[],fingerprint:'wrong-scope'}};
  }})));
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取范围收益来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.doesNotMatch(host.textContent,/wrong-flow|other-account|需审阅 1 笔现金流/);
  assert.match(host.textContent,/收益来源回执.*范围.*不匹配/);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a preview for another source fingerprint is cancelled before freeze is offered',async()=>{
 const query={currency:'USD',at_ms:1790503201000,known_ms:0,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
 const resolved={...query,known_ms:1790503201000},from=1790503190000,calls=[];
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Chosen scope'},request:async operation=>{
    calls.push(operation);
    if(operation.action==='portfolio_return_sources')return {portfolio_return_sources:{opening:{total:'100',query:{...resolved,at_ms:from}},closing:{total:'100',query:resolved},flows:[],issues:[],fingerprint:'reviewed-sources'}};
    if(operation.action==='portfolio_return_prepare')return {portfolio_return_preview:{id:'wrong-preview',report:{draft:{query:operation.draft.query},sources:{fingerprint:'different-sources'}}}};
    assert.equal(operation.action,'portfolio_return_finish');return {};
  }})));
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取范围收益来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.match(host.textContent,/期初 100，期末 100/,'known_ms=0 may resolve to an actual knowledge cutoff');
  await act(async()=>{const input=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('收益审阅说明'));Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'已核对合成范围');input.dispatchEvent(new Event('input',{bubbles:true}));host.querySelector('[aria-label="确认收益口径"]').click();});
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('预览范围收益')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.deepEqual(calls.filter(item=>item.action==='portfolio_return_finish'),[{action:'portfolio_return_finish',token:'wrong-preview',publish:false,confirmed:false}]);
  assert.match(host.textContent,/收益预览回执与已审阅来源或范围不匹配/);
  assert.doesNotMatch(host.textContent,/确认冻结收益|冻结范围收益/);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('rereading return sources requires fresh human review and clears old valuation points',async()=>{
  const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
  const from=1790503190000,flow={id:'same-flow',account:'account-1',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:null};
  let reads=0;const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const setInput=async(label,value)=>act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new Event('input',{bubbles:true}));});
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  try{
    await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Synthetic period'},request:async operation=>{assert.equal(operation.action,'portfolio_return_sources');reads++;return {portfolio_return_sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:reads===1?'110':'120',query},flows:[flow],issues:[],fingerprint:`sources-${reads}`}};}})));
    await click('读取范围收益来源');
    await act(async()=>{const category=host.querySelector('[aria-label="现金流类别 1"]');category.value='external';category.dispatchEvent(new Event('change',{bubbles:true}));});
    await setInput('流前总值 1','100');
    await setInput('收益审阅说明','已核对第一次来源');
    await act(async()=>{host.querySelector('[aria-label="确认收益口径"]').click();});
    assert.equal(host.querySelector('[aria-label="确认收益口径"]').checked,true);
    await click('读取范围收益来源');
    assert.match(host.textContent,/期末 120/);
    assert.equal(host.querySelector('[aria-label="确认收益口径"]').checked,false);
    assert.equal(host.querySelector('[aria-label="收益审阅说明"]').value,'');
    assert.equal(host.querySelector('[aria-label="现金流类别 1"]').value,'unknown');
    await act(async()=>{const category=host.querySelector('[aria-label="现金流类别 1"]');category.value='external';category.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.equal(host.querySelector('[aria-label="流前总值 1"]').value,'');
    assert.equal([...host.querySelectorAll('button')].find(item=>item.textContent.includes('预览范围收益')).disabled,true);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('a missing source receipt cannot leave the previous human review ready for preview',async()=>{
 const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
 const from=1790503190000,host=document.createElement('div');document.body.append(host);const root=createRoot(host);let reads=0;
 const click=async label=>act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label)).click();await new Promise(resolve=>setTimeout(resolve,0));});
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Synthetic period'},request:async operation=>{assert.equal(operation.action,'portfolio_return_sources');reads++;return reads===1?{portfolio_return_sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:'110',query},flows:[],issues:[],fingerprint:'first-sources'}}:{};}})));
  await click('读取范围收益来源');
  await act(async()=>{const input=host.querySelector('[aria-label="收益审阅说明"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'已审阅旧来源');input.dispatchEvent(new Event('input',{bubbles:true}));host.querySelector('[aria-label="确认收益口径"]').click();});
  assert.equal(host.querySelector('[aria-label="确认收益口径"]').checked,true);
  await click('读取范围收益来源');
  assert.doesNotMatch(host.textContent,/期初 100，期末 110/);
  assert.match(host.textContent,/收益来源未返回有效结果/);
  assert.equal(host.querySelector('[aria-label="确认收益口径"]'),null);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a preview with changed cash classification is cancelled before freeze',async()=>{
 const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
 const from=1790503190000,calls=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async label=>act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label)).click();await new Promise(resolve=>setTimeout(resolve,0));});
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Synthetic period'},request:async operation=>{
   calls.push(operation);
   if(operation.action==='portfolio_return_sources')return {portfolio_return_sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:'110',query},flows:[{id:'flow-1',account:'account-1',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:null}],issues:[],fingerprint:'reviewed-sources'}};
   if(operation.action==='portfolio_return_prepare')return {portfolio_return_preview:{id:'wrong-classification',report:{draft:{...operation.draft,choices:[{id:'flow-1',kind:{kind:'external'},reason:'changed after review'}]},sources:{fingerprint:'reviewed-sources'}}}};
   assert.equal(operation.action,'portfolio_return_finish');return {};
  }})));
  await click('读取范围收益来源');
  await act(async()=>{const input=host.querySelector('[aria-label="收益审阅说明"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'本人审阅');input.dispatchEvent(new Event('input',{bubbles:true}));host.querySelector('[aria-label="确认收益口径"]').click();});
  await click('预览范围收益');
  assert.deepEqual(calls.filter(item=>item.action==='portfolio_return_finish'),[{action:'portfolio_return_finish',token:'wrong-classification',publish:false,confirmed:false}]);
  assert.match(host.textContent,/收益预览回执与已审阅来源或范围不匹配/);
  assert.doesNotMatch(host.textContent,/确认冻结收益|冻结范围收益/);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('the exact reviewed draft accepts a preview with canonical decimal formatting',async()=>{
 const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
 const from=1790503190000,host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async label=>act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label)).click();await new Promise(resolve=>setTimeout(resolve,0));});
 const setInput=async(label,value)=>act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new Event('input',{bubbles:true}));});
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Synthetic period'},request:async operation=>{
   if(operation.action==='portfolio_return_sources')return {portfolio_return_sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:'110',query},flows:[{id:'flow-1',account:'account-1',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:null}],issues:[],fingerprint:'reviewed-sources'}};
   assert.equal(operation.action,'portfolio_return_prepare');
   return {portfolio_return_preview:{id:'exact-preview',report:{draft:{...operation.draft,points:operation.draft.points.map(point=>({...point,before:'100',after:'110'}))},sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:'110',query},flows:[{id:'flow-1',account:'account-1',currency:'USD',amount:'10',converted:'10',at_ms:1790503200000,source:'{}',fixed_external:null,proof:null}],issues:[],fingerprint:'reviewed-sources'},result:{money_pnl:'0',external_total:'10',twr:{status:'not_available'},xirr:{status:{status:'not_available'},algorithm:'strict',day_basis:'ACT/365'},approximate:null,issues:[]}}}};
  }})));
  await click('读取范围收益来源');
  await act(async()=>{const category=host.querySelector('[aria-label="现金流类别 1"]');category.value='external';category.dispatchEvent(new Event('change',{bubbles:true}));});
  await setInput('流前总值 1','100.00');await setInput('流后总值 1','110.0');await setInput('估值来源定位 1','本人估值来源');await setInput('收益审阅说明','本人审阅');
  await act(async()=>host.querySelector('[aria-label="确认收益口径"]').click());
  await click('预览范围收益');
  assert.ok(host.querySelector('[aria-label="确认冻结收益"]'));
  assert.doesNotMatch(host.textContent,/收益预览回执与已审阅来源或范围不匹配/);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('missing or mismatched freeze receipts cannot leave the old preview ready for a second submission',async()=>{
 const query={currency:'USD',at_ms:1790503201000,known_ms:1790503201000,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:'fund_assets_v3',fund_scope:{id:'chosen-scope',nav_max_age_ms:1000}};
 const from=1790503190000;
 for(const [index,response] of [{},{portfolio_return_frozen:{id:'unrelated-freeze',report:{fingerprint:'other'}}}].entries()){
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const calls=[];let preparedReport;
  const click=async label=>act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label)).click();await new Promise(resolve=>setTimeout(resolve,0));});
  try{
   await act(async()=>root.render(h(PortfolioReturnsPanel,{query,readonly:false,revision:0,context:{from_ms:from,label:'Synthetic period'},request:async operation=>{
    calls.push(operation);
    if(operation.action==='portfolio_return_sources')return {portfolio_return_sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:'100',query},flows:[],issues:[],fingerprint:'reviewed-sources'}};
    if(operation.action==='portfolio_return_prepare'){preparedReport={draft:operation.draft,sources:{opening:{total:'100',query:{...query,at_ms:from}},closing:{total:'100',query},flows:[],issues:[],fingerprint:'reviewed-sources'},result:{money_pnl:'0',external_total:'0',twr:{status:'not_available'},xirr:{status:{status:'not_available'},algorithm:'strict',day_basis:'ACT/365'},approximate:null,issues:[]},fingerprint:'review-fingerprint'};return {portfolio_return_preview:{id:'exact-preview',prepared_ms:1790503202000,report:preparedReport}};}
    if(operation.action==='portfolio_return_history_page'){assert.equal(operation.offset,calls.filter(item=>item.action==='portfolio_return_history_page').length===1?0:20);return {portfolio_return_history:index===0?operation.offset===0?Array.from({length:20},(_,n)=>({id:`other-freeze-${n}`,created_ms:1790503202001,report:{...preparedReport,fingerprint:'other'}})):[{id:'matched-freeze',created_ms:1790503202001,report:preparedReport}]:[]}}
    assert.equal(operation.action,'portfolio_return_finish');return response;
   }})));
   await click('读取范围收益来源');
   await act(async()=>{const input=host.querySelector('[aria-label="收益审阅说明"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'本人审阅');input.dispatchEvent(new Event('input',{bubbles:true}));host.querySelector('[aria-label="确认收益口径"]').click();});
   await click('预览范围收益');
   await act(async()=>host.querySelector('[aria-label="确认冻结收益"]').click());
   await click('冻结范围收益');
   assert.equal(calls.filter(item=>item.action==='portfolio_return_finish'&&item.publish).length,1);
   assert.doesNotMatch(host.textContent,/冻结范围收益|已冻结范围、现金流审阅/);
   assert.match(host.textContent,/冻结结果尚不确定/);
   assert.ok([...host.querySelectorAll('button')].some(button=>button.textContent.includes('读取收益冻结历史')));
   assert.equal([...host.querySelectorAll('button')].find(button=>button.textContent.includes('预览范围收益')).disabled,true);
   await click('读取收益冻结历史');
   if(index===0){assert.match(host.textContent,/本页未找到本次精确指纹/);assert.equal([...host.querySelectorAll('button')].find(button=>button.textContent.includes('预览范围收益')).disabled,true);await click('读取更多收益冻结历史');assert.match(host.textContent,/已在当前身份收益历史核对到本次冻结 matched-freeze/);}
   else{assert.match(host.textContent,/不能据此认定未写入/);assert.equal([...host.querySelectorAll('button')].find(button=>button.textContent.includes('预览范围收益')).disabled,true);}
  }finally{await act(async()=>root.unmount());host.remove();}
 }
});
