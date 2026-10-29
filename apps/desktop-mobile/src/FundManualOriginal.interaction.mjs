import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {webcrypto} from 'node:crypto';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFileSync} from 'node:fs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ManualFundTranscription}=await server.ssrLoadModule('/src/ManualFundTranscription.tsx');
const {FundOriginalEvidence}=await server.ssrLoadModule('/src/FundOriginalEvidence.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const original={id:'original-one',document:Array.from(new TextEncoder().encode('synthetic fund original')),published_ms:10,collected_ms:20,canonical_source:{archive:'synthetic-statement.txt'}};
original.document_sha256=Buffer.from(await webcrypto.subtle.digest('SHA-256',new Uint8Array(original.document))).toString('hex');
const row={id:original.id,sha256:original.document_sha256,label:'synthetic-statement.txt',format:'text',published_ms:10,collected_ms:20};
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){await act(async()=>{const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);e.click()})}
async function openBody(c){await act(async()=>{const d=c.querySelector('[aria-label="研究正文 original-one"]');assert.ok(d);d.open=true;d.dispatchEvent(new window.Event('toggle'))})}
test('manual source selection pages without internal ID entry, revokes review and preserves failed draft',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let saved=false,calls=0,wire;const offsets=[];
 try{
  await act(async()=>root.render(h(ManualFundTranscription,{profileId:'profile',accountReference:'account A',enabled:true,busy:false,onOriginals:async offset=>{offsets.push(offset);return offset===0?{rows:[],next_offset:50}:{rows:[row],next_offset:null}},onReadOriginal:async()=>original,onArchive:async(name,raw)=>{calls++;wire=JSON.parse(new TextDecoder().decode(new Uint8Array(raw)));return saved}})));
  for(const [label,value] of [['抄录基金标识','SYN001'],['抄录基金份额','10'],['抄录基金净值','2'],['抄录份额截止','2020-01-02'],['抄录净值日期','2020-01-01'],['抄录披露日期','2020-01-03'],['抄录原件来源','line 1']])await change(c,label,value);
  await act(async()=>c.querySelector('[aria-label="关联已归档基金原件"]').click());await click(c,'读取本人已归档原件');assert.match(c.textContent,/尚有后续记录/);await click(c,'读取更多已归档原件');assert.deepEqual(offsets,[0,50]);
  await change(c,'抄录已归档原件',row.id);await click(c,'查看抄录关联原件');assert.match(c.textContent,/synthetic fund original/);await click(c,'返回基金手工抄录');assert.equal(c.querySelector('[aria-label="抄录归档原件ID"]'),null);
  const checkboxes=()=>[...c.querySelectorAll('input[type="checkbox"]')];await act(async()=>{checkboxes().at(-2).click();checkboxes().at(-1).click()});await change(c,'抄录原件来源','line 1 revised');assert.equal(checkboxes().at(-1).checked,false);
  await act(async()=>checkboxes().at(-1).click());await click(c,'归档并预览手工抄录');assert.equal(calls,1);assert.equal(wire.version,3);assert.deepEqual(wire.original_reference,{original_id:row.id,original_sha256:row.sha256,account_reference:'account A',locator:'line 1 revised',reviewed:true});assert.equal(c.querySelector('[aria-label="抄录基金份额"]').value,'10');
  saved=true;await click(c,'归档并预览手工抄录');assert.equal(c.querySelector('[aria-label="抄录基金份额"]').value,'');
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('late original inventory from previous profile cannot restore its selection',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve;
 const props={enabled:true,busy:false,onArchive:async()=>false,onOriginals:()=>new Promise(r=>resolve=r)};
 try{await act(async()=>root.render(h(ManualFundTranscription,{...props,profileId:'A',accountReference:'A'})));await act(async()=>c.querySelector('[aria-label="关联已归档基金原件"]').click());await click(c,'读取本人已归档原件');await act(async()=>root.render(h(ManualFundTranscription,{...props,profileId:'B',accountReference:'B'})));await act(async()=>resolve({rows:[row],next_offset:null}));assert.equal(c.querySelector('[aria-label="抄录已归档原件"]'),null);assert.equal(c.textContent.includes('synthetic-statement.txt'),false)}finally{await act(async()=>root.unmount());c.remove()}
});
test('saved evidence rejects a different original, allows reread and discards responses after closing',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let wrong=true,resolve,calls=0;
 const file={id:'file',raw_sha256:'file-hash',parsed:{original_reference:{original_id:row.id,original_sha256:row.sha256,account_reference:'A',locator:'line 1'}}};
 const request=async()=>{calls++;if(calls===3)return new Promise(r=>resolve=r);return {fund_original:wrong?{...original,id:'different'}:original}};
 const toggle=async open=>act(async()=>{const d=c.querySelector('details');d.open=open;d.dispatchEvent(new window.Event('toggle'))});
 try{await act(async()=>root.render(h(FundOriginalEvidence,{file,request})));await toggle(true);assert.match(c.textContent,/未返回本次抄录关联的精确原件/);await toggle(false);wrong=false;await toggle(true);await openBody(c);assert.match(c.textContent,/synthetic fund original/);await toggle(false);await toggle(true);await toggle(false);await act(async()=>resolve({fund_original:original}));assert.equal(c.textContent.includes('synthetic fund original'),false)}finally{await act(async()=>root.unmount());c.remove()}
});
if(process.env.NANFENG_FUND_ORIGINAL_SNAPSHOT){
 const snapshot=JSON.parse(readFileSync(process.env.NANFENG_FUND_ORIGINAL_SNAPSHOT,'utf8'));
 test('authenticated Native confirmed source binds the exact archived original into the normal reader',async()=>{
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
  const file=snapshot.fund_view.files.find(row=>row.receipt&&row.file.parsed?.original_reference).file;
  assert.equal(file.parsed.original_reference.original_id,snapshot.original.id);
  try{await act(async()=>root.render(h(FundOriginalEvidence,{file,request:async o=>{assert.equal(o.action,'fund_original');assert.equal(o.file_id,file.id);return {fund_original:snapshot.original}}})));await act(async()=>{const d=c.querySelector('details');d.open=true;d.dispatchEvent(new window.Event('toggle'))});await act(async()=>{const d=c.querySelector(`[aria-label="研究正文 ${snapshot.original.id}"]`);assert.ok(d);d.open=true;d.dispatchEvent(new window.Event('toggle'))});assert.match(c.textContent,/synthetic original fund statement; not official/);assert.match(c.textContent,/不证明平台认证/)}finally{await act(async()=>root.unmount());c.remove()}
 });
}
