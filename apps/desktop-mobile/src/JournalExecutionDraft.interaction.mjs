import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
const {JournalDraftContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

for(const mode of ['normal','wrong-history','lost-response','known-id-missing'])test(`execution link ${mode}: exact history clears only its draft and uncertain writes stay locked`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const decision={id:'decision',root:'decision',version:1,created_ms:100,author:'human',draft:{account:'account',body:{title:'合成卖出决定',stage:'decision',action:'sell',currency:'USD',validation_ms:200,confidence:50}},sources:{financial:{query:{at_ms:100,known_ms:100,market_offset:0,market_max_age:86400000,fx_max_age:86400000},rows:[]},listing:{venue:'XNAS',currency:'USD',revision:1,timezone:'America/New_York'},position:null,trades:[],research:[],valuations:[],fingerprint:'fixture'}};
 const choice={trade:{id:'trade',side:'sell',quantity:'1',execution_price:'100',currency:'USD',fee:'0',tax:'0',trade_ms:100},proof:'fixture'};
 let dirty=false,uncertain=false,reads=0,writes=0,preview,saved,wrong=mode==='wrong-history',missing=mode==='known-id-missing';
 const view=()=>({decisions:[decision],links:saved&&!missing?[{saved:wrong?{...saved,preview:{...saved.preview,draft:{...saved.preview.draft,reason:'同ID错误理由'}}}:saved,withdrawn:false,trades:[{source:choice,financially_active:true}],original:null,current:null,issues:[]}]:[],summaries:[],coverage:[]});
 const request=async o=>{
  if(o.action==='typed_decision_view'){reads++;return {accounts:[],typed_decision_view:view()}}
  if(o.action==='execution_link_choices')return {accounts:[],execution_link_choices:[choice]};
  if(o.action==='execution_link_prepare'){preview={token:'link-token',prepared_ms:100,draft:o.draft,sources:[choice]};return {accounts:[],execution_link_preview:preview}}
  if(o.action==='execution_link_finish'&&o.publish){writes++;saved={id:'link',created_ms:101,preview};if(mode==='lost-response')throw Error('合成提交后丢回包');return {accounts:[],execution_link_saved:saved,typed_decision_view:view()}}
  throw Error(o.action);
 };
 const click=label=>act(async()=>{const b=[...c.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);b.click()});
 const text=(label,value)=>act(async()=>{const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))});
 try{
  await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(_id,state)=>{dirty=state?.dirty??false;uncertain=state?.uncertain??false}},h(TypedDecisionPanel,{readonly:false,securities:[],request}))));
  await click('读取决定与执行关联');assert.equal(dirty,false);
  await click('读取可关联规范成交');
  await act(async()=>{c.querySelector('[aria-label="选择规范成交 trade"]').click();c.querySelector('[aria-label="确认事后成交关联"]').click()});
  await text('规范成交关联理由','本人核对的合成关联');
  // A separate decision draft must survive link saving/reconciliation.
  await text('决定标题','另一份未提交决定');
  assert.equal(dirty,true);await click('预览规范成交关联');
  await act(async()=>c.querySelector('[aria-label="确认规范成交关联"]').click());
  const before=reads;await click('确认保存成交关联');
  if(mode!=='normal'){
   assert.equal(dirty,true);assert.equal(uncertain,true);assert.equal(writes,1);
   const reason=c.querySelector('[aria-label="规范成交关联理由"]');assert.equal(reason.value,'本人核对的合成关联');assert.equal(reason.closest('fieldset').disabled,true);
   await click('读取决定与执行关联');assert.equal(uncertain,true,'ordinary history reads do not bypass reconciliation');
   if(missing){
    await click('核对成交关联保存状态');
    assert.equal(uncertain,true,'a known saved ID absent from a current history must remain locked');
    assert.equal(c.querySelector('[aria-label="规范成交关联理由"]').value,'本人核对的合成关联');
    assert.equal(writes,1);missing=false;
   }
   if(wrong){await click('核对成交关联保存状态');assert.equal(uncertain,true,'same ID with wrong contents stays locked');wrong=false}
   await click('核对成交关联保存状态');
  }
  assert.equal(writes,1);assert.equal(uncertain,false);assert.equal(dirty,true,'the unrelated decision draft remains registered');
  assert.equal(c.querySelector('[aria-label="决定标题"]').value,'另一份未提交决定');
  await text('决定标题','');
  assert.equal(dirty,false,'saved execution reason must not leave a phantom unsaved journal draft');
  assert.ok(reads>before,'successful save clears only after independent original history');
  assert.ok(c.querySelector('[aria-label="执行关联 link"]'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
