import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-account-cash-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundAccountCash}=await server.ssrLoadModule('/src/FundAccountCash.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const nested of [false,true])test(`actual account cash ${nested?'nested':'outer'} history rejection keeps source draft and known history`,async()=>{
 const a=actual.find(a=>a.nested===nested),p=a.normalPreview.fund_account_cash_preview,d=p.draft,error=a.errors[1];let reads=0;const calls=[];
 assert.doesNotMatch(a.errors[0],/synthetic-private|C:\/private|token-account/);
 const request=async o=>{calls.push(o);switch(o.action){
  case 'accounts':assert.deepEqual(o,{action:'accounts'});return a.normalAccounts;
  case 'fund_originals':assert.deepEqual(o,{action:'fund_originals',profile_id:d.profile_id,offset:0});return a.normalOriginals;
  case 'fund_original_candidate':assert.deepEqual(o,{action:'fund_original_candidate',profile_id:d.profile_id,original_id:d.original_id});return a.normalOriginal;
  case 'fund_account_cash_prepare':assert.deepEqual(o,{action:'fund_account_cash_prepare',draft:d});return a.normalPreview;
  case 'fund_account_cash_page':assert.deepEqual(o,a.requests[1]);if(++reads>1)throw error;return a.normalPage;
  default:throw Error('unexpected '+o.action);
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async text=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>b.click());};
 const change=async(label,value)=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));});};
 try{
  await act(async()=>root.render(createElement(FundAccountCash,{profile:{id:d.profile_id,account_reference:d.account_reference,enabled:true},readonly:false,disabled:false,request,onDirtyChange:()=>{},onLockedChange:()=>{}})));
  await click('读取现金账户与原件');await change('对应现金账户',d.cash_account);await change('现金来源原件',d.original_id);
  await click('读取账户现金来源历史');const known=host.querySelector('[aria-label="现金来源历史"]').textContent;
  const cutoff=new Date(Number(d.cutoff_ms)).toISOString().slice(0,-1);
  for(const [label,value] of [['来源已结算现金',d.amount],['现金业务截止（UTC）',cutoff],['现金原文定位',d.locator],['现金账户对应理由',d.mapping_reason]])await change(label,value);
  await click('预览账户现金来源');const preview=host.querySelector('[aria-label="现金来源确认预览"]').textContent;
  for(let i=0;i<2;i++){
   await click('读取账户现金来源历史');assert.ok(host.textContent.includes(error));assert.doesNotMatch(host.textContent,/synthetic-private|C:\/private|token-account/);
   assert.equal(host.querySelector('[aria-label="现金来源历史"]').textContent,known);assert.equal(host.querySelector('[aria-label="现金来源确认预览"]').textContent,preview);
   assert.equal(host.querySelector('[aria-label="来源已结算现金"]').value,d.amount);assert.equal(host.querySelector('[aria-label="现金账户对应理由"]').value,d.mapping_reason);
   assert.equal(host.querySelector('[aria-label="现金原文定位"]').value,d.locator);assert.equal(host.querySelector('[aria-label="现金业务截止（UTC）"]').value,cutoff);
   assert.equal(host.querySelector('[aria-label="现金来源原件"]').value,d.original_id);assert.equal(host.querySelector('[aria-label="对应现金账户"]').value,d.cash_account);
  }
  assert.equal(reads,3);assert.equal(calls.filter(o=>o.action==='fund_account_cash_prepare').length,1);assert.equal(calls.filter(o=>o.action.includes('confirm')||o.action==='fund_account_cash_by_id').length,0);
 }finally{await act(async()=>root.unmount());host.remove();}
});
