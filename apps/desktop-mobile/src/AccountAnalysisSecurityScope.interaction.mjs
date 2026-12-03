import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Transport-only UI fixtures. No financial calculations or database writes.
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {LedgerAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const accounts=[{id:'SEC_A',label:'人民币账户'},{id:'SEC_B',label:'美元账户'}];
const summary={fingerprint:'selected-formal-security-source',query:{at_ms:Date.UTC(2026,0,5),currency:'CNY'},rows:accounts.map(a=>({account:a.id,label:a.label}))};
const row=account=>({account,conid:'security-1',symbol:'SEC1',name:'所属证券',currency:'USD',category:'STK',closed:true,profit:'2',realized:'2',unrealized_change:'0',dividends:'0',fees:'0',taxes:'0',value:'0',quantity:'0',rate:null,issues:[],records:[]});
const report=rows=>({version:'ledger-security-analysis-v1',accounts:accounts.map(a=>a.id),rows,history:[],issues:[],benchmarks:[],from_date:'2026-01-03',to_date:'2026-01-05'});
async function fixture(value){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();let reply=value;
 cache.set('analysis:ledger:formal-scope:SEC_A:SEC_B:reading',{tab:'个股盈亏',period:'全部',from:'',to:'',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:[]});
 const request=async op=>{assert.equal(op.action,'ledger_security_account_analysis');assert.deepEqual(op.accounts,['SEC_A','SEC_B']);return {ledger_security_account_analysis:reply}};
 await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(LedgerAccountAnalysis,{scope:'formal-scope',initialTab:'个股盈亏',account:'SEC_A:SEC_B',accounts,ledgerSummary:summary,request,masked:false,onBack:()=>{}}))));
 return {node,async recover(next){reply=next;await act(async()=>node.querySelector('[role="alert"] button').click())},async close(){await act(async()=>root.unmount());node.remove()}};
}
for(const [label,account] of [['foreign','OTHER_ACCOUNT'],['missing','']]){
 test(`formal securities reject a ${label} row despite matching response accounts and recover on explicit retry`,async()=>{
  const f=await fixture(report([row(account)]));
  try{
   assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,0,'unowned security must not appear in results or detail');
   assert.match(f.node.querySelector('[role="alert"]').textContent,/账户分析读取失败/);
   assert.equal(f.node.querySelector('[aria-label="分享账户分析"]').disabled,true);
   await f.recover(report([row('SEC_B')]));
   assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,1);
   assert.equal(f.node.querySelectorAll('[role="alert"]').length,0);
  }finally{await f.close()}
 });
}
test('formal securities retain legitimate rows from either selected account',async()=>{
 const f=await fixture(report([row('SEC_A'),{...row('SEC_B'),conid:'security-2'}]));
 try{assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,2);assert.equal(f.node.querySelectorAll('[role="alert"]').length,0)}finally{await f.close()}
});
test('a legitimately empty formal securities result remains valid',async()=>{
 const f=await fixture(report([]));
 try{assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,0);assert.equal(f.node.querySelectorAll('[role="alert"]').length,0)}finally{await f.close()}
});
