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
after(async()=>{await server.close();await window.happyDOM.close()});
const s=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_CROSSPAGE_SNAPSHOT,'utf8'));
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
test('actual four-page PDF Native snapshot: complete fields, true-page provenance, all checks and exact source recovery',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const request=async op=>{calls.push(structuredClone(op));if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,s.preview.template);assert.deepEqual(op.corrections,s.preview.corrections);return {archive_trade_table_preview:s.preview}}assert.deepEqual(op.confirmation,s.confirmation);return {file:s.file}};
 const view={scope:s.scope,facts:[{kind:'original',fact:s.original}],questions:[],report:{}};
 const button=t=>[...c.querySelectorAll('button')].find(e=>e.textContent===t);
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  assert.ok(c.textContent.includes('可跨PDF页'));assert.ok(c.textContent.includes('不得静默漏字'));
  const lines=s.confirmation.template.row_ranges.map(r=>`${r.line}-${r.end_line}`).join(',');
  for(const [label,value] of [['表行原报告',s.original.id],['表行声明来源标识',s.confirmation.template.source_id],['表行模板名称',s.confirmation.template.institution],['表行模板版本',s.confirmation.template.version],['表行原文行号',lines]])await change(c,label,value);
  const area=c.querySelector('[aria-label="选择冻结原文字段"]'),text=s.original.archive_extraction.text,encoder=new TextEncoder();
  const charAt=byte=>{for(let i=0;i<=text.length;i++)if(encoder.encode(text.slice(0,i)).length===byte)return i;throw new Error('not UTF8 boundary')};
  for(const span of s.confirmation.template.spans){area.setSelectionRange(charAt(span.byte_start),charAt(span.byte_end));await change(c,'所选原文字段',span.field)}
  assert.equal(s.confirmation.corrections.length,0,'text-layer independent gold must remain exact');
  await act(async()=>button('解析并校验当前字段').click());
  const source=c.querySelector('[aria-label="归档表行字段来源"]');assert.ok(source);
  for(const page of [1,2,3,4])assert.ok(source.textContent.includes(`PDF页 ${page}`),`true page ${page}`);
  assert.equal(button('保存已核对派生来源').disabled,true);
  for(const e of c.querySelectorAll('[aria-label^="核对行"]'))await act(async()=>e.click());
  assert.equal(button('保存已核对派生来源').disabled,false);
  await change(c,'表行原文行号',s.confirmation.template.lines.join(','));assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);
  await change(c,'表行原文行号',lines);
  for(const span of s.confirmation.template.spans){area.setSelectionRange(charAt(span.byte_start),charAt(span.byte_end));await change(c,'所选原文字段',span.field)}
  await act(async()=>button('解析并校验当前字段').click());
  for(const e of c.querySelectorAll('[aria-label^="核对行"]'))await act(async()=>e.click());
  await act(async()=>button('保存已核对派生来源').click());
  assert.ok(c.textContent.includes('尚未入账'));assert.equal(calls.filter(op=>op.action==='archive_trade_table_confirm').length,1);
  assert.equal(s.independent_keys,true);assert.equal(s.restore_reopen_exact,true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
