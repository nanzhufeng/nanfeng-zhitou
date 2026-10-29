import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundOriginalArchive}=await loader.ssrLoadModule('/src/FundOriginalArchive.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
const snapshot=JSON.parse(readFileSync(new URL('../../../.runtime/g09-account-ocr-native-snapshot.json',import.meta.url),'utf8'));
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,label){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(e,label);assert.equal(e.disabled,false,label);await act(async()=>e.click())}
async function file(c,o,name){const e=c.querySelector('[aria-label="选择本地原报告文件"]');const bytes=Uint8Array.from(o.document);await act(async()=>{Object.defineProperty(e,'files',{configurable:true,value:[{name,size:bytes.length,arrayBuffer:async()=>bytes.buffer}]});e.dispatchEvent(new window.Event('change',{bubbles:true}))})}
async function waitFor(c,predicate){const deadline=Date.now()+3000;while(!predicate()&&Date.now()<deadline)await act(async()=>{await new Promise(setImmediate)});assert.ok(predicate(),c.textContent)}
async function completed(c){await waitFor(c,()=>c.textContent.includes('本地原报告已读取'))}
for(const format of ['png','jpeg','pdf'])test(`account ${format} uses exact Native candidate through normal archive UI and locks while recognizing`,async()=>{
 const o=snapshot.originals.find(o=>o.archive_extraction.format===format&&(format!=='pdf'||o.archive_extraction.pdf_scan));assert.ok(o);
 let resolveRecognition,locked=false,saved;const actions=[];
 const request=async q=>{actions.push(q);if(q.action==='fund_account_original_scope')return {fund_account_original_scope:snapshot.scope};
  if(q.action===(format==='pdf'?'fund_account_pdf_scan':'fund_account_image_ocr')){
   assert.deepEqual(q.scope,snapshot.scope);assert.deepEqual(q.document,o.document);assert.equal(q.language,'zh-Hans-CN');
   return new Promise(resolve=>{resolveRecognition=()=>{const x=structuredClone(o.archive_extraction);if(x.pdf_scan)x.pdf_scan.reviewed=false;else x.image_ocr.reviewed=false;resolve({research_image_ocr:x})}});
  }
  if(q.action==='fund_account_original_archive'){assert.equal(q.authorized,true);assert.deepEqual(q.original.scope,snapshot.scope);assert.equal(q.original.document_sha256,o.document_sha256);assert.deepEqual(q.original.document,o.document);assert.deepEqual(q.original.archive_extraction,o.archive_extraction);saved=q.original;return {fund_account_original:saved}}
  if(q.action==='fund_original_candidate'){assert.equal(q.profile_id,snapshot.scope.profile_id);assert.equal(q.original_id,saved.id);return {fund_account_original:saved}}
  throw Error(q.action);
 };
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{await act(async()=>root.render(h(FundOriginalArchive,{profileId:snapshot.scope.profile_id,accountReference:snapshot.scope.account_reference,disabled:false,request,onDirtyChange:()=>{},onLockedChange:v=>{locked=v}})));
  await click(c,'准备当前账户首份原件');if(format==='pdf')await change(c,'PDF读取方式','scan');
  await file(c,o,`account.${format==='jpeg'?'jpg':format}`);assert.ok(resolveRecognition);assert.equal(locked,true);assert.equal(c.querySelector('[aria-label="原件归属基金"]').disabled,true);
  await act(async()=>resolveRecognition());await completed(c);assert.equal(locked,false);await change(c,'原报告UTC发布时间','2020-01-01T00:00');
  const reviewed=c.querySelector(format==='pdf'?'[aria-label="本人已核对扫描PDF候选"]':'[aria-label="本人已核对图像OCR候选"]');assert.ok(reviewed);await act(async()=>reviewed.click());
  await click(c,'生成原报告待核对内容');await waitFor(c,()=>Boolean(c.querySelector('[aria-label="确认基金原件本地授权"]')));await act(async()=>c.querySelector('[aria-label="确认基金原件本地授权"]').click());await click(c,'保存基金加密原件');assert.ok(saved);assert.equal(actions.some(q=>q.action.startsWith('research_')),false);assert.equal(locked,false);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('account scan PDF explicit choices use account page candidates and retain the native frozen selection',async()=>{
 const snap=JSON.parse(readFileSync(new URL('../../../.runtime/g09-account-pdf-direction-native-snapshot.json',import.meta.url),'utf8'));let selected,saved;const actions=[];
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const request=async q=>{actions.push(q.action);assert.ok(!q.scope||JSON.stringify(q.scope)===JSON.stringify(snap.scope));
  if(q.action==='fund_account_original_scope')return {fund_account_original_scope:snap.scope};
  if(q.action==='fund_account_pdf_scan'){assert.equal(q.automatic,true);assert.deepEqual(q.document,snap.original.document);return {research_image_ocr:snap.unresolved}}
  if(q.action==='fund_account_pdf_choose'){assert.equal(q.candidate_id,snap.unresolved.pdf_scan.candidate_id);assert.equal(q.rotation_quarters,q.page_number===1?3:2);selected=q.page_number===1?snap.first:snap.selected;return {research_image_ocr:selected}}
  if(q.action==='fund_account_original_archive'){assert.deepEqual(q.original.archive_extraction,snap.original.archive_extraction);saved=q.original;return {fund_account_original:saved}}
  if(q.action==='fund_original_candidate')return {fund_account_original:saved};throw Error(q.action);
 };
 try{await act(async()=>root.render(h(FundOriginalArchive,{profileId:snap.scope.profile_id,accountReference:snap.scope.account_reference,disabled:false,request,onDirtyChange:()=>{},onLockedChange:()=>{}})));await click(c,'准备当前账户首份原件');await change(c,'原报告UTC发布时间','2020-01-01T00:00');await change(c,'PDF读取方式','scan');await change(c,'扫描PDF方向方式','automatic');await file(c,snap.original,'account-auto.pdf');await completed(c);
  assert.equal(c.querySelector('[aria-label="本人已核对扫描PDF候选"]').disabled,true);await change(c,'PDF页 1 本人选择方向','3');await waitFor(c,()=>Boolean(selected));assert.equal(c.querySelector('[aria-label="本人已核对扫描PDF候选"]').disabled,true);selected=null;await change(c,'PDF页 2 本人选择方向','2');await waitFor(c,()=>Boolean(selected)&&!c.querySelector('[aria-label="本人已核对扫描PDF候选"]').disabled);await act(async()=>c.querySelector('[aria-label="本人已核对扫描PDF候选"]').click());await click(c,'生成原报告待核对内容');await waitFor(c,()=>Boolean(c.querySelector('[aria-label="确认基金原件本地授权"]')));await act(async()=>c.querySelector('[aria-label="确认基金原件本地授权"]').click());await click(c,'保存基金加密原件');assert.ok(saved);assert.equal(actions.filter(a=>a==='fund_account_pdf_choose').length,2);assert.equal(actions.some(a=>a.startsWith('research_')),false)
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('changed account rejects late OCR UI result without a prepared archive',async()=>{
 const o=snapshot.originals.find(o=>o.archive_extraction.format==='png');let resolve;const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const props={profileId:snapshot.scope.profile_id,accountReference:snapshot.scope.account_reference,disabled:false,onDirtyChange:()=>{},onLockedChange:()=>{},request:async q=>q.action==='fund_account_original_scope'?{fund_account_original_scope:snapshot.scope}:new Promise(r=>{resolve=()=>{const x=structuredClone(o.archive_extraction);x.image_ocr.reviewed=false;r({research_image_ocr:x})}})};
 try{await act(async()=>root.render(h(FundOriginalArchive,{...props,key:'A'})));await click(c,'准备当前账户首份原件');await file(c,o,'account.png');await act(async()=>root.render(h(FundOriginalArchive,{...props,key:'B',profileId:'b'.repeat(32),accountReference:'c'.repeat(32)})));await act(async()=>resolve());assert.equal(c.querySelector('[aria-label="确认基金原件本地授权"]'),null);assert.equal(c.querySelector('[aria-label="本人已核对图像OCR候选"]'),null)}finally{await act(async()=>root.unmount());c.remove()}
});
test('normal FundPanel keeps every finance write disabled through account recognition and client integrity verification',async()=>{
 const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');const o=snapshot.originals.find(o=>o.archive_extraction.format==='png');let resolve;const actions=[];
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const request=async q=>{actions.push(q.action);if(q.action==='fund_view'||q.action==='fund_cancel')return {fund_view:snapshot.fund_view};if(q.action==='fund_account_original_scope')return {fund_account_original_scope:snapshot.scope};if(q.action==='fund_account_image_ocr')return new Promise(r=>{resolve=()=>{const x=structuredClone(o.archive_extraction);x.image_ocr.reviewed=false;r({research_image_ocr:x})}});throw Error(q.action)};
 const writesDisabled=()=>{assert.equal(c.querySelector('[aria-label="本地基金JSON"]').disabled,true);const config=[...c.querySelectorAll('button')].find(e=>e.textContent==='确认保存基金平台配置');assert.ok(config);assert.equal(config.disabled,true);assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,true)};
 try{await act(async()=>root.render(h(FundPanel,{readonly:false,request})));await change(c,'本地基金账户',snapshot.scope.account_reference);await click(c,'准备当前账户首份原件');await file(c,o,'account.png');assert.ok(resolve);writesDisabled();const count=actions.length;await act(async()=>resolve());writesDisabled();await completed(c);assert.equal(actions.length,count);assert.equal(actions.some(a=>a==='fund_confirm'||a==='fund_account_configure'||a==='fund_archive'),false)}finally{await act(async()=>root.unmount());c.remove()}
});
