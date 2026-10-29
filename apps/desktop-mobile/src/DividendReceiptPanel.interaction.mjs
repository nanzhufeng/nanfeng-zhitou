import assert from 'node:assert/strict';
import {after, test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {DividendReceiptPanel}=await server.ssrLoadModule('/src/DividendReceiptPanel.tsx');
const {CorporateApplicationPanel,corporateApplicationDraftMatches}=await server.ssrLoadModule('/src/CorporateApplicationPanel.tsx');
test('native sorted draft preserves exact source, event, tax and history bindings',()=>{
 const sent={source_id:'archive',event_key:'dividend',account:'account',flat_at_ms:104,history_through_ms:200,history_evidence:'full',withholding_tax:'0.00',reason:'reviewed'};
 const received=Object.fromEntries(Object.entries({...sent,withholding_tax:'0'}).sort(([a],[b])=>a.localeCompare(b)));
 assert.ok(corporateApplicationDraftMatches(sent,received));
 for(const patch of [{account:'other'},{event_key:'other'},{flat_at_ms:105},{history_through_ms:'200'},{history_evidence:'partial'},{withholding_tax:'1'},{withholding_tax:null},{extra:'unrequested'},{reason:'different'}])assert.equal(corporateApplicationDraftMatches(sent,{...received,...patch}),false);
});
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={context:{owner:'owner-a',account:'account-a',currency:'USD'},listing:'listing-a'};
const view={account:'account-a',business_ms:270,as_of_ms:270,issues:[],choices:[{request:{scope,business_ms:270,known_ms:270},entitlement:{application_id:'application-a',currency:'USD',payable_ms:140,gross:'100',tax:'0',net:'100',due:true,cash_booked:false},cash:[{root:'cash-a',amount:'100',currency:'USD',effective_ms:140,source:'synthetic statement'}]}]};
const receipt={request:view.choices[0].request,application_id:'application-a',cash_root:'cash-a',entitlement_fingerprint:'e'.repeat(64),dividend_income_confirmed:true,recorded_ms:270,evidence:'核对分红原件'};
const preview={token:'a'.repeat(64),receipt,prefix:{}};
async function mounted(readonly=false,foreign=false){
 const calls=[];let uncertain=true;
 const request=async o=>{calls.push(o);if(o.action==='accounts')return{accounts:[{id:'account-a',label:'本人美元',currency:'USD'}]};if(o.action==='dividend_receipt_view')return{dividend_receipt_view:view};if(o.action==='dividend_receipt_prepare')return{dividend_receipt_preview:foreign?{...preview,receipt:{...receipt,cash_root:'foreign-cash'}}:preview};if(o.action==='dividend_receipt_finish'){if(uncertain){uncertain=false;throw Error('确认回包未知')}return{dividend_receipt_saved:{token:preview.token,receipt:{...receipt,recorded_ms:271}}}};return{dividend_receipt_saved:{token:preview.token,receipt:{...receipt,recorded_ms:271}}}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(createElement(DividendReceiptPanel,{readonly,request})));
 const click=async text=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);await act(async()=>button.click())};
 const change=async(label,value)=>{const el=host.querySelector(`[aria-label="${label}"]`);await act(async()=>{if(el.tagName==='TEXTAREA')Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(el,value);else if(el.tagName==='INPUT')Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(el,value);else el.value=value;el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})};
 await click('读取本人账户');await change('分红到账账户','account-a');await change('分红权益现金截止','1970-01-01T00:00:00.270');await click('读取已应用分红权益');await change('分红权益','application-a');await change('分红现金事实','cash-a');await change('分红到账核对依据','核对分红原件');
 return{host,calls,click,async close(){await act(async()=>root.unmount());host.remove()}};
}
test('explicit selection, unconfirmed gate, uncertain commit and exact receipt recovery',async()=>{
 const f=await mounted();try{
  await f.click('预览分红到账关联');assert.equal(f.calls.at(-1).draft.cash_root,'cash-a');assert.equal(f.calls.at(-1).draft.evidence,'核对分红原件');assert.equal('entitlement_fingerprint' in f.calls.at(-1).draft,false);
  const button=[...f.host.querySelectorAll('button')].find(b=>b.textContent==='确认关联现有现金');assert.ok(button.disabled);
  await act(async()=>f.host.querySelector('input[type=checkbox]').click());await f.click('确认关联现有现金');assert.match(f.host.textContent,/确认回包未知/);assert.ok(f.host.querySelector('[aria-label="分红到账关联预览"]'));
  await f.click('核对本次到账回执');assert.match(f.host.textContent,/到账关联已保存/);assert.equal(f.calls.at(-1).token,preview.token);assert.ok(button.disabled);
 }finally{await f.close()}
});
test('foreign preview is rejected with draft retained; restored workspace remains readable',async()=>{
 const f=await mounted(false,true);try{await f.click('预览分红到账关联');assert.match(f.host.textContent,/预览与本次选择不一致/);assert.equal(f.host.querySelector('[aria-label="分红到账关联预览"]'),null);assert.equal(f.host.querySelector('[aria-label="分红到账核对依据"]').value,receipt.evidence)}finally{await f.close()}
 const r=await mounted(true);try{assert.ok([...r.host.querySelectorAll('button')].find(b=>b.textContent==='预览分红到账关联').disabled);assert.ok(r.calls.some(c=>c.action==='dividend_receipt_view'));assert.ok(!r.calls.some(c=>c.action==='dividend_receipt_prepare'))}finally{await r.close()}
});
test('archive action requires explicit history and tax, preserves unknown commit and recovers exact application',async()=>{
 const archive={body:{context:{id:'archive-a',listing:'listing-a',currency:'USD'},events:[{event:{event_key:'dividend-a',kind:'cash_dividend',effective_ms:130,payment_ms:140,cash_currency:'USD',terms:{cash_per_unit:'1'}},observation:{},issues:[]}]}};
 const calls=[];let actionPreview;
 const request=async o=>{calls.push(o);if(o.action==='accounts')return{accounts:[{id:'account-a',label:'本人美元',currency:'USD'}]};if(o.action==='corporate_application_prepare'){actionPreview={token:'b'.repeat(64),draft:Object.fromEntries(Object.entries(o.draft).sort(([a],[b])=>a.localeCompare(b))),candidate:{request:{scope},details:{entitlement_ms:130,payable_ms:140,evidence:o.draft.reason},cash_gross:'100',cash_tax:'0',cash_net:'100'}};return{corporate_application_preview:actionPreview}};if(o.action==='corporate_application_finish')throw Error('应用回包未知');return{corporate_application_saved:{token:actionPreview.token,record:{id:'b'.repeat(32),operator:'owner-a',scope,recorded_ms:271,body:{kind:'apply',candidate:actionPreview.candidate}}}}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async text=>{await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent===text).click())};
 const change=async(label,value)=>{const el=host.querySelector(`[aria-label="${label}"]`);await act(async()=>{if(el.tagName==='SELECT')el.value=value;else Object.getOwnPropertyDescriptor(el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})};
 try{
  await act(async()=>root.render(createElement(CorporateApplicationPanel,{archive,readonly:false,request})));
  await click('读取可应用账户');await change('公司行为应用账户','account-a');await change('公司行为应用事件','dividend-a');
  const prepare=[...host.querySelectorAll('button')].find(b=>b.textContent==='预览公司行为应用');assert.ok(prepare.disabled);
  await change('公司行为零仓起点','1970-01-01T00:00:00.104');await change('公司行为历史截止','1970-01-01T00:00:00.200');await change('公司行为历史依据','原件完整历史明确覆盖');await change('公司行为分红税款','0');await change('公司行为条款说明','本人逐项核对');
  await click('预览公司行为应用');assert.equal(calls.at(-1).draft.flat_at_ms,104);assert.equal(calls.at(-1).draft.history_through_ms,200);assert.equal(calls.at(-1).draft.withholding_tax,'0');assert.equal('expected_fingerprint' in calls.at(-1).draft,false);
  const finish=[...host.querySelectorAll('button')].find(b=>b.textContent==='确认应用公司行为');assert.ok(finish.disabled);await act(async()=>host.querySelector('input[type=checkbox]').click());await click('确认应用公司行为');assert.match(host.textContent,/应用回包未知/);assert.ok(host.querySelector('[aria-label="公司行为应用预览"]'));
  await click('核对本次公司行为应用回执');assert.match(host.textContent,/公司行为已应用/);assert.ok(finish.disabled);
 }finally{await act(async()=>root.unmount());host.remove()}
});
