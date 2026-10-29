import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FileFlow}=await server.ssrLoadModule('/src/FileFlow.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const suffix of ['', '-v2'])test(`current manual financial Native${suffix}: exact FileFlow source and committed receipt retain missing OCR and human evidence`,async()=>{
 const s=JSON.parse(await readFile(`${process.env.NANFENG_ARCHIVE_TABLE_FINANCIAL_OUTPUT_DIR}/g11-table-manual-financial${suffix}-snapshot.json`,'utf8'));
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 try{
  const request=async operation=>{calls.push(operation);assert.equal(operation.action,'file_receipt');assert.equal(operation.file_id,s.file.id);return {file_receipt:s.receipt,cash_reports:[]}};
  await act(async()=>root.render(createElement(FileFlow,{accounts:[s.snapshot.account],securities:[s.security],files:[s.file],request})));
  const select=host.querySelector('[aria-label="已保存来源"]');
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(select,s.file.id);select.dispatchEvent(new Event('change',{bubbles:true}))});
  const section=host.querySelector('[aria-label="归档表行字段来源"]');assert.ok(section);
  assert.ok(section.textContent.includes(s.original.document_sha256));
  assert.ok(section.textContent.includes(s.file.archive_table_confirmation.confirmed_by));
  assert.ok(section.textContent.includes(new Date(s.file.archive_table_confirmation.confirmed_ms).toISOString()));
  assert.ok(section.textContent.includes(s.file.archive_table.template.source_id));
  assert.ok(section.textContent.includes(s.file.archive_table.template.version));
  const missing=s.file.archive_table.rows[0].cells[12],manual=missing.manual_evidence;
  assert.equal(missing.raw,'');assert.equal(missing.byte_start,null);assert.equal(missing.byte_end,null);assert.deepEqual(missing.regions,[]);
  const cell=[...section.querySelectorAll('p')].find(p=>p.textContent.startsWith('成交总额：'));
  assert.ok(cell,'gross provenance paragraph');
  assert.ok(cell.textContent.includes('OCR原文缺失；无UTF-8跨度或OCR词框。'));
  for(const value of [manual.original_bounds.join(','),manual.original_sha256,manual.value,manual.reason])assert.ok(cell.textContent.includes(value),value);
  if(manual.page!==null){
   assert.equal(manual.page,1);assert.equal(missing.page,1);
   assert.equal(s.original.archive_extraction.format,'pdf');
   assert.ok(cell.textContent.includes('原PDF页1'));
   assert.equal(s.source_independent_keys,true);assert.equal(s.wrong_key_rejected,true);
   assert.equal(s.reopened_six_consumers_exact,true);
  }
  assert.ok(!cell.textContent.includes('UTF-8 ['));assert.ok(!cell.textContent.includes('原渲染/原图框'));
  for(const correction of s.file.archive_table.corrections)assert.ok(section.textContent.includes(correction.reason));
  assert.equal(calls.length,1);assert.equal(s.snapshot.view.cash,'1004.8');assert.equal(s.snapshot.trades.length,2);
  assert.equal(s.independent_keys,true);assert.equal(s.restore_reopen_exact,true);assert.equal(s.wrong_owner_rejected,true);
  assert.equal(s.other_source_requires_review,true);assert.equal(s.amount_conflict_rejected,true);
  assert.ok(host.textContent.includes('已确认'));assert.ok(!calls.some(op=>op.action==='file_confirm'));
 }finally{await act(async()=>root.unmount());host.remove()}
});
