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
const {ActivityCashImport}=await server.ssrLoadModule('/src/ActivityCashImport.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});

test('missing receipt and mismatched cancellation never unlock an uncertain cash candidate',async()=>{
 const file={id:'guard-file',raw_sha256:'guard-hash',activity_source_account:'U_SYN',document:{activity_cash_flows:[{line:8,currency:'USD',settlement_date:'2026-09-27',description:'deposit',amount:'10'}]}};
 const account={id:'a',label:'隔离USD',currency:'USD'};
 const preview={token:'guard-token',file_id:file.id,raw_sha256:file.raw_sha256,source_line:8,source_account:'U_SYN',source_report_date:'20260927',account:'a',currency:'USD',settlement_date:'2026-09-27',description:'deposit',amount:'10',effective_ms:1790503200000,offset_minutes:0,mapping_evidence:'reviewed',before_cash:'100',projected_cash:'110',possible_duplicate_events:[]};
 let receiptResponse={},cancelResponse={activity_cash_import_cancelled:'other-token'},draft;
 const operations=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const request=async operation=>{operations.push(operation);switch(operation.action){case 'activity_cash_mapping':return {activity_cash_mapping:{source_account:'U_SYN',currency:'USD',account:'a'}};case 'activity_cash_import_preview':return {activity_cash_import_preview:preview};case 'activity_cash_import_confirm':throw Error('lost response');case 'activity_cash_import_receipt':return receiptResponse;case 'activity_cash_import_cancel':return cancelResponse;default:throw Error(operation.action);}};
 const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(button,label);button.click();await new Promise(r=>setTimeout(r,0));});
 const input=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new Event('input',{bubbles:true}));});
 try{
  await act(async()=>root.render(h(ActivityCashImport,{file,accounts:[account],initialLine:8,revision:0,request,onDraftStateChange:s=>{draft=s;}})));
  await input('存取款来源当地时点','2026-09-27T10:00');await input('存取款 UTC 偏移','0');await input('存取款映射依据','reviewed');await click('生成存取款预览');
  await act(async()=>host.querySelector('[aria-label="确认存取款来源与现金变化"]').click());await click('确认单笔现金入账');await click('读取原文行入账回执');
  assert.equal(draft.uncertain,true,'missing field is not an explicit no-receipt result');
  assert.ok(host.querySelector('[aria-label="存取款确认预览"]'),'retain the original candidate for exact recovery');
  assert.equal(host.querySelector('[aria-label="存取款来源行"]').disabled,true);
  for(const invalid of [false,0,"",{event_id:preview.token,file_id:file.id,raw_sha256:file.raw_sha256,source_line:8,source_account:'U_SYN',account:'a',currency:'USD',settlement_date:preview.settlement_date,amount:'999',effective_ms:preview.effective_ms,offset_minutes:0,mapping_evidence:'reviewed',distinct_reason:'',recorded_ms:1790503200100,reversed:false}]){
   receiptResponse={activity_cash_import_receipt:invalid};await click('读取原文行入账回执');assert.equal(draft.uncertain,true,'only explicit null or the exact pending receipt resolves an unknown write');
  }
  receiptResponse={activity_cash_import_receipt:null};await click('读取原文行入账回执');assert.equal(draft.uncertain,false);
  await click('生成存取款预览');await click('取消存取款预览');
  assert.ok(host.querySelector('[aria-label="存取款确认预览"]'),'wrong cancellation acknowledgement must retain the candidate');
  cancelResponse={activity_cash_import_cancelled:preview.token};await click('取消存取款预览');assert.equal(host.querySelector('[aria-label="存取款确认预览"]'),null);
  assert.equal(operations.filter(o=>o.action==='activity_cash_import_confirm').length,1);
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('confirmed Flex owner preselects the exact activity cash account without creating a draft',async()=>{
 const file={id:'activity-from-flex',name:'activity.csv',raw_sha256:'synthetic-hash',parser:'ibkr-activity-statement-csv-v5',activity_source_account:'U_SYN',groups:[],document:{activity_cash_flows:[{line:8,currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10'}]}};
 const accounts=[{id:'a',label:'已确认账户',currency:'USD'},{id:'b',label:'另一账户',currency:'USD'}];
 const preview={token:'token-8',file_id:file.id,raw_sha256:file.raw_sha256,source_line:8,source_account:'U_SYN',source_report_date:'20260927',account:'a',currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10',effective_ms:1790503200000,offset_minutes:0,mapping_evidence:'same broker owner',before_cash:'100',projected_cash:'110',possible_duplicate_events:[]};
 const calls=[],drafts=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(ActivityCashImport,{file,accounts,revision:0,initialLine:8,onDraftStateChange:state=>{drafts.push(state)},request:async operation=>{
   calls.push(operation);
   if(operation.action==='activity_cash_mapping')return {activity_cash_mapping:{source_account:'U_SYN',currency:'USD',account:'a'}};
   if(operation.action==='activity_cash_import_preview')return {activity_cash_import_preview:preview};
   throw Error(`unexpected ${operation.action}`);
  }})));
  assert.deepEqual(calls,[{action:'activity_cash_mapping',source_account:'U_SYN',currency:'USD'}]);
  assert.equal(host.querySelector('[aria-label="存取款本地账户"]').value,'a');
  assert.match(host.textContent,/已由同源成交或现金确认归属本地账户 已确认账户/);
  assert.equal(drafts.at(-1)?.dirty,false);
  const input=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new Event('input',{bubbles:true}));});
  await input('存取款来源当地时点','2026-09-27T10:00');await input('存取款 UTC 偏移','0');await input('存取款映射依据','same broker owner');
  await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('生成存取款预览')).click();await new Promise(resolve=>setTimeout(resolve,0));});
  assert.deepEqual(calls.at(-1),{action:'activity_cash_import_preview',file_id:file.id,source_line:8,account:'a',effective_ms:1790503200000,offset_minutes:0,mapping_evidence:'same broker owner'});
  assert.ok(host.querySelector('[aria-label="存取款确认预览"]'));
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('exact archived deposit requires reviewed preview, explicit confirmation, and receipt recovery after lost response',async()=>{
 const file={id:'file-1',name:'activity.csv',raw_sha256:'synthetic-hash',parser:'ibkr-activity-statement-csv-v5',groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[],activity_cash_flows:[{line:8,currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10'}]}};
 const account={id:'account-1',label:'Synthetic USD',currency:'USD'};
 const requests=[];
 const preview={token:'token-1',file_id:file.id,raw_sha256:file.raw_sha256,source_line:8,source_account:'U_SYN',source_report_date:'20260927',account:account.id,currency:'USD',settlement_date:'2026-09-27',description:'Synthetic deposit',amount:'10',effective_ms:1790503200000,offset_minutes:0,mapping_evidence:'synthetic mapping',before_cash:'100',projected_cash:'110',possible_duplicate_events:[]};
 const receipt={event_id:preview.token,file_id:file.id,raw_sha256:file.raw_sha256,source_line:8,source_account:'U_SYN',account:account.id,currency:'USD',settlement_date:'2026-09-27',amount:'10',effective_ms:preview.effective_ms,offset_minutes:0,mapping_evidence:'synthetic mapping',distinct_reason:'',recorded_ms:1790503200100,reversed:false};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 let draftState;
 const onDraftStateChange=state=>{draftState=state;};
 const request=async operation=>{requests.push(operation);if(operation.action==='activity_cash_import_preview')return {activity_cash_import_preview:preview};if(operation.action==='activity_cash_import_confirm')throw new Error('synthetic lost response');if(operation.action==='activity_cash_import_receipt')return {activity_cash_import_receipt:receipt};throw new Error(`unexpected ${operation.action}`);};
 try{
  await act(async()=>root.render(h(ActivityCashImport,{file,accounts:[account],revision:0,request,onDraftStateChange})));
  const select=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));});
  const input=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new Event('input',{bubbles:true}));});
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  await select('存取款来源行','8');await select('存取款本地账户',account.id);
  await input('存取款来源当地时点','2026-09-27T10:00');await input('存取款 UTC 偏移','0');await input('存取款映射依据','synthetic mapping');
  await click('生成存取款预览');
  assert.deepEqual(requests[0],{action:'activity_cash_import_preview',file_id:file.id,source_line:8,account:account.id,effective_ms:1790503200000,offset_minutes:0,mapping_evidence:'synthetic mapping'});
  assert.match(host.textContent,/来源账户 U_SYN.*100.*110/s);
  assert.equal([...host.querySelectorAll('button')].find(item=>item.textContent.includes('确认单笔现金入账')).disabled,true);
  await act(async()=>{host.querySelector('[aria-label="确认存取款来源与现金变化"]').click();});
  await click('确认单笔现金入账');
  assert.deepEqual(requests[1],{action:'activity_cash_import_confirm',token:preview.token,distinct_reason:''});
  assert.match(host.textContent,/确认结果不确定.*读取原回执/);
  assert.equal(draftState.dirty,true,'an uncertain write must continue to block exit until the original receipt is checked');
  assert.equal([...host.querySelectorAll('button')].find(item=>item.textContent.includes('确认单笔现金入账'))?.disabled??true,true);
  assert.equal(host.querySelector('[aria-label="存取款来源行"]').disabled,true,'uncertain write must freeze source edits');
  await act(async()=>root.render(h(ActivityCashImport,{file,accounts:[account],revision:1,request,onDraftStateChange})));
  assert.match(host.textContent,/确认结果不确定.*读取原回执/,'a ledger refresh must not clear uncertain confirmation');
  await click('读取原文行入账回执');
  assert.deepEqual(requests[2],{action:'activity_cash_import_receipt',file_id:file.id,source_line:8});
  assert.match(host.textContent,/原回执.*token-1.*已追加/s);
  assert.equal(draftState.dirty,false,'a confirmed and recovered cash event must not block normal app exit as an unsaved draft');
  assert.equal(requests.filter(item=>item.action==='activity_cash_import_confirm').length,1,'lost response must not auto-resubmit');
  await act(async()=>root.render(h(ActivityCashImport,{file,accounts:[account],revision:2,request:async()=>{throw new Error('receipt must survive ledger refresh');},onDraftStateChange})));
  assert.match(host.textContent,/原回执.*token-1.*已追加/s,'a later ledger refresh must not erase a persisted receipt');
  await input('存取款映射依据','new unconfirmed mapping');
  assert.equal(draftState.dirty,true,'editing after recovery starts a new unsaved draft');
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('confirmed broker cash can be source-owned reversed only after preview and exact receipt reread',async()=>{
 const file={id:'file-correction',name:'activity.csv',raw_sha256:'synthetic-hash',parser:'ibkr-activity-statement-csv-v5',groups:[],document:{activity_cash_flows:[{line:8,currency:'USD',settlement_date:'2026-09-02',description:'Synthetic deposit',amount:'10'}]}};
 const account={id:'account-1',label:'Synthetic USD',currency:'USD'};
 const original={event_id:'import-1',file_id:file.id,raw_sha256:file.raw_sha256,source_line:8,source_account:'U_SYN',account:account.id,currency:'USD',settlement_date:'2026-09-02',amount:'10',effective_ms:1788350400000,offset_minutes:0,mapping_evidence:'original mapping',distinct_reason:'',recorded_ms:1788350400100,reversed:false};
 const operations=[];let reversed=false,draftState;
 const request=async operation=>{
  operations.push(operation);
  if(operation.action==='activity_cash_import_receipt')return {activity_cash_import_receipt:{...original,reversed,reversal:reversed?{event_id:'reversal-1',reason:'wrong source account mapping',recorded_ms:1788350400200}:null}};
  if(operation.action==='preview')return {preview:{token:'reversal-1',input:operation.input,result:{account,view:{cash:'100'}}}};
  if(operation.action==='confirm'){assert.equal(operation.token,'reversal-1');reversed=true;return {snapshot:{account,view:{cash:'100'}},already_confirmed:false};}
  throw new Error(`unexpected ${operation.action}`);
 };
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(ActivityCashImport,{file,accounts:[account],revision:0,request,onDraftStateChange:state=>{draftState=state;}})));
  const select=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));});
  const input=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new Event('input',{bubbles:true}));});
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  await select('存取款来源行','8');
  await click('读取原文行入账回执');
  assert.match(host.textContent,/原回执 import-1.*已追加 10 USD/s);
  assert.equal(host.querySelector('[aria-label="活动现金冲销预览"]'),null);
  await input('活动现金冲销理由','wrong source account mapping');
  assert.equal(draftState.dirty,true);
  await click('预览导入现金冲销');
  assert.deepEqual(operations.at(-1),{action:'preview',input:{kind:'reverse_activity_cash',account:account.id,file_id:file.id,source_line:8,target:'import-1',evidence:'wrong source account mapping'}});
  assert.match(host.querySelector('[aria-label="活动现金冲销预览"]').textContent,/冲销后的现金 100 USD/);
  assert.equal(reversed,false,'preview is not a write');
  await act(async()=>{host.querySelector('[aria-label="确认活动现金冲销"]').click();});
  await click('确认冲销导入现金');
  assert.equal(reversed,true);
  assert.deepEqual(operations.slice(-2),[{action:'confirm',token:'reversal-1'},{action:'activity_cash_import_receipt',file_id:file.id,source_line:8}]);
  assert.match(host.textContent,/原回执 import-1.*已冲销，原记录保留/s);
  assert.match(host.textContent,/冲销事件 reversal-1.*wrong source account mapping.*2026-09-02T12:00:00.200Z/s,'the original receipt exposes immutable correction provenance');
  assert.equal(draftState.dirty,false,'confirmed correction is not an unsaved draft');
  assert.equal([...host.querySelectorAll('button')].find(item=>item.textContent.includes('生成存取款预览')).disabled,true,'the corrected source line cannot silently be imported again');
 }finally{await act(async()=>root.unmount());host.remove();}
});
