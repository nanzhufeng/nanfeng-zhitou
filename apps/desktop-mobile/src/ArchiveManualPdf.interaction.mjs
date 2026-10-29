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
const data=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_MANUAL_PDF_SNAPSHOT,'utf8'));
const snapshots=Array.isArray(data)?data:[data];
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
function imageReady(img,width=200,height=160){Object.defineProperty(img,'naturalWidth',{get:()=>width,configurable:true});Object.defineProperty(img,'naturalHeight',{get:()=>height,configurable:true});img.getBoundingClientRect=()=>({left:10,top:20,right:110,bottom:100,width:100,height:80});img.dispatchEvent(new Event('load',{bubbles:true}))}
async function drag(img){await act(async()=>{for(const [kind,x,y] of [['pointerdown',15,25],['pointerup',30,35]]){const e=new Event(kind,{bubbles:true});Object.defineProperties(e,{clientX:{value:x},clientY:{value:y},pointerId:{value:1}});img.dispatchEvent(e)}})}
for(const [index,s] of snapshots.entries())test(`actual frozen empty PDF ${index+1}: true page, no raw/span/OCR, all fields, stale image/retry and exact source receipt`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),button=t=>[...c.querySelectorAll('button')].find(e=>e.textContent===t),calls=[];
 const request=async op=>{calls.push(structuredClone(op));if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,op.template.manual_evidence?.length?s.preview.template:s.raw_preview.template);return {archive_trade_table_preview:op.template.manual_evidence?.length?s.preview:s.raw_preview}}
  assert.equal(op.action,'archive_trade_table_confirm');assert.deepEqual(op.confirmation,s.confirmation);return {file:s.file};};
 const view={scope:s.scope,facts:[{kind:'original',fact:s.original}],questions:[],report:{}};
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',s.original.id],['表行声明来源标识',s.preview.template.source_id],['表行模板名称',s.preview.template.institution],['表行模板版本',s.preview.template.version],['表行原文行号',String(s.preview.template.lines[0])]])await change(c,label,value);
  for(const m of s.preview.template.missing_fields)await act(async()=>c.querySelector(`[aria-label="声明缺失行${m.line} ${m.field}"]`).click());
  await act(async()=>button('解析并校验当前字段').click());assert.match(c.textContent,/OCR原文缺失/);assert.ok(button('保存已核对派生来源').disabled);
  const rendered=s.original.archive_extraction.pdf_scan.pages.filter(p=>p.render_png.length),page=s.preview.template.manual_evidence[0].page,target=rendered.findIndex(p=>p.number===page);
  let old=c.querySelector('img');await act(async()=>imageReady(old));
  if(target>0){await change(c,'手工证据原PDF页',String(target));assert.notEqual(c.querySelector('img'),old);await act(async()=>imageReady(old));assert.match(c.textContent,/等待原件画面/)}
  let img=c.querySelector('img');assert.equal(img.alt,`手工证据原PDF页${page}`);await act(async()=>imageReady(img));
  for(const m of s.preview.template.manual_evidence){await change(c,'手工证据字段',`${m.line}:${m.field}`);await drag(img);await change(c,'手工证据本人值',m.value);await change(c,'手工证据理由',m.reason)}
  const check=async()=>{for(const key of s.confirmation.checked)await act(async()=>c.querySelector(`[aria-label="核对行${key.replace(':',' ')}"]`).click())};
  await act(async()=>button('解析并校验当前字段').click());await check();assert.equal(button('保存已核对派生来源').disabled,false);
  assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,13);assert.match(c.textContent,/本人原件区域手工证据/);
  if(rendered.length>1){old=img;await change(c,'手工证据原PDF页',String(target===0?1:0));await act(async()=>imageReady(old));assert.match(c.textContent,/等待原件画面/);img=c.querySelector('img');await act(async()=>img.dispatchEvent(new Event('error',{bubbles:true})));assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);await change(c,'手工证据原PDF页',String(target));img=c.querySelector('img');await act(async()=>imageReady(img));}
  await act(async()=>img.dispatchEvent(new Event('error',{bubbles:true})));assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>button('重新加载当前原件画面').click());old=img;img=c.querySelector('img');assert.notEqual(img,old);await act(async()=>imageReady(old));assert.match(c.textContent,/等待原件画面/);
  await act(async()=>imageReady(img,199,160));assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>button('重新加载当前原件画面').click());img=c.querySelector('img');await act(async()=>imageReady(img));await act(async()=>button('解析并校验当前字段').click());await check();
  await act(async()=>button('保存已核对派生来源').click());assert.match(c.textContent,/已保存，尚未入账/);assert.equal(calls.filter(op=>op.action==='archive_trade_table_confirm').length,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
