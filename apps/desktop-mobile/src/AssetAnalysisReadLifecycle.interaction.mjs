import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AssetAnalysisPanel}=await server.ssrLoadModule('/src/AssetAnalysisPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const now=Date.UTC(2026,9,5),report={query:{currency:'USD',at_ms:now,known_ms:now,valuation_policy:'trade_date_v2',market_offset:480,market_max_age:300000,fx_max_age:300000},fingerprint:'scope-a',total:'123.45',status:'complete_estimate',rows:[{account:'a',label:'隔离账户',currency:'USD',cash:'123.45',holdings:null,issues:['missing_quote']}]};
const frozen={id:'frozen-a',created_ms:now,report:{...report,fingerprint:'frozen-report-a'}};
async function fixture(run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const render=async props=>act(async()=>root.render(h(AssetAnalysisPanel,{section:'资产情况',period:'全部',owner:'a',current:report,...props})));try{await run(host,render)}finally{await act(async()=>root.unmount());host.remove()}}
const retry=async host=>{const button=[...host.querySelectorAll('button')].find(e=>e.textContent==='重新读取分析');assert.ok(button,'failed analysis needs a real same-page retry');await act(async()=>button.click())};
test('failed analysis can reread its original frozen sources without leaving the current classification',async()=>{
 let attempts=0;const calls=[];const request=async r=>{calls.push(r);if(r.action==='summary_history'){if(++attempts===1)throw Error('isolated failed read');return {summary_history:[frozen]}}return {portfolio_return_history:[]}};
 await fixture(async(host,render)=>{await render({request});assert.ok(host.querySelector('[role="alert"]'));await retry(host);assert.equal(host.querySelector('[data-reading-source="frozen-a"]')?.textContent.includes('123.45'),true);assert.equal(host.querySelector('[role="alert"]'),null);assert.deepEqual(calls.map(r=>r.action),['summary_history','summary_history','portfolio_return_history_page']);});
});
test('owner change hides old history and rejects its delayed response even when current report is the same object',async()=>{
 let finishOld;const calls=[];let owner='a';const request=async r=>{calls.push(owner+':'+r.action);if(owner==='a')return r.action==='summary_history'?{summary_history:[frozen]}:{portfolio_return_history:[]};if(r.action==='summary_history')return new Promise(resolve=>finishOld=resolve);return {portfolio_return_history:[]}};
 await fixture(async(host,render)=>{await render({request});assert.ok(host.querySelector('[data-reading-source="frozen-a"]'));owner='b';await render({request,owner:'b'});assert.equal(Boolean(host.querySelector('[data-reading-source="frozen-a"]')),false);assert.equal(typeof finishOld,'function');await render({request,owner:'b',current:null});await act(async()=>finishOld({summary_history:[frozen]}));assert.equal(Boolean(host.querySelector('[aria-busy="true"]')),false);assert.equal(Boolean(host.querySelector('[data-reading-source="frozen-a"]')),false);assert.equal(host.textContent.includes('尚未读取分析范围'),true);});
 assert.ok(calls.includes('b:summary_history'));
});
test('pagination failure retains known records and retries the exact unread page',async()=>{
 const calls=[];let fail=true;const first=Array.from({length:20},(_,i)=>({id:'r'+i,created_ms:now,report:{fingerprint:'return-'+i,draft:{query:{from_ms:now-86400000,summary:report.query}},sources:{opening:{...report,query:{...report.query,at_ms:now-86400000}},closing:report},result:{money_pnl:'7.25',twr:{status:'unknown'},xirr:{status:{status:'unknown'}}}}}));
 const request=async r=>{calls.push(r);if(r.action==='summary_history')return {summary_history:[frozen]};if(r.offset===0)return {portfolio_return_history:first};if(fail){fail=false;throw Error('isolated next page failure')}return {portfolio_return_history:[]}};
 await fixture(async(host,render)=>{await render({request});
  // The existing page control belongs to the return classification.
  await render({request,section:'收益情况'});const readMore=[...host.querySelectorAll('button')].find(e=>e.textContent==='读取更多冻结收益');assert.ok(readMore);await act(async()=>readMore.click());assert.equal(host.querySelectorAll('[data-reading-kind="return"]').length,20);assert.ok(host.querySelector('[role="alert"]'));await retry(host);assert.deepEqual(calls.filter(r=>r.action==='portfolio_return_history_page').map(r=>r.offset),[0,20,20]);assert.equal(Boolean(host.querySelector('[role="alert"]')),false);
 });
});
