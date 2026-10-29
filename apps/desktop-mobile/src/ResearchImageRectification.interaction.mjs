import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client'),server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(async()=>{await server.close();await window.happyDOM.close()});
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx'),{ResearchImageContext}=await server.ssrLoadModule('/src/researchImage.ts');
const rows=JSON.parse(readFileSync('../../.runtime/g11-rectification-native-first-snapshots.json','utf8')),raw=Uint8Array.from(rows[0][0].document),x=structuredClone(rows[0][0].archive_extraction);x.image_ocr.reviewed=false;
test('visible actual original gates explicit recognition, edits preserve image and revoke authority; modes, files and scope reject late output',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve,request,calls=0,authority=false,prepared;
 const props={scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},disabled:false,onEdit:()=>authority=false,onPrepared:value=>prepared=value};
 const recognize=async(bytes,scope,language,processing,automatic)=>{calls++;request={scope,language,processing,automatic};assert.deepEqual(bytes,raw);return new Promise(r=>resolve=r)};
 const render=()=>act(async()=>root.render(createElement(ResearchImageContext.Provider,{value:recognize},createElement(ResearchOriginalForm,props))));
 const change=async(label,value)=>act(async()=>{const input=c.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);if(input instanceof window.HTMLInputElement){Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new window.Event('input',{bubbles:true}));input.dispatchEvent(new window.Event('change',{bubbles:true}));}else{input.value=value;input.dispatchEvent(new window.Event('change',{bubbles:true}))}});
 const file=async(f=new File([raw],'透视.png'))=>{await act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(input,'files',{configurable:true,value:[f]});input.dispatchEvent(new window.Event('change',{bubbles:true}))});await idle()};
 const idle=async()=>{for(let i=0;i<100&&c.querySelector('fieldset').disabled;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.equal(c.querySelector('fieldset').disabled,false)};
 const button=()=>[...c.querySelectorAll('button')].find(b=>b.textContent==='识别本人透视与增强');
 const image=()=>c.querySelector('img[alt="透视识别前的完整原图"]');
 const load=async(img=image(),w=1601,h=501)=>act(async()=>{Object.defineProperty(img,'naturalWidth',{configurable:true,value:w});Object.defineProperty(img,'naturalHeight',{configurable:true,value:h});img.dispatchEvent(new window.Event('load'))});
 const configure=async()=>{for(const [i,label]of ['左上','右上','右下','左下'].entries())for(const [j,axis]of ['X','Y'].entries())await change(`透视${label}${axis}`,String(x.image_ocr.processing.rectification.corners[i][j]));await change('透视输出宽','1401');await change('透视输出高','341')};
 const complete=async()=>{await act(async()=>resolve(structuredClone(x)));await idle()};
 try{
  await render();assert.equal(c.querySelector('[aria-label="图像OCR裁切"]').value,'none');await change('单图方向方式','automatic');await change('图像OCR裁切','rectification');assert.equal(c.querySelector('[aria-label="单图方向方式"]').value,'manual');assert.equal(c.querySelector('option[value="automatic"]').disabled,true);
  await file();assert.equal(calls,0);assert.ok(c.textContent.includes('实际原图尺寸：1601 × 501'));assert.equal(c.querySelector('[aria-label="本人透视四角轮廓"] polygon').getAttribute('points'),'0,0 1601,0 1601,501 0,501');assert.equal(button().disabled,true);
  await act(async()=>image().dispatchEvent(new window.Event('error')));assert.equal(button().disabled,true);await load(image(),1600,501);assert.equal(button().disabled,true);await load();assert.equal(button().disabled,false);
  await configure();assert.equal(c.querySelector('[aria-label="本人透视四角轮廓"] polygon').getAttribute('points'),'50,40 1550,70 1500,480 100,440');const originalImage=image();
  await change('透视输出宽','0');await act(async()=>button().click());await idle();assert.equal(calls,0);await change('透视输出宽','1401');
  await act(async()=>button().click());assert.equal(calls,1);assert.deepEqual(request.processing,{rotation_quarters:0,scale_divisor:1,rectification:x.image_ocr.processing.rectification});assert.equal(request.automatic,undefined);await complete();assert.ok(c.textContent.includes('整数透视映射四角向外取整'));assert.equal(c.querySelector('[aria-label="原图OCR词框"] rect').getAttribute('x'),String(x.image_ocr.words[0].bounds[0]));
  const check=c.querySelector('[aria-label="本人已核对图像OCR候选"]');assert.equal(check.checked,false);await act(async()=>check.click());await change('原报告UTC发布时间','2024-01-01T00:00');
  await act(async()=>[...c.querySelectorAll('button')].find(b=>b.textContent==='生成原报告待核对内容').click());await idle();assert.ok(prepared);assert.deepEqual(prepared.fact.document,[...raw]);assert.deepEqual(prepared.fact.archive_extraction.image_ocr.processing.rectification,x.image_ocr.processing.rectification);assert.equal(prepared.fact.archive_extraction.image_ocr.reviewed,true);
  for(const [label,value,restore]of [['透视左上X','51','50'],['透视输出高','342','341'],['透视图像增强','grayscale','original'],['图像OCR缩小','2','1'],['图像OCR语言','en-US','zh-Hans-CN']]){authority=true;await change(label,value);assert.equal(authority,false);assert.equal(image(),originalImage);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);await change(label,restore);}
  await act(async()=>button().click());await change('透视左上X','51');await complete();assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);await change('透视左上X','50');
  await act(async()=>button().click());const oldImage=image();await file();await load(oldImage);assert.equal(button().disabled,true);await act(async()=>resolve(structuredClone(x)));await idle();assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);await load();await configure();
  await act(async()=>button().click());await change('图像OCR裁切','none');await complete();assert.equal(image(),null);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await change('图像OCR裁切','rectification');await file();await load();await configure();await act(async()=>button().click());props.scope={...props.scope,entity:'4'.repeat(32)};await render();await complete();assert.equal(image(),null);assert.equal(c.querySelector('[aria-label="图像OCR裁切"]').value,'none');assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null);
  await change('图像OCR裁切','rectification');let finish;await act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(input,'files',{configurable:true,value:[{name:'late.png',size:raw.length,arrayBuffer:()=>new Promise(r=>finish=r)}]});input.dispatchEvent(new window.Event('change',{bubbles:true}))});await change('图像OCR裁切','none');await act(async()=>finish(raw.buffer));await idle();assert.equal(image(),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});
