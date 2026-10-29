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
const snapshots=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_MANUAL_SNAPSHOT,'utf8'));
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
function imageReady(img,width,height){Object.defineProperty(img,'naturalWidth',{get:()=>width,configurable:true});Object.defineProperty(img,'naturalHeight',{get:()=>height,configurable:true});img.getBoundingClientRect=()=>({left:10,top:20,right:1034,bottom:240,width:1024,height:220});img.dispatchEvent(new Event('load',{bubbles:true}))}
async function drag(img,b){await act(async()=>{for(const [kind,x,y] of [['pointerdown',b[0],b[1]],['pointerup',b[2],b[3]]]){const e=new window.Event(kind,{bubbles:true});Object.defineProperties(e,{clientX:{value:10+x/2},clientY:{value:20+y/2},pointerId:{value:1}});img.dispatchEvent(e)}})}
for(const [index,s] of snapshots.entries())test(`retained real failure ${index+1}: visible original region -> manual value/reason -> all fields -> exact Native save; decode retry and forged region rejected`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),button=t=>[...c.querySelectorAll('button')].find(e=>e.textContent===t),calls=[];let forged=false;
 const request=async op=>{calls.push(structuredClone(op));if(op.action==='archive_trade_table_preview'){if(op.template.manual_evidence?.length){assert.deepEqual(op.template,s.preview.template);assert.deepEqual(op.corrections,s.preview.corrections);return {archive_trade_table_preview:s.preview}}assert.deepEqual(op.template,s.raw_preview.template);return {archive_trade_table_preview:s.raw_preview}}
  assert.deepEqual(op.confirmation,s.confirmation);if(op.action==='archive_trade_table_receipt')return structuredClone(s.receipt);const file=structuredClone(s.file);if(forged)file.archive_table.template.manual_evidence[0].original_bounds[0]++;return {file};};
 const view={scope:s.scope,facts:[{kind:'original',fact:s.original}],questions:[],report:{}};
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,v] of [['表行原报告',s.original.id],['表行声明来源标识',s.preview.template.source_id],['表行模板名称',s.preview.template.institution],['表行模板版本',s.preview.template.version],['表行原文行号',s.preview.template.row_ranges.map(r=>r.line===r.end_line?`${r.line}`:`${r.line}-${r.end_line}`).join(',')]])await change(c,label,v);
  for(const m of s.preview.template.missing_fields)await act(async()=>c.querySelector(`[aria-label="声明缺失行${m.line} ${m.field}"]`).click());
  const area=c.querySelector('[aria-label="选择冻结原文字段"]'),text=s.original.archive_extraction.text,bytes=new TextEncoder().encode(text);
  for(const row of s.raw_preview.rows)for(const cell of row.cells.filter(v=>v.byte_start!==null)){const a=new TextDecoder().decode(bytes.slice(0,cell.byte_start)).length,b=new TextDecoder().decode(bytes.slice(0,cell.byte_end)).length;area.setSelectionRange(a,b);await change(c,'所选原文字段',cell.field)}
  await act(async()=>button('解析并校验当前字段').click());assert.match(c.textContent,/OCR原文缺失/);assert.ok(button('保存已核对派生来源').disabled);
  let img=c.querySelector('img');await act(async()=>imageReady(img,2048,440));
  for(const m of s.preview.template.manual_evidence){await change(c,'手工证据字段',`${m.line}:${m.field}`);await drag(img,m.original_bounds);await change(c,'手工证据本人值',m.value);await change(c,'手工证据理由',m.reason)}
  for(const correction of s.preview.corrections){await change(c,`行${correction.line} ${correction.field}核对值`,correction.value);await change(c,`行${correction.line} ${correction.field}修正理由`,correction.reason)}
  await act(async()=>button('解析并校验当前字段').click());const check=async()=>{for(const key of s.confirmation.checked)await act(async()=>c.querySelector(`[aria-label="核对行${key.replace(':',' ')}"]`).click())};await check();assert.equal(button('保存已核对派生来源').disabled,false);
  await act(async()=>img.dispatchEvent(new Event('error',{bubbles:true})));assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);await act(async()=>button('解析并校验当前字段').click());assert.match(c.textContent,/解码失败/);
  await act(async()=>button('重新加载当前原件画面').click());const old=img;img=c.querySelector('img');assert.notEqual(img,old);await act(async()=>imageReady(old,2048,440));assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>img.dispatchEvent(new Event('error',{bubbles:true})));assert.ok(button('重新加载当前原件画面'));await act(async()=>button('重新加载当前原件画面').click());img=c.querySelector('img');await act(async()=>imageReady(img,2048,440));await act(async()=>button('解析并校验当前字段').click());await check();
  const m=s.preview.template.manual_evidence[0];await change(c,'手工证据字段',`${m.line}:${m.field}`);await change(c,'手工证据理由',m.reason+'二次核对');assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);await change(c,'手工证据理由',m.reason);await change(c,'手工证据本人值','26');await change(c,'手工证据本人值',m.value);await drag(img,[m.original_bounds[0]+1,...m.original_bounds.slice(1)]);await drag(img,m.original_bounds);await act(async()=>button('解析并校验当前字段').click());await check();
  await act(async()=>imageReady(img,2047,440));assert.ok(button('保存已核对派生来源').disabled);assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);await act(async()=>button('重新加载当前原件画面').click());img=c.querySelector('img');await act(async()=>imageReady(img,2048,440));await act(async()=>button('解析并校验当前字段').click());await check();
  forged=index===1;await act(async()=>button('保存已核对派生来源').click());if(forged){assert.match(c.textContent,/回执无法核对/);forged=false;await act(async()=>button('回读精确派生来源保存结果').click());assert.match(c.textContent,/已保存，尚未入账/)}else assert.match(c.textContent,/已保存，尚未入账/);
  assert.equal(calls.filter(op=>op.action==='archive_trade_table_confirm').length,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
