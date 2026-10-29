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
const {ResearchArchiveTradeTable,ArchiveTableSources}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
assert.ok(process.env.NANFENG_FIELD_PAGES_SNAPSHOTS,'Explicit current Native snapshots required');
const paths=JSON.parse(process.env.NANFENG_FIELD_PAGES_SNAPSHOTS);
const snapshots=await Promise.all(paths.map(async p=>JSON.parse(await readFile(p,'utf8'))));
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function region(c,s,m){await change(c,'手工证据字段',`${m.line}:${m.field}`);await change(c,'手工证据原PDF页',String(m.page-1));const img=c.querySelector('img'),page=s.original.archive_extraction.pdf_scan.pages[m.page-1];
 await act(async()=>{Object.defineProperty(img,'naturalWidth',{get:()=>page.render_width,configurable:true});Object.defineProperty(img,'naturalHeight',{get:()=>page.render_height,configurable:true});img.getBoundingClientRect=()=>({left:10,top:20,right:10+page.render_width,bottom:20+page.render_height,width:page.render_width,height:page.render_height});img.dispatchEvent(new Event('load',{bubbles:true}));});
 await act(async()=>{for(const [kind,x,y]of [['pointerdown',m.original_bounds[0],m.original_bounds[1]],['pointerup',m.original_bounds[2],m.original_bounds[3]]]){const e=new Event(kind,{bubbles:true});Object.defineProperties(e,{clientX:{value:10+x},clientY:{value:20+y},pointerId:{value:1}});img.dispatchEvent(e)}});await change(c,'手工证据本人值',m.value);await change(c,'手工证据理由',m.reason);
}
for(const [index,s]of snapshots.entries())test(`Native actual ${index===0?'text':'raster'} split-field: explicit correction, fragment gates, revoked authority and exact receipt recovery`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),t=s.preview.template,button=v=>[...c.querySelectorAll('button')].find(b=>b.textContent===v);let confirmed=0,forged=true;
 const request=async op=>{
  if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,t);if(!op.corrections.length)return {archive_trade_table_preview:s.raw_preview};assert.deepEqual(op.corrections,s.preview.corrections);return {archive_trade_table_preview:s.preview}}
  assert.deepEqual(op.confirmation,s.confirmation);
  if(op.action==='archive_trade_table_confirm'){confirmed++;throw Error('lost response after Native source saved')}
  assert.equal(op.action,'archive_trade_table_receipt');const r=structuredClone(s.receipt);if(forged)r.file.archive_table.rows[0].cells[11].page_fragments[1].page=1;return r;
 };
 const check=async selector=>{for(const e of c.querySelectorAll(selector))if(!e.checked)await act(async()=>e.click())};
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:{scope:s.scope,facts:[{kind:'original',fact:s.original}],questions:[],report:{}},request,disabled:false})));
  for(const[label,value]of [['表行原报告',s.original.id],['表行声明来源标识',t.source_id],['表行模板名称',t.institution],['表行模板版本',t.version],['表行原文行号',t.row_ranges.map(v=>`${v.line}-${v.end_line}`).join(',')]])await change(c,label,value);
  for(const m of t.missing_fields??[])await act(async()=>c.querySelector(`[aria-label="声明缺失行${m.line} ${m.field}"]`).click());
  const text=s.original.archive_extraction.text,bytes=new TextEncoder().encode(text),decoder=new TextDecoder(),area=c.querySelector('[aria-label="选择冻结原文字段"]');
  for(const span of t.spans){area.setSelectionRange(decoder.decode(bytes.slice(0,span.byte_start)).length,decoder.decode(bytes.slice(0,span.byte_end)).length);await change(c,'所选原文字段',span.field)}
  for(const m of t.manual_evidence??[])await region(c,s,m);
  await act(async()=>button('解析并校验当前字段').click());assert.ok(button('保存已核对派生来源').disabled);assert.match(c.textContent,/不自动拼接/);
  for(const correction of s.preview.corrections){await change(c,`行${correction.line} ${correction.field}核对值`,correction.value);await change(c,`行${correction.line} ${correction.field}修正理由`,correction.reason)}
  await act(async()=>button('解析并校验当前字段').click());assert.deepEqual([...c.querySelectorAll('[role="alert"]')].map(e=>e.textContent),[],'corrected Native preview must be accepted by the visible form');
  const fragments=s.preview.rows[0].cells[11].page_fragments;assert.equal(fragments.length,2);
  const audit=c.querySelector('[aria-label="归档表行字段来源"]');
  for(const f of fragments){assert.ok(audit.textContent.includes(`原PDF真页${f.page}片段`));assert.ok(audit.textContent.includes(f.raw));assert.ok(audit.textContent.includes(`UTF-8 [${f.byte_start}, ${f.byte_end})`));for(const r of f.regions)assert.ok(audit.textContent.includes(r.original_bounds.join(',')))}
  await check('[aria-label^="核对行"]');assert.ok(button('保存已核对派生来源').disabled,'whole field alone is insufficient');
  await act(async()=>c.querySelector('[aria-label^="核对片段行"]').click());assert.ok(button('保存已核对派生来源').disabled,'one of two fragments is insufficient');await check('[aria-label^="核对片段行"]');assert.equal(button('保存已核对派生来源').disabled,false);
  const correction=s.preview.corrections.find(v=>v.field==='description');await change(c,`行${correction.line} description修正理由`,correction.reason+'!');assert.equal(c.querySelectorAll('input[type="checkbox"]:checked[aria-label^="核对"]').length,0);assert.ok(button('保存已核对派生来源').disabled);
  await change(c,`行${correction.line} description修正理由`,correction.reason);await act(async()=>button('解析并校验当前字段').click());await check('[aria-label^="核对行"]');await check('[aria-label^="核对片段行"]');
  await act(async()=>button('保存已核对派生来源').click());assert.equal(confirmed,1);await act(async()=>button('回读精确派生来源保存结果').click());assert.doesNotMatch(c.textContent,/已保存，尚未入账/);forged=false;await act(async()=>button('回读精确派生来源保存结果').click());assert.match(c.textContent,/已保存，尚未入账/);assert.equal(confirmed,1);
  assert.equal(s.independent_keys,true);assert.equal(s.restore_reopen_exact,true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('saved source audit shows each actual split-field true page and its own OCR boxes',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{for(const s of snapshots){await act(async()=>root.render(createElement(ArchiveTableSources,{preview:s.file.archive_table,audit:s.file.archive_table_confirmation})));for(const f of s.preview.rows[0].cells[11].page_fragments){assert.ok(c.textContent.includes(`原PDF真页${f.page}片段`));assert.ok(c.textContent.includes(f.raw));for(const r of f.regions)assert.ok(c.textContent.includes(`此页原图框 ${r.original_bounds.join(',')}`));}assert.ok(c.textContent.includes(s.original.document_sha256));}}
 finally{await act(async()=>root.unmount());c.remove()}
});
