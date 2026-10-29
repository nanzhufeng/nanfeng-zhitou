import {test,after} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {Window} from 'happy-dom';
const window=new Window({url:'http://localhost'});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const image=await server.ssrLoadModule('/src/researchImage.ts');
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
const {featureReviewCatalog}=await server.ssrLoadModule('/src/featureReviewCatalog.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const raw=readFileSync('../../.runtime/g11-synthetic-research.png'),hash=b=>createHash('sha256').update(b).digest('hex');
const texts=['Independent gold text 123456789','AB','C','D'];
const originalBoxes=[[10,20,30,40],[20,420,40,440],[1570,410,1590,430],[1560,10,1580,30]];
function report(){
 const trials=texts.map((text,q)=>({rotation_quarters:q,angle_millidegrees:null,outcome:'text',text,text_sha256:hash(text),readable_characters:[...text].filter(c=>/[A-Za-z0-9\u4e00-\u9fff]/.test(c)).length,extraction:{format:'png',parser_version:image.PNG_TRANSFORM_VERSION,text,text_sha256:hash(text),paragraphs:[{number:1,byte_start:0,byte_end:Buffer.byteLength(text)}],image_ocr:{candidate_id:'0'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text,bounds:originalBoxes[q]}],processing:{rotation_quarters:q,scale_divisor:1,processed_width:q%2?450:1600,processed_height:q%2?1600:450,processed_bounds:[[10,20,30,40]]}}}}));
 return {format:'png',parser_version:image.PNG_AUTO_VERSION,text:'',text_sha256:hash(''),paragraphs:[],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[],orientation:{policy:'four-turn-readable-v1',original_sha256:hash(raw),scale_divisor:1,trials,recommended_rotation:0,selected_rotation:null,selection_confirmed:false}}};
}
function choose(x,q){const e=structuredClone(x.image_ocr.orientation.trials[q].extraction);e.parser_version=x.parser_version;e.image_ocr.candidate_id=x.image_ocr.candidate_id;e.image_ocr.orientation={...structuredClone(x.image_ocr.orientation),selected_rotation:q,selection_confirmed:true};return e}
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
test('unresolved trials cannot review or archive; choice alone still needs full review; frozen read needs no engine',async()=>{
 const x=report();await image.validateImage(raw,x,false);await assert.rejects(image.validateImage(raw,x,true));
 const e=choose(x,0);await image.validateImage(raw,e,false);await assert.rejects(image.validateImage(raw,e,true));
 e.image_ocr.reviewed=true;await image.validateImage(raw,e,true);
 const input={sourceKind:'archive',source:'Synthetic orientation',publishedUtc:'2026-01-01T00:00',text:e.text,archive:{document:[...raw],extraction:e}};
 const fact=await prepareOriginalDraft(input,scope,'b'.repeat(32),Date.UTC(2026,9,2));
 assert.deepEqual(await readResearchArchive(fact.fact),e);
 for(let c=0;c<5;c++){const bad=structuredClone(e),o=bad.image_ocr.orientation;switch(c){case 0:o.selection_confirmed=false;break;case 1:o.trials[0].readable_characters++;break;case 2:o.trials.reverse();break;case 3:o.original_sha256='0'.repeat(64);break;default:bad.image_ocr.words[0].bounds[0]++}await assert.rejects(image.validateImage(raw,bad,true))}
});
test('four trials are preserved for a tie and short text; file selection passes explicit auto mode',async()=>{
 const x=report(),o=x.image_ocr.orientation;
 o.trials[1]=structuredClone(o.trials[0]);o.trials[1].rotation_quarters=1;o.trials[1].extraction=report().image_ocr.orientation.trials[1].extraction;
 const e=o.trials[1].extraction;e.text=o.trials[1].text;e.text_sha256=o.trials[1].text_sha256;e.paragraphs[0].byte_end=Buffer.byteLength(e.text);e.image_ocr.words[0].text=e.text;o.recommended_rotation=null;
 await image.validateImage(raw,x,false);
 let request;
 await readOriginalFile({name:'合成.png',size:raw.length,arrayBuffer:async()=>raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength)},{scope,language:'zh-Hans-CN',processing:{rotation_quarters:0,scale_divisor:1},automatic:true,recognize:async(...args)=>{request=args;return report()}});
 assert.equal(request[4],true);assert.deepEqual(request[3],{rotation_quarters:0,scale_divisor:1});
 const f=featureReviewCatalog.find(f=>f.id==='research_image_orientation');assert.ok(f);assert.ok(f.entry.includes('不新增常驻'));assert.ok(f.reason.includes('不是准确率'));
});
test('explicit person choice clears review; late scope selection cannot restore draft',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let chosen,resolve,authority=false;
 let props={scope,disabled:false,onEdit:()=>{authority=false},onPrepared:()=>{authority=true}};
 const render=()=>act(async()=>root.render(createElement(image.ResearchImageChooseContext.Provider,{value:async(bytes,s,token,q)=>{chosen={s,token,q};return new Promise(r=>resolve=r)}},createElement(image.ResearchImageContext.Provider,{value:async()=>report()},createElement(ResearchOriginalForm,props)))));
 const change=async(label,value)=>act(async()=>{const control=c.querySelector(`[aria-label="${label}"]`);control.value=value;control.dispatchEvent(new window.Event('change',{bubbles:true}))});
 const drain=async()=>{for(let n=0;n<100&&c.querySelector('fieldset').disabled;n++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.equal(c.querySelector('fieldset').disabled,false)};
 try{
  await render();assert.equal(c.querySelector('[aria-label="单图方向方式"]').value,'manual');
  await change('单图方向方式','automatic');
  await act(async()=>{const control=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(control,'files',{configurable:true,value:[new File([raw],'测试.png')]});control.dispatchEvent(new window.Event('change',{bubbles:true}))});await drain();
  const checkbox=()=>c.querySelector('[aria-label="本人已核对图像OCR候选"]');assert.equal(checkbox().disabled,true);assert.equal(checkbox().checked,false);
  await change('本人选择冻结方向','0');assert.deepEqual(chosen,{s:scope,token:'a'.repeat(32),q:0});await act(async()=>resolve(choose(report(),0)));await drain();
  assert.equal(checkbox().disabled,false);assert.equal(checkbox().checked,false);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,texts[0]);
  assert.ok(c.textContent.includes('实际角度未知'));assert.equal(authority,false);
  await change('本人选择冻结方向','1');props={...props,scope:{...scope,entity:'d'.repeat(32)}};await render();await act(async()=>resolve(choose(report(),1)));
  assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(checkbox(),null);assert.equal(authority,false);
 }finally{await act(async()=>root.unmount());c.remove()}
});
