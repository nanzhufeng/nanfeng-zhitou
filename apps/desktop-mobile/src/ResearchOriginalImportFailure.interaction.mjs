import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://original-import.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const view={scope,facts:[],questions:[],evidence_fingerprints:{},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[]}};
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,label){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(e,label);assert.equal(e.disabled,false,label);await act(async()=>{e.click();await new Promise(r=>setTimeout(r,15))})}
async function selectFile(c,file){const e=c.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(e,'files',{value:[file],configurable:true});await act(async()=>{e.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,25))})}
function file(name,text){const bytes=new TextEncoder().encode(text);return {name,size:bytes.length,arrayBuffer:async()=>bytes.buffer}}
const failedFile={name:'replacement.txt',size:12,arrayBuffer:async()=>{throw Error('synthetic file read rejected')}};
async function mount(component){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);await act(async()=>root.render(component));return {c,close:async()=>{await act(async()=>root.unmount());c.remove()}}}

test('private production research retains manual original and UTC date after replacement file read fails',async()=>{
 const calls=[];const x=await mount(h(ResearchPanel,{readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'LOCAL',name:'合成研究公司'}],request:async op=>{calls.push(op);assert.equal(op.action,'research_view');return {research_view:structuredClone(view)}}}));
 try{
  await change(x.c,'研究证券',scope.entity);await click(x.c,'新建研究');
  await change(x.c,'原报告来源','本人保留的报告');await change(x.c,'原报告UTC发布时间','2026-11-01T01:30');await change(x.c,'原报告正文','收入10，成本8；待本人核对。');
  await click(x.c,'生成原报告待核对内容');assert.ok(x.c.querySelector('[aria-label="研究事实 JSON"]').value);
  await selectFile(x.c,failedFile);assert.match(x.c.textContent,/synthetic file read rejected/);
  assert.equal(x.c.querySelector('[aria-label="原报告正文"]').value,'收入10，成本8；待本人核对。');
  assert.equal(x.c.querySelector('[aria-label="原报告来源"]').value,'本人保留的报告');
  assert.equal(x.c.querySelector('[aria-label="原报告UTC发布时间"]').value,'2026-11-01T01:30');
  assert.equal(x.c.querySelector('[aria-label="研究事实 JSON"]').value,'','replacement attempt still revokes old prepared fact and authorization');
  await click(x.c,'生成原报告待核对内容');const fact=JSON.parse(x.c.querySelector('[aria-label="研究事实 JSON"]').value).fact;
  assert.equal(new TextDecoder().decode(Uint8Array.from(fact.document)),'收入10，成本8；待本人核对。');
  assert.equal(calls.some(op=>op.action==='research_save'),false);
 }finally{await x.close()}
});

test('shared fund original keeps the previously imported bytes on failed replacement and accepts the next explicit file',async()=>{
 const prepared=[];const x=await mount(h(ResearchOriginalForm,{scope:{owner:scope.owner,platform:'southern',account_reference:'4'.repeat(32),profile_id:'5'.repeat(32)},purpose:'fund',disabled:false,onPrepared:v=>prepared.push(v),onEdit:()=>{}}));
 try{
  await change(x.c,'原报告UTC发布时间','2026-11-01T01:30');await selectFile(x.c,file('first.txt','原基金报告，原字节保留。'));
  const source=x.c.querySelector('[aria-label="原报告来源"]').value;
  await selectFile(x.c,failedFile);assert.match(x.c.textContent,/synthetic file read rejected/);
  assert.equal(x.c.querySelector('[aria-label="原报告正文"]').value,'原基金报告，原字节保留。');assert.equal(x.c.querySelector('[aria-label="原报告来源"]').value,source);
  await click(x.c,'生成原报告待核对内容');assert.equal(new TextDecoder().decode(Uint8Array.from(prepared.at(-1).fact.document)),'原基金报告，原字节保留。');
  await selectFile(x.c,file('second.txt','本人新选报告。'));await click(x.c,'生成原报告待核对内容');
  assert.equal(new TextDecoder().decode(Uint8Array.from(prepared.at(-1).fact.document)),'本人新选报告。');assert.notEqual(prepared.at(-1).fact.canonical_source.archive,source);
 }finally{await x.close()}
});

test('ordinary original also preserves manual input when the selected file is rejected',async()=>{
 const x=await mount(h(ResearchOriginalForm,{scope,ordinaryDraft:true,disabled:false,onPrepared:()=>{},onEdit:()=>{}}));
 try{await change(x.c,'原报告来源','普通本地原文');await change(x.c,'原报告正文','保留普通原文。');await selectFile(x.c,failedFile);assert.equal(x.c.querySelector('[aria-label="原报告正文"]').value,'保留普通原文。');assert.equal(x.c.querySelector('[aria-label="原报告来源"]').value,'普通本地原文')}finally{await x.close()}
});

for(const ordinaryDraft of [false,true])test(`failed image replacement preserves the unrecognized ${ordinaryDraft?'ordinary':'private'} original preview and its edits`,async()=>{
 const x=await mount(h(ResearchOriginalForm,{scope,ordinaryDraft,disabled:false,onPrepared:()=>{},onEdit:()=>{}}));
 try{
  await change(x.c,'原报告来源类型','url');await change(x.c,'图像OCR裁切','rectification');
  const bytes=Uint8Array.from(Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aP+0AAAAASUVORK5CYII=','base64'));
  await selectFile(x.c,{name:'original.png',size:bytes.length,arrayBuffer:async()=>bytes.buffer});
  const preview=x.c.querySelector('[aria-label="单图透视原图预览"]');assert.ok(preview,'successful original preview');
  assert.equal(x.c.querySelector('[aria-label="原报告来源类型"]').value,'archive','successful local preview replaces URL mode');
  await change(x.c,'透视输出宽','2');const dimensions=preview.textContent;await selectFile(x.c,failedFile);
  assert.equal(x.c.querySelector('[aria-label="单图透视原图预览"]')?.textContent,dimensions,'failed replacement cannot discard the previous actual image preview');
  assert.equal(x.c.querySelector('[aria-label="透视输出宽"]').value,'2');
 }finally{await x.close()}
});
