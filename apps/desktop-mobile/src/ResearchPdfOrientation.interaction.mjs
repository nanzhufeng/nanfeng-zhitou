import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
import {Window} from 'happy-dom';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.Image=class{onload=null;src=''};
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const scan=await server.ssrLoadModule('/src/researchPdfScan.ts'),{ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts'),{prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts'),{prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts'),{featureReviewCatalog}=await server.ssrLoadModule('/src/featureReviewCatalog.ts');
const snapshots=JSON.parse(readFileSync('../../.runtime/g11-pdf-orientation-native-snapshots.json','utf8')),original=snapshots.original,raw=Uint8Array.from(original.document);
after(async()=>{await server.close();await window.happyDOM.close()});
test('actual frozen mixed PDF and all-empty history read and explicit preparation preserve source pages without rerunning engines',async()=>{
 assert.deepEqual(await readResearchArchive(original),original.archive_extraction);
 const empty=snapshots.empty_original;assert.deepEqual(await readResearchArchive(empty),empty.archive_extraction);
 const input=o=>({sourceKind:'archive',source:'synthetic PDF',publishedUtc:'1990-01-01T00:00',text:o.archive_extraction.text,archive:{document:o.document,extraction:o.archive_extraction}});
 assert.ok((await prepareOriginalDraft(input(empty),empty.scope,'e'.repeat(32),Date.now())).fact.archive_extraction.pdf_scan.reviewed);
 for(const x of [snapshots.unresolved,snapshots.first,snapshots.chosen])await assert.rejects(prepareOriginalDraft({...input(original),text:x.text,archive:{document:original.document,extraction:x}},original.scope,'e'.repeat(32),Date.now()));
 const bad=structuredClone(snapshots.first);bad.pdf_scan.reviewed=true;await assert.rejects(scan.validatePdfScan(raw,bad,true));
 const result=original.archive_extraction,start=result.text.indexOf('Text layer 7'),draft=await prepareEvidenceDraft({title:'合成来源',author:'合成人',kind:'public_fact',start,end:start+12,locatorLabel:'PDF第5页',applicableFromMs:1,applicableToMs:null,model:'',promptVersion:''},original,original.scope,'b'.repeat(32),100);
 assert.equal(draft.fact.archive_text_reference.parser_version,scan.PDF_SCAN_AUTO_VERSION);assert.deepEqual(draft.fact.archive_text_reference.positions,[result.pages[4]]);assert.equal(draft.fact.archive_text_reference.original_sha256,original.document_sha256);
 const row=featureReviewCatalog.find(x=>x.id==='research_pdf_orientation');assert.ok(row);assert.match(row.entry,/不新增常驻/);assert.match(row.reason,/不是准确率/);
});
test('explicit PDF mode needs every page choice, resets whole review on reselect and rejects late scope and changed options',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let prepared,authority=true,defer=false,resolve,calls=[];
 let props={scope:original.scope,disabled:false,onPrepared:x=>prepared=x,onEdit:()=>authority=false};
 const recognize=async(_raw,_scope,_language,_processing,automatic)=>{calls.push(automatic);return structuredClone(snapshots.unresolved)};
 const choose=async(_raw,_scope,_id,page,q)=>{const x=structuredClone(page===1&&c.querySelector('[aria-label="PDF页 2 本人选择方向"]').value===''?snapshots.first:snapshots.chosen);assert.equal(q,page===1?3:2);return defer?new Promise(r=>resolve=()=>r(x)):x};
 const render=()=>act(async()=>root.render(createElement(scan.ResearchPdfScanContext.Provider,{value:recognize},createElement(scan.ResearchPdfChooseContext.Provider,{value:choose},createElement(ResearchOriginalForm,props)))));
 const change=(label,value)=>act(async()=>{const e=c.querySelector(`[aria-label="${label}"]`),p=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,String(value));e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});
 const wait=async()=>{for(let n=0;n<100&&c.querySelector('fieldset').disabled;n++)await act(async()=>new Promise(r=>setTimeout(r,10)));assert.equal(c.querySelector('fieldset').disabled,false,c.textContent)};
 const file=()=>act(async()=>{const e=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(e,'files',{configurable:true,value:[new File([raw],'synthetic.pdf')]});e.dispatchEvent(new window.Event('change',{bubbles:true}))});
 try{
  await render();assert.equal(c.querySelector('[aria-label="PDF读取方式"]').value,'text');await change('PDF读取方式','scan');assert.equal(c.querySelector('[aria-label="扫描PDF方向方式"]').value,'manual');await change('扫描PDF方向方式','automatic');await file();await wait();assert.deepEqual(calls,[true]);
  const check=()=>c.querySelector('[aria-label="本人已核对扫描PDF候选"]');assert.equal(check().disabled,true);await change('PDF页 1 本人选择方向',3);await wait();assert.equal(check().disabled,true);assert.equal(check().checked,false);await change('PDF页 2 本人选择方向',2);await wait();assert.equal(check().disabled,false);assert.equal(check().checked,false);
  await change('原报告UTC发布时间','1990-01-01T00:00');await act(async()=>check().click());await act(async()=>c.querySelector('button:last-of-type').click());await wait();assert.ok(prepared,c.textContent);authority=true;
  await change('PDF页 1 本人选择方向',3);await wait();assert.equal(check().checked,false);assert.equal(authority,false);
  defer=true;await change('PDF页 2 本人选择方向',2);props={...props,scope:{...original.scope,entity:'f'.repeat(32)}};await render();await act(async()=>resolve());await wait();assert.equal(check(),null);assert.equal(c.querySelector('[aria-label="原报告正文"]').value,'');
  defer=false;props={...props,scope:original.scope};await render();await file();await wait();authority=true;await change('扫描PDF方向方式','manual');assert.equal(authority,false);assert.equal(check(),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});
