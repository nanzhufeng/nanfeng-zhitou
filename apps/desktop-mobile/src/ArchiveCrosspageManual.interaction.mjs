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
const {ResearchArchiveTradeTable}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
const {FileFlow}=await server.ssrLoadModule('/src/FileFlow.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
assert.ok(process.env.NANFENG_ARCHIVE_TABLE_CROSSPAGE_MANUAL_SNAPSHOT,'explicit current Native snapshot required');
const s=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_CROSSPAGE_MANUAL_SNAPSHOT,'utf8'));
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
function readyImage(img,page){Object.defineProperty(img,'naturalWidth',{get:()=>page.render_width,configurable:true});Object.defineProperty(img,'naturalHeight',{get:()=>page.render_height,configurable:true});img.getBoundingClientRect=()=>({left:10,top:20,right:910,bottom:370,width:900,height:350});img.dispatchEvent(new Event('load',{bubbles:true}))}
async function region(c,m){await change(c,'手工证据字段',`${m.line}:${m.field}`);await change(c,'手工证据原PDF页',String(m.page-1));const img=c.querySelector('img'),page=s.original.archive_extraction.pdf_scan.pages[m.page-1];await act(async()=>readyImage(img,page));await act(async()=>{for(const [kind,x,y]of [['pointerdown',m.original_bounds[0],m.original_bounds[1]],['pointerup',m.original_bounds[2],m.original_bounds[3]]]){const e=new Event(kind,{bubbles:true});Object.defineProperties(e,{clientX:{value:10+x/2},clientY:{value:20+y/2},pointerId:{value:1}});img.dispatchEvent(e)}});await change(c,'手工证据本人值',m.value);await change(c,'手工证据理由',m.reason)}

test('retained failing raster Native: seven missing fields, true pages/regions, reasons and page/range revoke checks, exact save recovery',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),button=t=>[...c.querySelectorAll('button')].find(b=>b.textContent===t),t=s.preview.template;let forged=true,confirmed=0;
 const request=async op=>{
  if(op.action==='archive_trade_table_preview'){if(!op.template.manual_evidence){assert.deepEqual(op.template,s.raw_preview.template);assert.deepEqual(op.corrections,[]);return {archive_trade_table_preview:s.raw_preview}}assert.deepEqual(op.template,t);assert.deepEqual(op.corrections,s.preview.corrections);return {archive_trade_table_preview:s.preview}}
  assert.deepEqual(op.confirmation,s.confirmation);
  if(op.action==='archive_trade_table_confirm'){confirmed++;throw Error('lost response after Native source save')}
  assert.equal(op.action,'archive_trade_table_receipt');const r=structuredClone(s.receipt);if(forged)r.file.archive_table.rows[0].cells[0].manual_evidence.page=2;return r;
 };
 const checks=async()=>{for(const key of s.confirmation.checked)await act(async()=>c.querySelector(`[aria-label="核对行${key.replace(':',' ')}"]`).click())};
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:{scope:s.scope,facts:[{kind:'original',fact:s.original}],questions:[],report:{}},request,disabled:false})));
  for(const[label,value]of [['表行原报告',s.original.id],['表行声明来源标识',t.source_id],['表行模板名称',t.institution],['表行模板版本',t.version],['表行原文行号',t.row_ranges.map(r=>`${r.line}-${r.end_line}`).join(',')]])await change(c,label,value);
  for(const m of t.missing_fields)await act(async()=>c.querySelector(`[aria-label="声明缺失行${m.line} ${m.field}"]`).click());
  const text=s.original.archive_extraction.text,bytes=new TextEncoder().encode(text),decoder=new TextDecoder(),area=c.querySelector('[aria-label="选择冻结原文字段"]');
  for(const span of t.spans){area.setSelectionRange(decoder.decode(bytes.slice(0,span.byte_start)).length,decoder.decode(bytes.slice(0,span.byte_end)).length);await change(c,'所选原文字段',span.field)}
  await act(async()=>button('解析并校验当前字段').click());assert.match(c.textContent,/OCR原文缺失/);assert.ok(button('保存已核对派生来源').disabled);
  for(const m of t.manual_evidence)await region(c,m);
  for(const correction of s.preview.corrections){await change(c,`行${correction.line} ${correction.field}核对值`,correction.value);await change(c,`行${correction.line} ${correction.field}修正理由`,correction.reason)}
  await act(async()=>button('解析并校验当前字段').click());await checks();assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,26);
  const last=t.manual_evidence.at(-1);await change(c,'手工证据理由',last.reason+'!');assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);await change(c,'手工证据理由',last.reason);await act(async()=>button('解析并校验当前字段').click());await checks();
  const old=c.querySelector('img');await change(c,'手工证据原PDF页','0');assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);await act(async()=>readyImage(old,s.original.archive_extraction.pdf_scan.pages[3]));assert.match(c.textContent,/等待原件画面/);await change(c,'手工证据原PDF页','3');await act(async()=>readyImage(c.querySelector('img'),s.original.archive_extraction.pdf_scan.pages[3]));await act(async()=>button('解析并校验当前字段').click());await checks();
  await act(async()=>button('保存已核对派生来源').click());assert.equal(confirmed,1);await act(async()=>button('回读精确派生来源保存结果').click());assert.doesNotMatch(c.textContent,/已保存，尚未入账/);forged=false;await act(async()=>button('回读精确派生来源保存结果').click());assert.match(c.textContent,/已保存，尚未入账/);assert.equal(confirmed,1);
  await change(c,'表行原文行号',`${t.row_ranges[0].line}-${t.row_ranges[0].end_line-1}`);assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('current raster crosspage FileFlow retains all missing/null anchors, true manual pages and financial receipt',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let receiptCalls=0;
 try{
  await act(async()=>root.render(createElement(FileFlow,{accounts:[s.financial.snapshot.account],securities:[],files:[s.file],request:async op=>{assert.equal(op.action,'file_receipt');assert.equal(op.file_id,s.file.id);receiptCalls++;return {file_receipt:s.financial.receipt,cash_reports:[]}}})));
  await change(c,'已保存来源',s.file.id);const audit=c.querySelector('[aria-label="归档表行字段来源"]');assert.ok(audit);assert.ok(audit.textContent.includes(s.original.document_sha256));assert.ok(audit.textContent.includes(s.file.archive_table_confirmation.confirmed_by));
  for(const m of s.preview.template.manual_evidence){assert.ok(audit.textContent.includes(`原PDF页${m.page}`));assert.ok(audit.textContent.includes(m.original_bounds.join(',')));assert.ok(audit.textContent.includes(m.reason))}
  assert.match(audit.textContent,/无UTF-8跨度或OCR词框/);assert.equal(s.preview.rows.flatMap(r=>r.cells).filter(c=>c.byte_start===null).length,7);
  assert.equal(receiptCalls,1);assert.match(c.textContent,/已确认/);assert.equal(s.financial.snapshot.view.cash,'1004.8');assert.equal(s.financial.snapshot.trades.length,2);
 }finally{await act(async()=>root.unmount());c.remove()}
});
