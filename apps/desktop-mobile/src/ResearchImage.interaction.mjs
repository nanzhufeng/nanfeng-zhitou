import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');const {ResearchImageContext}=await server.ssrLoadModule('/src/researchImage.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const raw=readFileSync('../../.runtime/g11-synthetic-research.png'),text='合成原图';
const x={format:'png',parser_version:'windows-media-ocr-png-v1',text,text_sha256:createHash('sha256').update(text).digest('hex'),paragraphs:[{number:1,byte_start:0,byte_end:Buffer.byteLength(text)}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text,bounds:[10,10,300,100]}]}};
test('same mounted form clears pending file on scope change, rejects late OCR and requires explicit review',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve,calls=0,prepared=[];
 const recognize=async()=>{calls++;return new Promise(r=>resolve=r)};
 const props={scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},disabled:false,onEdit:()=>{},onPrepared:v=>prepared.push(v)};
 const render=()=>act(async()=>root.render(createElement(ResearchImageContext.Provider,{value:recognize},createElement(ResearchOriginalForm,props))));
 const file=async()=>act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(input,'files',{configurable:true,value:[new File([raw],'合成.png')]});input.dispatchEvent(new window.Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,15))});
 try{
  await render();assert.equal(calls,0);await file();assert.equal(calls,1);assert.equal(c.querySelector('fieldset').disabled,true);
  props.scope={...props.scope,entity:'4'.repeat(32)};await render();assert.equal(c.querySelector('fieldset').disabled,false);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');
  await act(async()=>{resolve(structuredClone(x));await new Promise(r=>setTimeout(r,20))});assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await file();assert.equal(calls,2,'second file must start a new recognition');await act(async()=>{resolve(structuredClone(x))});
  for(let i=0;i<100&&c.querySelector('fieldset').disabled;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));
  assert.equal(c.querySelector('fieldset').disabled,false,'recognition completion must clear busy');
  const check=c.querySelector('[aria-label="本人已核对图像OCR候选"]');assert.ok(check,c.querySelector('[role="status"]')?.textContent);assert.equal(check.checked,false);assert.equal(c.querySelector('[aria-label="原报告正文"]').readOnly,true);assert.ok(c.querySelector('img'));
  await act(async()=>{check.click()});assert.equal(check.checked,true);
  assert.equal(prepared.length,0,'review alone never saves or publishes');
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('JPEG file presents original and frozen words with default unchecked review, never publishes on recognition',async()=>{
 const raw=readFileSync('../../.runtime/g11-synthetic-research.jpg');
 const value={...structuredClone(x),format:'jpeg',parser_version:'windows-media-ocr-jpeg-v1'};
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let prepared=0;
 const props={scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},disabled:false,onEdit:()=>{},onPrepared:()=>prepared++};
 try{
  await act(async()=>root.render(createElement(ResearchImageContext.Provider,{value:async()=>value},createElement(ResearchOriginalForm,props))));
  await act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');assert.ok(input.accept.includes('.jpeg'));Object.defineProperty(input,'files',{configurable:true,value:[new File([raw],'合成.jpeg')]});input.dispatchEvent(new window.Event('change',{bubbles:true}))});
  for(let i=0;i<100&&c.querySelector('fieldset').disabled;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));
  assert.equal(c.querySelector('fieldset').disabled,false);assert.ok(c.querySelector('[aria-label="JPEG归档OCR正文"]'));
  assert.ok(c.querySelector('img'));assert.equal(c.querySelector('[aria-label="原报告正文"]').readOnly,true);
  assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]').checked,false);assert.equal(prepared,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
