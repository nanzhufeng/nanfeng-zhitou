import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(async()=>{await server.close();await window.happyDOM.close()});
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx'),{ResearchImageContext}=await server.ssrLoadModule('/src/researchImage.ts');
const raw=readFileSync(new URL('./testFixtures/research-crop-synthetic.png',import.meta.url));
const x={format:'png',parser_version:'windows-media-ocr-png-crop-v4',text:'合成',text_sha256:createHash('sha256').update('合成').digest('hex'),paragraphs:[{number:1,byte_start:0,byte_end:6}],image_ocr:{candidate_id:'a'.repeat(32),width:1601,height:451,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text:'合成',bounds:[120,90,161,111]}],processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:[100,70,1501,411],processed_width:700,processed_height:170,processed_bounds:[[10,10,30,20]]}}};
test('explicit crop input clears candidate/authority, defaults stay old, and scope rejects late output',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve,chosen,calls=0,authority=false,prepared=0;
 const props={scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},disabled:false,onEdit:()=>authority=false,onPrepared:()=>prepared++};
 const recognize=async(bytes,scope,language,processing,automatic)=>{calls++;chosen={processing,automatic};return new Promise(r=>resolve=r)};
 const render=()=>act(async()=>root.render(createElement(ResearchImageContext.Provider,{value:recognize},createElement(ResearchOriginalForm,props))));
 const change=async(label,value)=>act(async()=>{const input=c.querySelector(`[aria-label="${label}"]`);if(input instanceof window.HTMLInputElement){Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new window.Event('input',{bubbles:true}));input.dispatchEvent(new window.Event('change',{bubbles:true}));}else{input.value=value;input.dispatchEvent(new window.Event('change',{bubbles:true}))}});
 const file=()=>act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(input,'files',{configurable:true,value:[new File([raw],'裁切.png')]});input.dispatchEvent(new window.Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,15))});
 const complete=async()=>{await act(async()=>resolve(structuredClone(x)));for(let i=0;i<100&&c.querySelector('fieldset').disabled;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.equal(c.querySelector('fieldset').disabled,false)};
 try{
  await render();assert.equal(c.querySelector('[aria-label="图像OCR裁切"]').value,'none');assert.equal(c.querySelector('[aria-label="图像OCR方向"]').value,'original');assert.equal(c.querySelector('[aria-label="图像裁切右"]'),null);assert.equal(calls,0);
  await change('单图方向方式','automatic');await change('图像OCR裁切','rectangle');assert.equal(c.querySelector('[aria-label="单图方向方式"]').value,'manual');assert.equal(c.querySelector('[aria-label="单图方向方式"] option[value="automatic"]').disabled,true);
  await file();assert.equal(calls,0);assert.ok(c.textContent.includes('完整原图像素矩形'));
  for(const [label,value]of [['左','100'],['上','70'],['右','1501'],['下','411']])await change(`图像裁切${label}`,value);await change('图像OCR缩小','2');await file();assert.equal(calls,1);assert.deepEqual(chosen,{processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:[100,70,1501,411]},automatic:undefined});await complete();
  assert.ok(c.textContent.includes('裁切 [100, 70, 1501, 411]'));const rect=c.querySelector('[aria-label="原图OCR词框"] rect');assert.equal(rect.getAttribute('x'),'120');assert.equal(rect.getAttribute('y'),'90');assert.ok(c.textContent.includes('处理 [10, 10, 30, 20]'));
  const check=c.querySelector('[aria-label="本人已核对图像OCR候选"]');assert.equal(check.checked,false);await act(async()=>check.click());authority=true;await change('图像裁切左','110');assert.equal(authority,false);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await change('图像裁切左','100');await file();await complete();authority=true;await change('图像OCR裁切','none');assert.equal(authority,false);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await change('图像OCR裁切','rectangle');await file();props.scope={...props.scope,entity:'4'.repeat(32)};await render();await act(async()=>resolve(structuredClone(x)));assert.equal(c.querySelector('[aria-label="图像OCR裁切"]').value,'none');assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(prepared,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
