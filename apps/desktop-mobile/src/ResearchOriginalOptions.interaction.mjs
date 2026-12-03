import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {File} from 'node:buffer';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Native90 itself used synthetic acceptance text, not a company report.
const original=JSON.parse(readFileSync('tests/fixtures/research-ordinary-native.json','utf8')).reopened.research_view.facts.find(r=>r.kind==='original').fact;
const bytes=Uint8Array.from(original.document),text='Isolated Android version acceptance only.';
assert.equal(bytes.length,41);assert.equal(new TextDecoder().decode(bytes),text);
const window=new Window({url:'http://original-file.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','DOMParser'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
const {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient,materialBytes}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const tick=async()=>act(async()=>{await new Promise(r=>setTimeout(r,15))});
async function until(f){for(let n=0;n<120;n++){if(f())return;await tick()}assert.ok(f(),'condition did not settle')}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`),p=e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;await act(async()=>{Object.getOwnPropertyDescriptor(p,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}))});await tick()}
async function click(host,label){const b=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);await act(async()=>b.click());await tick()}
async function select(host,file){const e=host.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(e,'files',{value:[file],configurable:true});await act(async()=>e.dispatchEvent(new Event('change',{bubbles:true})));await tick()}
async function fixture(ordinaryDraft=false){
 window.localStorage.clear();const host=document.createElement('div');document.body.append(host);let root=createRoot(host),prepared=null,scope=original.scope;
 const client=ordinaryResearchMaterialClient('original-file-lifecycle-synthetic');
 const render=()=>root.render(h(OrdinaryResearchMaterialContext.Provider,{value:client},h(ResearchOriginalForm,{scope,ordinaryDraft,disabled:false,onEdit:()=>{prepared=null},onPrepared:f=>{prepared=f}})));
 await act(async()=>render());await tick();await tick();
 return {host,client,get prepared(){return prepared},rebuild:async()=>{await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick()},scope:async value=>{scope=value;await act(async()=>render());await tick()},close:async()=>{await act(async()=>root.unmount());host.remove();window.localStorage.clear()}};
}

for(const ordinary of [false,true])for(const format of ['txt','docx'])test(`OCR option changes preserve ${ordinary?'ordinary':'private'} ${format} original content and bytes`,async()=>{
 const f=await fixture(ordinary);try{
 const raw=format==='txt'?new TextEncoder().encode('Manual original retained.'):readFileSync('tests/fixtures/research-format-synthetic.docx');
 await change(f.host,'原报告UTC发布时间','2026-10-01T12:00');await select(f.host,new File([raw],`source.${format}`));await until(()=>!f.host.querySelector('fieldset').disabled);
 const text=f.host.querySelector('[aria-label="原报告正文"]').value,source=f.host.querySelector('[aria-label="原报告来源"]').value;assert.ok(text);
 for(const [label,value] of [['图像OCR方向','1'],['图像OCR缩小','2'],['单图方向方式','automatic'],['图像OCR裁切','rectification'],['图像OCR语言','en-US'],['PDF读取方式','scan'],['扫描PDF方向方式','automatic'],['扫描PDF裁切方式','pages'],['扫描PDF裁切方式','rectification']]){
 const e=f.host.querySelector(`[aria-label="${label}"]`);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('change',{bubbles:true}))});await tick();
 assert.equal(f.host.querySelector('[aria-label="原报告正文"]').value,text,label);assert.equal(f.host.querySelector('[aria-label="原报告来源"]').value,source,label);
 }
 await click(f.host,'生成原报告待核对内容');await until(()=>f.prepared!==null);assert.deepEqual(f.prepared.fact.document,[...raw]);assert.deepEqual(f.prepared.fact.canonical_source,{archive:source});
 }finally{await f.close()}
});

test('changing OCR direction still invalidates the image candidate and its approval',async()=>{
 const {ResearchImageContext}=await server.ssrLoadModule('/src/researchImage.ts');
 const {createHash}=await import('node:crypto');const raw=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aP+0AAAAASUVORK5CYII=','base64');
 const extraction={format:'png',parser_version:'windows-media-ocr-png-v1',text:'X',text_sha256:createHash('sha256').update('X').digest('hex'),paragraphs:[{number:1,byte_start:0,byte_end:1}],image_ocr:{candidate_id:'a'.repeat(32),width:1,height:1,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text:'X',bounds:[0,0,1,1]}]}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let prepared=null;
 try{
 await act(async()=>root.render(h(ResearchImageContext.Provider,{value:async()=>structuredClone(extraction)},h(ResearchOriginalForm,{scope:original.scope,disabled:false,onEdit:()=>{prepared=null},onPrepared:f=>{prepared=f}}))));
 await change(host,'原报告UTC发布时间','2026-10-01T12:00');await select(host,new File([raw],'synthetic.png'));await until(()=>!host.querySelector('fieldset').disabled);assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'X');
 await act(async()=>host.querySelector('[aria-label="本人已核对图像OCR候选"]').click());await click(host,'生成原报告待核对内容');await until(()=>prepared!==null);assert.deepEqual(prepared.fact.document,[...raw]);
 const e=host.querySelector('[aria-label="图像OCR方向"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(e,'1');e.dispatchEvent(new Event('change',{bubbles:true}))});await tick();
 assert.equal(prepared,null);assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(host.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);await click(host,'生成原报告待核对内容');assert.equal(prepared,null);
 }finally{await act(async()=>root.unmount());host.remove()}
});
