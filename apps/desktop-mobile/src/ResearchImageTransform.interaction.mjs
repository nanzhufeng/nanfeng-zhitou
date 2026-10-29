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
const raw=readFileSync('../../.runtime/g11-synthetic-research.png');
const x={format:'png',parser_version:'windows-media-ocr-png-transform-v2',text:'合成',text_sha256:createHash('sha256').update('合成').digest('hex'),paragraphs:[{number:1,byte_start:0,byte_end:6}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text:'合成',bounds:[40,390,120,430]}],processing:{rotation_quarters:1,scale_divisor:2,processed_width:225,processed_height:800,processed_bounds:[[10,20,30,60]]}}};
test('explicit transform controls clear candidate and authority; late scope output cannot restore review',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve,chosen,prepared=0,authority=false,edits=0;
 const props={scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},disabled:false,onEdit:()=>{authority=false;edits++},onPrepared:()=>prepared++};
 const recognize=async(bytes,scope,language,processing)=>{chosen=processing;return new Promise(r=>resolve=r)};
 const render=()=>act(async()=>root.render(createElement(ResearchImageContext.Provider,{value:recognize},createElement(ResearchOriginalForm,props))));
 const change=async(label,value)=>act(async()=>{const input=c.querySelector(`[aria-label="${label}"]`);input.value=value;input.dispatchEvent(new window.Event('change',{bubbles:true}))});
 const file=()=>act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(input,'files',{configurable:true,value:[new File([raw],'方向.png')]});input.dispatchEvent(new window.Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,15))});
 const complete=async()=>{await act(async()=>resolve(structuredClone(x)));for(let i=0;i<100&&c.querySelector('fieldset').disabled;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.equal(c.querySelector('fieldset').disabled,false)};
 try{
  await render();assert.equal(c.querySelector('[aria-label="图像OCR方向"]').value,'original');assert.equal(c.querySelector('[aria-label="图像OCR缩小"]').value,'1');
  await change('图像OCR方向','1');await change('图像OCR缩小','2');await file();assert.deepEqual(chosen,{rotation_quarters:1,scale_divisor:2});assert.equal(c.querySelector('fieldset').disabled,true);await complete();
  const check=c.querySelector('[aria-label="本人已核对图像OCR候选"]');assert.ok(check,c.textContent);assert.equal(check.checked,false);assert.equal(c.querySelector('[aria-label="原报告正文"]').readOnly,true);
  const rect=c.querySelector('svg rect');assert.equal(rect.getAttribute('x'),'40');assert.equal(rect.getAttribute('y'),'390');assert.equal(rect.getAttribute('width'),'80');assert.equal(rect.getAttribute('height'),'40');assert.ok(c.textContent.includes('处理 [10, 20, 30, 60]'));assert.ok(c.textContent.includes('识别图 225 × 800'));
  await act(async()=>check.click());authority=true;await change('图像OCR语言','en-US');assert.equal(authority,false);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await change('图像OCR语言','zh-Hans-CN');await file();await complete();authority=true;await change('图像OCR方向','2');assert.equal(authority,false);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');
  await change('图像OCR方向','1');await file();await complete();authority=true;await change('图像OCR缩小','1');assert.equal(authority,false);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await change('图像OCR缩小','2');await file();props.scope={...props.scope,entity:'4'.repeat(32)};await render();assert.equal(c.querySelector('[aria-label="图像OCR方向"]').value,'original');await act(async()=>resolve(structuredClone(x)));assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(prepared,0);assert.ok(edits>5);
 }finally{await act(async()=>root.unmount());c.remove()}
});
