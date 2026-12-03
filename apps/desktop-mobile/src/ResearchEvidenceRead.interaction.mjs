import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Original Native90 receipt is explicitly synthetic Android acceptance material.
const native=JSON.parse(readFileSync(new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8')).reopened.research_view;
const original=native.facts.find(row=>row.kind==='original').fact;
const frozen=JSON.stringify(native);
const text='Isolated Android version acceptance only.';
const window=new Window({url:'http://evidence-read.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.innerWidth=412;globalThis.innerHeight=1000;
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchEvidenceForm}=await server.ssrLoadModule('/src/ResearchEvidenceForm.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function flush(fn){await act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,20))})}
function select(host,id){const el=host.querySelector('[aria-label="证据原报告"]');act(()=>el.click());const option=document.querySelector('[role="option"][value="'+id+'"]');assert.ok(option,'actual source option');act(()=>option.click())}
async function input(host,label,value){const el=host.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await flush(()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new window.Event('input',{bubbles:true}))})}
function button(host,label){const el=[...host.querySelectorAll('button')].find(el=>el.textContent===label);assert.ok(el,label);return el}
async function mounted(run){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),prepared=[];
 const props={scope:native.scope,facts:native.facts,disabled:false,onEdit(){},onPrepared(value){prepared.push(value)}};
 const render=(facts=native.facts)=>root.render(h(ResearchEvidenceForm,{...props,facts}));
 try{await flush(()=>render());await run({host,prepared,render})}finally{await flush(()=>root.unmount());host.remove();assert.equal(JSON.stringify(native),frozen,'original Native90 fixture remains byte-equivalent')}
}

test('original Native90 read shows final text and exact selection without a normal process status',async()=>mounted(async({host,prepared})=>{
 select(host,original.id);
 // The real async read has started; its resolved value is still in the microtask queue.
 const pendingShowsProcess=/正在读取已归档原件与冻结正文和位置/.test(host.textContent);
 const pendingCanPrepare=!button(host,'生成证据待核对内容').disabled;
 await flush();
 assert.equal(host.querySelector('[aria-label="证据只读原文"]').value,text);
 assert.equal(host.querySelector('[aria-label="证据只读原文"]').readOnly,true);
 const textarea=host.querySelector('[aria-label="证据只读原文"]');
 await flush(()=>{textarea.focus();textarea.setSelectionRange(0,8);document.dispatchEvent(new window.Event('selectionchange',{bubbles:true}));textarea.dispatchEvent(new window.Event('mouseup',{bubbles:true}))});
 assert.equal(host.querySelector('[aria-label="证据选区预览"]').textContent,'Isolated');
 await input(host,'证据标题','Explicitly synthetic selection check');
 await input(host,'证据作者','Local acceptance');
 await input(host,'证据定位说明','Original first eight UTF-8 bytes');
 await flush(()=>button(host,'生成证据待核对内容').click());
 assert.equal(prepared.length,1);
 assert.equal(prepared[0].fact.original_report_id,original.id);
 assert.deepEqual(prepared[0].fact.document,original.document);
 assert.equal(prepared[0].fact.document_sha256,'14ce26ee795eafac1ddc255fdbf9682e1689d810a06fc1072b1f61d806465a1c');
 assert.deepEqual(prepared[0].fact.locator,{label:'Original first eight UTF-8 bytes',byte_start:0,byte_end:8});
 assert.equal(prepared[0].fact.source.archive,'隔离Android合成验收，不是公司财报');
 assert.equal(pendingCanPrepare,false,'preparation stays disabled until the original text is available');
 assert.equal(pendingShowsProcess,false,'normal source reads do not add a process status');
}));

test('a failed different source cannot reuse old text, and missing sources remain actionable',async()=>mounted(async({host,prepared,render})=>{
 select(host,original.id);await flush();assert.equal(host.querySelector('[aria-label="证据只读原文"]').value,text);
 // Explicit synthetic malformed source; never represented as a Native receipt.
 const invalid={kind:'original',fact:{...structuredClone(original),id:'f'.repeat(32),document:[255],canonical_source:{archive:'Explicit synthetic invalid UTF-8'}}};
 await flush(()=>render([...native.facts,invalid]));select(host,invalid.fact.id);await flush();
 assert.match(host.textContent,/正文不是有效UTF-8文本/);
 assert.equal(host.querySelector('[aria-label="证据只读原文"]'),null);
 assert.equal(button(host,'生成证据待核对内容').disabled,true);
 assert.equal(prepared.length,0);
 await flush(()=>render(native.facts));
 assert.match(host.textContent,/原报告当前缺失或不可读取/);
 assert.equal(host.querySelector('[aria-label="证据只读原文"]'),null);
 select(host,original.id);await flush();
 assert.equal(host.querySelector('[aria-label="证据只读原文"]').value,text);
 assert.doesNotMatch(host.textContent,/正文不是有效UTF-8文本|原报告当前缺失或不可读取/);
}));
