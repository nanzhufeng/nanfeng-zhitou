import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchArchiveTradeTable}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
const {FileFlow}=await server.ssrLoadModule('/src/FileFlow.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const s=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_OMITTED_SNAPSHOT,'utf8'));
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
const button=(c,text)=>[...c.querySelectorAll('button')].find(e=>e.textContent===text);
async function fill(c){
 const template=s.confirmation.template;
 for(const [label,value] of [['表行原报告',s.original.id],['表行声明来源标识',template.source_id],['表行模板名称',template.institution],['表行模板版本',template.version],['表行原文行号',template.row_ranges.map(r=>`${r.line}-${r.end_line}`).join(',')]])await change(c,label,value);
 const area=c.querySelector('[aria-label="选择冻结原文字段"]'),text=s.original.archive_extraction.text,encoder=new TextEncoder();
 const charAt=byte=>{for(let i=0;i<=text.length;i++)if(encoder.encode(text.slice(0,i)).length===byte)return i;throw Error('bad UTF8 boundary')};
 for(const v of template.omitted_text){area.setSelectionRange(charAt(v.byte_start),charAt(v.byte_end));await change(c,'所选原文字段','__omitted__')}
 for(const v of template.spans){area.setSelectionRange(charAt(v.byte_start),charAt(v.byte_end));await change(c,'所选原文字段',v.field)}
}
test('actual PDF header omissions need reasons and individual review; reason and range edits revoke authority; source save preserves audit',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const request=async op=>{calls.push(structuredClone(op));if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,s.preview.template);return {archive_trade_table_preview:s.preview}}assert.deepEqual(op.confirmation,s.confirmation);return {file:s.file}};
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:{scope:s.scope,facts:[{kind:'original',fact:s.original}]},request,disabled:false})));
  await fill(c);await act(async()=>button(c,'解析并校验当前字段').click());assert.equal(calls.length,0);assert.match(c.textContent,/每段填写本人理由/);
  for(const [i,v] of s.preview.template.omitted_text.entries())await change(c,`未作字段原文第${i+1}段理由`,v.reason);
  await act(async()=>button(c,'解析并校验当前字段').click());assert.equal(calls.length,1);
  const source=c.querySelector('[aria-label="归档表行字段来源"]');
  for(const v of s.preview.template.omitted_text){assert.ok(source.textContent.includes(v.raw));assert.ok(source.textContent.includes(v.reason));assert.ok(source.textContent.includes(`UTF-8 [${v.byte_start}, ${v.byte_end})`));assert.ok(source.textContent.includes(`PDF页 ${v.page}`))}
  for(const e of c.querySelectorAll('[aria-label^="核对行"]'))await act(async()=>e.click());assert.equal(button(c,'保存已核对派生来源').disabled,true);
  for(const e of c.querySelectorAll('[aria-label^="核对遗漏行"]'))await act(async()=>e.click());assert.equal(button(c,'保存已核对派生来源').disabled,false);
  const reason=s.preview.template.omitted_text[0].reason;
  await change(c,'未作字段原文第1段理由','重新核对');assert.equal(c.querySelectorAll('input[type="checkbox"]:checked').length,0);assert.equal(button(c,'保存已核对派生来源').disabled,true);
  await change(c,'未作字段原文第1段理由',reason);await act(async()=>button(c,'解析并校验当前字段').click());
  for(const e of c.querySelectorAll('[aria-label^="核对行"],[aria-label^="核对遗漏行"]'))await act(async()=>e.click());
  await act(async()=>button(c,'保存已核对派生来源').click());assert.match(c.textContent,/已保存，尚未入账/);
  assert.equal(calls.filter(v=>v.action==='archive_trade_table_confirm').length,1);assert.equal(s.independent_keys,true);assert.equal(s.restore_reopen_exact,true);
  await change(c,'表行原文行号',s.preview.template.lines.join(','));assert.equal(c.querySelectorAll('input[type="checkbox"]:checked').length,0);assert.equal(c.querySelectorAll('[aria-label^="未作字段原文第"]').length,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('altered omission raw in returned preview is rejected before authority',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const request=async()=>{const preview=structuredClone(s.preview);preview.template.omitted_text[0].raw='unrelated header';return {archive_trade_table_preview:preview}};
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:{scope:s.scope,facts:[{kind:'original',fact:s.original}]},request,disabled:false})));await fill(c);for(const [i,v] of s.preview.template.omitted_text.entries())await change(c,`未作字段原文第${i+1}段理由`,v.reason);await act(async()=>button(c,'解析并校验当前字段').click());assert.match(c.textContent,/预览与当前原件、模板或修正不匹配/);assert.equal(c.querySelectorAll('[aria-label^="核对行"]').length,0)}finally{await act(async()=>root.unmount());c.remove()}
});
test('investment terminal FileFlow renders saved source omission audit with exact original hash, raw, ranges, pages and reasons',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const request=async op=>{calls.push(op);assert.equal(op.action,'file_receipt');assert.equal(op.file_id,s.file.id);return {file_receipt:null}};
 try{await act(async()=>root.render(createElement(FileFlow,{accounts:[],securities:[],files:[s.file],request,requestedFile:{id:s.file.id,revision:1}})));const source=c.querySelector('[aria-label="归档表行字段来源"]');assert.ok(source,'saved source audit visible');assert.ok(source.textContent.includes(s.original.document_sha256));for(const v of s.preview.template.omitted_text){assert.ok(source.textContent.includes(v.raw));assert.ok(source.textContent.includes(v.reason));assert.ok(source.textContent.includes(`UTF-8 [${v.byte_start}, ${v.byte_end})`));assert.ok(source.textContent.includes(`PDF页 ${v.page}`))}assert.ok(calls.every(v=>v.action==='file_receipt'))}finally{await act(async()=>root.unmount());c.remove()}
});
