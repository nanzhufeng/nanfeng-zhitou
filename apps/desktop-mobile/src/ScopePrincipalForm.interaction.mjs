import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ScopePrincipalForm}=await server.ssrLoadModule('/src/ScopePrincipalForm.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const history={start_date:'2026-01-02',through_date:'2026-01-06',opening:'1100',flows:[]};
const record=(id='old')=>({id,owner:'owner',scope:{id:'scope'},currency:'CNY',history,evidence:'opening cash and fund',recorded_ms:1767744000000});
async function mount(read){const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let saved=0;
 await act(async()=>root.render(h(ScopePrincipalForm,{scopeId:'scope',request:read,onSaved:()=>saved++})));
 const click=async text=>act(async()=>{const e=[...node.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,`missing ${text}`);e.click()});
 return {node,click,saved:()=>saved,close:async()=>{await act(async()=>root.unmount());node.remove()}};
}
test('principal history reopens confirmed sources and changing currency invalidates confirmation',async()=>{
 const app=await mount(async op=>({account_principal_history:{scope_id:op.scope_id,currency:op.currency,records:[record()]}}));
 try{await app.click('读取本金历史');assert.match(app.node.textContent,/opening cash and fund/);await app.click('以此记录填写');
  assert.equal(app.node.querySelector('[aria-label="起点本金"]').value,'1100');
  await act(async()=>app.node.querySelector('[aria-label="确认本金范围与日期"]').click());
  await act(async()=>{const e=app.node.querySelector('[aria-label="本金币种"]');e.value='USD';e.dispatchEvent(new Event('change',{bubbles:true}))});
  assert.equal(app.node.querySelector('[aria-label="确认本金范围与日期"]').checked,false);assert.ok(!app.node.textContent.includes('opening cash and fund'));assert.equal(app.saved(),0);
  await act(async()=>{const e=app.node.querySelector('[aria-label="本金币种"]');e.value='CNY';e.dispatchEvent(new Event('change',{bubbles:true}))});assert.equal(app.node.querySelector('[aria-label="起点本金"]').value,'1100');
 }finally{await app.close()}
});
test('lost save reply locks edits and recovers the exact original record without a second write',async()=>{
 let stored=null,writes=0;
 const app=await mount(async op=>{if(op.action==='account_principal_history')return {account_principal_history:{scope_id:op.scope_id,currency:op.currency,records:stored?[stored,record()]:[record()]}};
  writes++;stored={...record(op.id),history:op.history,evidence:op.evidence,currency:op.currency};throw Error('reply lost');});
 try{await app.click('读取本金历史');await app.click('以此记录填写');await act(async()=>app.node.querySelector('[aria-label="确认本金范围与日期"]').click());await app.click('确认本金来源');
  assert.equal(app.saved(),0);assert.equal(writes,1);assert.equal(app.node.querySelector('fieldset').disabled,true);
  await app.click('核对本次本金记录');assert.equal(writes,1);assert.equal(app.saved(),1);assert.equal(app.node.querySelector('[aria-label="起点本金"]'),null);
 }finally{await app.close()}
});
test('a matching id with a different principal never clears the draft or accepts the receipt',async()=>{
 let stored=null;
 const app=await mount(async op=>{if(op.action==='account_principal_history')return {account_principal_history:{scope_id:'scope',currency:'CNY',records:stored?[stored]:[record()]}};
  stored={...record(op.id),history:{...op.history,opening:'900'},evidence:op.evidence};return {account_principal_record:stored};});
 try{await app.click('读取本金历史');await app.click('以此记录填写');await act(async()=>app.node.querySelector('[aria-label="确认本金范围与日期"]').click());await app.click('确认本金来源');await app.click('核对本次本金记录');
  assert.equal(app.saved(),0);assert.equal(app.node.querySelector('[aria-label="起点本金"]').value,'1100');assert.equal(app.node.querySelector('fieldset').disabled,true);assert.match(app.node.textContent,/内容不一致/);
 }finally{await app.close()}
});

test('canonical decimal receipts are accepted without changing the entered financial meaning',async()=>{
 const app=await mount(async op=>op.action==='account_principal_history'?{account_principal_history:{scope_id:'scope',currency:'CNY',records:[{...record(),history:{...history,opening:'1100.00'}}]}}:{account_principal_record:{...record(op.id),history:{...op.history,opening:'1100'},evidence:op.evidence}});
 try{await app.click('读取本金历史');await app.click('以此记录填写');await act(async()=>app.node.querySelector('[aria-label="确认本金范围与日期"]').click());await app.click('确认本金来源');assert.equal(app.saved(),1)}finally{await app.close()}
});

test('a verified missing receipt preserves the confirmation id for the explicit retry',async()=>{
 let first=null,writes=[];
 const app=await mount(async op=>{if(op.action==='account_principal_history')return {account_principal_history:{scope_id:'scope',currency:'CNY',records:first?[]:[record()]}};writes.push(op);if(!first){first=op;throw Error('before commit failure')}return {account_principal_record:{...record(op.id),currency:op.currency,history:op.history,evidence:op.evidence}}});
 try{await app.click('读取本金历史');await app.click('以此记录填写');await act(async()=>app.node.querySelector('[aria-label="确认本金范围与日期"]').click());await app.click('确认本金来源');await app.click('核对本次本金记录');assert.equal(app.saved(),0);assert.equal(app.node.querySelector('[aria-label="起点本金"]').value,'1100');await act(async()=>app.node.querySelector('[aria-label="确认本金范围与日期"]').click());await app.click('确认本金来源');assert.equal(app.saved(),1);assert.equal(writes[0].id,writes[1].id)}finally{await app.close()}
});

test('scope selection stays on the original account while principal edits are unsaved',async()=>{
 const {FundPortfolioScopePanel}=await server.ssrLoadModule('/src/FundPortfolioScopePanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let selected=[];
 const scope={id:'scope',label:'基金与现金',owner:'owner',cash_accounts:[],groups:[],reason:'confirmed',confirmed_ms:1};
 try{await act(async()=>root.render(h(FundPortfolioScopePanel,{readonly:false,scopeId:'scope',onSelect:id=>selected.push(id),initialInventory:{cash:[],groups:[],scopes:[scope,{...scope,id:'other',label:'其他范围'}]},request:async()=>({account_principal_history:{scope_id:'scope',currency:'CNY',records:[record()]}})})));
 await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='读取本金历史').click());await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='以此记录填写').click());
 assert.equal(node.querySelector('[aria-label="已确认统计范围"]').disabled,true);assert.match(node.textContent,/本金草稿尚未确认/);assert.deepEqual(selected,[]);
 await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='清空本金草稿').click());assert.equal(node.querySelector('[aria-label="已确认统计范围"]').disabled,false);
 }finally{await act(async()=>root.unmount());node.remove()}
});
