import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
let imageCount=0;const createDomElement=document.createElement.bind(document),imageSrc=Object.getOwnPropertyDescriptor(window.HTMLImageElement.prototype,'src');document.createElement=(tag,...args)=>{const node=createDomElement(tag,...args);if(tag==='img')Object.defineProperty(node,'src',{get(){return imageSrc.get.call(this)},set(value){if(this.onload)imageCount++;imageSrc.set.call(this,value)},configurable:true});return node};
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {validatePdfScan,inversePdfBounds,ResearchPdfScanContext}=await server.ssrLoadModule('/src/researchPdfScan.ts');
const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
const {ResearchPdfScanBody}=await server.ssrLoadModule('/src/ResearchPdfScanBody.tsx');
const {prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
const {FeatureReviewPanel}=await server.ssrLoadModule('/src/FeatureReviewPanel.tsx');
const {renderToStaticMarkup}=await import('react-dom/server');
const snapshots=JSON.parse(readFileSync('../../.runtime/g11-scan-archive-native-snapshots.json','utf8'));
const original=snapshots[0].original,raw=Uint8Array.from(original.document),saved=original.archive_extraction;
after(async()=>{await server.close();await window.happyDOM.close()});
test('settings feature review declares explicit scan entry and defaults to pending without a persistent button',()=>{
 const html=renderToStaticMarkup(createElement(FeatureReviewPanel,{preferences:{revision:0,feature_review:{}},disabled:true}));
 assert.match(html,/扫描PDF研究原件候选/);assert.match(html,/不新增常驻按键/);assert.match(html,/扫描PDF研究原件候选的审阅决定/);assert.match(html,/待决定/);
});
test('actual frozen scan reads without engine, retains empty pages and binds manual Evidence to original PDF page',async()=>{
 const result=await readResearchArchive(original);assert.equal(result.pdf_scan.pages.length,6);assert.equal(result.pdf_scan.pages[4].kind,'blank');assert.equal(result.pages[5].number,6);
 const start=result.text.indexOf('Text layer 7'),draft=await prepareEvidenceDraft({title:'合成来源',author:'合成人',kind:'public_fact',start,end:start+'Text layer 7'.length,locatorLabel:'PDF第6页原文',applicableFromMs:1,applicableToMs:null,model:'',promptVersion:''},original,original.scope,'b'.repeat(32),100);
 assert.equal(draft.fact.archive_text_reference.original_sha256,original.document_sha256);assert.equal(draft.fact.archive_text_reference.parser_version,'windows-pdf-scan-archive-v1');assert.deepEqual(draft.fact.archive_text_reference.positions,[result.pages[5]]);assert.equal(draft.fact.document_sha256,result.text_sha256);
 for(const alter of [x=>x.pdf_scan.pages[0].pdf_bounds[0][0]++,x=>x.pdf_scan.pages[1].extraction.image_ocr.processing.processed_bounds[0][0]++,x=>x.pdf_scan.pages[4].kind='ocr_complete_empty',x=>x.pdf_scan.pages[0].render_png[0]^=1]){const bad=structuredClone(saved);alter(bad);await assert.rejects(validatePdfScan(raw,bad,true));}
 assert.deepEqual(inversePdfBounds([10000,30000,310000,230000],1,[400,600],[20,40,60,80]),[30000,40000,50000,60000]);
});
test('multiple pages decode only the explicitly selected page and release it on close',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),before=imageCount;
 try{await act(async()=>root.render(createElement(ResearchPdfScanBody,{document:original.document,result:saved})));assert.equal(imageCount,before);assert.equal(c.querySelectorAll('img').length,0);assert.equal(c.querySelectorAll('object').length,0);
 const metadata=c.querySelector('.research-archive-metadata');assert.equal(metadata.open,false);const fields=Object.fromEntries([...metadata.querySelectorAll('.workspace-record-fields > div')].map(row=>[row.querySelector('dt').textContent,row.querySelector('dd').textContent]));assert.equal(fields['原PDF校验值（SHA-256）'],saved.pdf_scan.original_sha256);assert.equal(fields['提取版本'],saved.parser_version);assert.doesNotMatch(c.textContent,/text_layer|ocr_text|ocr_complete_empty|orientation_pending/);
 const choose=async value=>act(async()=>{const select=c.querySelector('[aria-label="扫描PDF核对页"]');select.value=String(value);select.dispatchEvent(new window.Event('change',{bubbles:true}))});
 await choose(1);assert.equal(imageCount,before+1);assert.equal(c.querySelectorAll('img').length,1);assert.match(c.textContent,/原PDF \[/);assert.match(c.textContent,/处理 \[/);await choose(2);assert.equal(imageCount,before+2);assert.equal(c.querySelectorAll('img').length,1);await choose(0);assert.equal(c.querySelectorAll('img').length,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('explicit scan defaults to text layer, review and options clear authority; late scope cannot refill',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve,prepared,authority=false;
 const props={scope:original.scope,disabled:false,onEdit:()=>authority=false,onPrepared:x=>prepared=x};
 const recognize=async()=>new Promise(r=>resolve=r);
 const render=()=>act(async()=>root.render(createElement(ResearchPdfScanContext.Provider,{value:recognize},createElement(ResearchOriginalForm,props))));
 const change=async(label,value)=>act(async()=>{const input=c.querySelector(`[aria-label="${label}"]`),proto=input.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(input,value);input.dispatchEvent(new window.Event(input.tagName==='SELECT'?'change':'input',{bubbles:true}))});
 const file=()=>act(async()=>{const input=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(input,'files',{configurable:true,value:[new File([raw],'合成扫描.pdf')]});input.dispatchEvent(new window.Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,15))});
 const finish=async()=>{const x=structuredClone(saved);x.pdf_scan.reviewed=false;await act(async()=>resolve(x));for(let i=0;i<100&&c.querySelector('fieldset').disabled;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.equal(c.querySelector('fieldset').disabled,false)};
 try{await render();assert.equal(c.querySelector('[aria-label="PDF读取方式"]').value,'text');await change('PDF读取方式','scan');await file();await finish();let check=c.querySelector('[aria-label="本人已核对扫描PDF候选"]');assert.ok(check,c.textContent);assert.equal(check.checked,false);assert.equal(c.querySelector('[aria-label="原报告正文"]').readOnly,true);
 await change('原报告UTC发布时间','1990-01-01T00:00');await act(async()=>c.querySelector('button:last-of-type').click());assert.equal(prepared,undefined);
 await act(async()=>{check=c.querySelector('[aria-label="本人已核对扫描PDF候选"]');check.click()});assert.equal(c.querySelector('[aria-label="本人已核对扫描PDF候选"]').checked,true);await act(async()=>c.querySelector('button:last-of-type').click());for(let i=0;i<100&&!prepared;i++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.ok(prepared,c.querySelector('[role="status"]')?.textContent);assert.equal(prepared.fact.archive_extraction.pdf_scan.reviewed,true);
 authority=true;await change('图像OCR缩小','2');assert.equal(authority,false);assert.equal(c.querySelector('[aria-label="本人已核对扫描PDF候选"]'),null);
 await change('图像OCR缩小','1');await file();props.scope={...original.scope,entity:'e'.repeat(32)};await render();await finish();assert.equal(c.querySelector('[aria-label="本人已核对扫描PDF候选"]'),null);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');
 }finally{await act(async()=>root.unmount());c.remove()}
});
