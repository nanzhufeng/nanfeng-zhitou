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
const {validateImage}=await server.ssrLoadModule('/src/researchImage.ts');
const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const s=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_EMPTY_IMAGE_SNAPSHOT,'utf8'));
test('actual ordinary worker zero OCR validates as a separate outcome and preserves original draft bytes without fabricated text',async()=>{
 const raw=Uint8Array.from(s.original.document),x=s.original.archive_extraction;
 assert.deepEqual(await validateImage(raw,x,true),x);
 for(const edit of [v=>v.parser_version='windows-media-ocr-png-v1',v=>v.text='伪造',v=>v.image_ocr.words.push({line:1,text:'伪造',bounds:[1,1,2,2]}),v=>v.image_ocr.width++,v=>v.paragraphs.push({number:1,byte_start:0,byte_end:0}),v=>v.image_ocr.orientation={}]){const bad=structuredClone(x);edit(bad);await assert.rejects(validateImage(raw,bad,true))}
 const pending=structuredClone(x);pending.image_ocr.reviewed=false;
 const selected=await readOriginalFile({name:'retained-blank.png',size:raw.length,arrayBuffer:async()=>raw.buffer},{recognize:async()=>pending,scope:s.scope,language:'zh-Hans-CN'});
 assert.equal(selected.text,'');assert.deepEqual(selected.archive.document,s.original.document);
 await assert.rejects(prepareOriginalDraft({sourceKind:'archive',source:selected.source,publishedUtc:'1970-01-01T00:00',...selected},s.scope,s.original.id,2));
 selected.archive.extraction.image_ocr.reviewed=true;
 const draft=await prepareOriginalDraft({sourceKind:'archive',publishedUtc:'1970-01-01T00:00',...selected},s.scope,s.original.id,2);
 assert.deepEqual(draft.fact.document,s.original.document);assert.deepEqual(draft.fact.archive_extraction,x);assert.equal(draft.fact.document_sha256,s.original.document_sha256);
});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
const [width,height]=[s.original.archive_extraction.image_ocr.width,s.original.archive_extraction.image_ocr.height];
function ready(img,w=width){Object.defineProperty(img,'naturalWidth',{get:()=>w,configurable:true});Object.defineProperty(img,'naturalHeight',{get:()=>height,configurable:true});img.getBoundingClientRect=()=>({left:0,top:0,width,height,right:width,bottom:height});img.dispatchEvent(new Event('load',{bubbles:true}))}
async function drag(img){await act(async()=>{for(const [kind,x,y] of [['pointerdown',10,10],['pointerup',40,30]]){const e=new Event(kind,{bubbles:true});Object.defineProperties(e,{clientX:{value:x},clientY:{value:y},pointerId:{value:1}});img.dispatchEvent(e)}})}
test('zero OCR original selection, all missing fields, human regions, revoke checks, stale images and exact source receipt',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[],button=t=>[...c.querySelectorAll('button')].find(e=>e.textContent===t);
 const view={scope:s.scope,facts:[{kind:'original',fact:s.original}],questions:[],report:{}};
 const request=async op=>{calls.push(structuredClone(op));if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,op.template.manual_evidence?.length?s.preview.template:s.raw_preview.template);return {archive_trade_table_preview:op.template.manual_evidence?.length?s.preview:s.raw_preview}}assert.ok(['archive_trade_table_confirm','archive_trade_table_receipt'].includes(op.action));assert.deepEqual(op.confirmation,s.confirmation);if(op.action==='archive_trade_table_confirm')throw Error('模拟来源已提交后响应丢失');return s.receipt};
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',s.original.id],['表行声明来源标识',s.preview.template.source_id],['表行模板名称',s.preview.template.institution],['表行模板版本',s.preview.template.version],['表行原文行号','1']])await change(c,label,value);
  assert.match(c.textContent,/不是识别出的原文行/);assert.equal(c.querySelector('[aria-label="选择冻结原文字段"]').value,'');
  for(const m of s.preview.template.missing_fields)await act(async()=>c.querySelector(`[aria-label="声明缺失行1 ${m.field}"]`).click());
  await act(async()=>button('解析并校验当前字段').click());assert.ok(button('保存已核对派生来源').disabled);
  let img=c.querySelector('img');assert.ok(img);await act(async()=>ready(img));
  for(const m of s.preview.template.manual_evidence){await change(c,'手工证据字段',`1:${m.field}`);await drag(img);await change(c,'手工证据本人值',m.value);await change(c,'手工证据理由',m.reason)}
  const check=async()=>{await act(async()=>button('解析并校验当前字段').click());for(const k of s.confirmation.checked)await act(async()=>c.querySelector(`[aria-label="核对行${k.replace(':',' ')}"]`).click());assert.equal(button('保存已核对派生来源').disabled,false)};
  await check();assert.match(c.textContent,/无UTF-8跨度或OCR词框/);
  const last=s.preview.template.manual_evidence.at(-1);await change(c,'手工证据理由',last.reason+'修改');assert.equal(c.querySelectorAll('[aria-label^="核对行"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);await change(c,'手工证据理由',last.reason);await check();
  await act(async()=>img.dispatchEvent(new Event('error',{bubbles:true})));assert.ok(button('保存已核对派生来源').disabled);await act(async()=>button('重新加载当前原件画面').click());const old=img;img=c.querySelector('img');assert.notEqual(img,old);await act(async()=>ready(old));assert.match(c.textContent,/等待原件画面/);await act(async()=>ready(img,width-1));assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>button('重新加载当前原件画面').click());img=c.querySelector('img');await act(async()=>ready(img));await check();await act(async()=>button('保存已核对派生来源').click());assert.ok(button('保存已核对派生来源').disabled);assert.match(c.textContent,/勿重复确认/);await act(async()=>button('回读精确派生来源保存结果').click());assert.match(c.textContent,/已保存，尚未入账/);assert.match(c.textContent,/字段确认人/);assert.equal(calls.filter(op=>op.action==='archive_trade_table_confirm').length,1);assert.equal(calls.filter(op=>op.action==='archive_trade_table_receipt').length,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
