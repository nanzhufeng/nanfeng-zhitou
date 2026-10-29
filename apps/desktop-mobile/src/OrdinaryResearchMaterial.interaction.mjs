import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {deflateRawSync} from 'node:zlib';
import {createHash} from 'node:crypto';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const window=new Window({url:'http://ordinary-material.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
globalThis.DOMParser=window.DOMParser;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
const {ordinaryResearchMaterialClient}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
const {OrdinaryResearchMaterialContext,materialAttachment,materialBytes}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
const {ResearchImageContext}=await server.ssrLoadModule('/src/researchImage.ts');
const {ResearchPdfScanContext}=await server.ssrLoadModule('/src/researchPdfScan.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
async function tick(){await act(async()=>{await new Promise(r=>setTimeout(r,20))})}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const p=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});await tick()}
async function click(host,label){const e=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(e,label);assert.equal(e.disabled,false);await act(async()=>e.click());await tick()}
async function authorize(host){const label=[...host.querySelectorAll('label')].find(e=>e.textContent.includes('确认有本地存储展示权限'));assert.ok(label);await act(async()=>label.querySelector('input').click());await tick()}
async function selectFile(host,file){const e=host.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(e,'files',{value:[file],configurable:true});await act(async()=>e.dispatchEvent(new Event('change',{bubbles:true})));await tick();await tick()}
async function idle(host){for(let n=0;n<100&&host.querySelector('fieldset')?.disabled;n++)await tick();assert.equal(host.querySelector('fieldset')?.disabled,false)}
function file(name,bytes){return {name,size:bytes.length,arrayBuffer:async()=>bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength)}}
async function harness(view,save,namespace='guest'){
 let writes=0,uncertain=false;window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,namespace);const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:structuredClone(view)};assert.equal(op.action,'research_save');writes++;return save(op.fact);}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>root.render(h(OrdinaryResearch,{namespace,entries:[security],onDraftChange:()=>{},onUncertainChange:v=>{uncertain=v},onWatchlist:()=>{}}));
 await act(async()=>render());await tick();await change(host,'研究证券',view.scope.entity);const candidate=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);
 return {host,writes:()=>writes,uncertain:()=>uncertain,rebuild:async()=>{await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick()},close:async()=>{await act(async()=>root.unmount());host.remove();window.localStorage.clear()}};
}
test('ordinary original bytes and evidence editing survive rebuild, explicit saves preserve frozen research',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view),frozen=structuredClone(view.report.publications);let writes=0;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:structuredClone(view)};assert.equal(op.action,'research_save');assert.equal(op.authorized,true);writes++;view.facts.push(structuredClone(op.fact));return {};}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onWatchlist:()=>{}}));
 const rebuild=async()=>{await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick()};
 try{
  await act(async()=>render());await tick();await change(host,'研究证券',view.scope.entity);const candidate=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);
  await change(host,'原报告来源','Ordinary public source');await change(host,'原报告UTC发布时间','2026-10-01T12:00');await change(host,'原报告正文','完整未提交原文：收入10，成本8。\n第二段独立原材料。');
  await rebuild();assert.equal(host.querySelector('[aria-label="原报告正文"]')?.value,'完整未提交原文：收入10，成本8。\n第二段独立原材料。','original full body must survive the real ordinary consumer rebuild');assert.equal(writes,0);
  const prepare=[...host.querySelectorAll('button')].find(e=>e.textContent.includes('生成原报告'));assert.ok(prepare);await act(async()=>prepare.click());await tick();
  await authorize(host);await click(host,'保存研究事实');assert.equal(writes,1);
  const original=view.facts.at(-1);assert.equal(original.kind,'original');assert.equal(new TextDecoder().decode(Uint8Array.from(original.fact.document)),'完整未提交原文：收入10，成本8。\n第二段独立原材料。');
  await change(host,'证据原报告',original.fact.id);await click(host,'采用原报告全文');await change(host,'证据标题','本人尚未保存的完整证据');await change(host,'证据作者','Public author');await change(host,'证据定位说明','全文两段');await change(host,'证据类型','author_opinion');
  const storedEvidence=await ordinaryResearchMaterialClient('guest').request(view.scope,'evidence');assert.equal(storedEvidence.snapshot?.input.title,'本人尚未保存的完整证据','consumer evidence input must reach public ordinary storage');
  await rebuild();assert.equal(host.querySelector('[aria-label="证据标题"]')?.value,'本人尚未保存的完整证据',[...host.querySelectorAll('[role="status"]')].map(e=>e.textContent).join(' | '));assert.equal(host.querySelector('[aria-label="证据原报告"]').value,original.fact.id);assert.equal(host.querySelector('[aria-label="证据定位说明"]').value,'全文两段');assert.equal(host.querySelector('[aria-label="证据类型"]').value,'author_opinion');assert.equal(writes,1);
  await click(host,'生成证据待核对内容');await authorize(host);await click(host,'保存研究事实');assert.equal(writes,2);assert.equal(view.facts.at(-1).fact.original_report_id,original.fact.id);assert.equal(new TextDecoder().decode(Uint8Array.from(view.facts.at(-1).fact.document)),'完整未提交原文：收入10，成本8。\n第二段独立原材料。');
  await rebuild();assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(host.querySelector('[aria-label="证据标题"]').value,'');assert.deepEqual(view.report.publications,frozen);assert.equal(writes,2);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear()}
});
test('actual DOCX original bytes survive rebuild and require explicit fresh local parsing before archive',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view),run=await harness(view,async fact=>{view.facts.push(structuredClone(fact));return {}});
 const {crc32}=await server.ssrLoadModule('/src/researchDocx.ts');const fixtureSource=readFileSync('src/researchDocx.contract.mjs','utf8');const fn=fixtureSource.slice(fixtureSource.indexOf('export function docxFixture'),fixtureSource.indexOf("test('stored")).replace('export ','');const fixture=new Function('Buffer','deflateRawSync','crc32','ns',fn+';return docxFixture')(Buffer,deflateRawSync,crc32,'http://schemas.openxmlformats.org/wordprocessingml/2006/main');const bytes=Uint8Array.from(fixture('<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>独立DOCX原件正文。收入10成本8。</w:t></w:r></w:p></w:body></w:document>'));
 try{
  await change(run.host,'原报告UTC发布时间','2026-10-01T12:00');await selectFile(run.host,file('public-source.docx',bytes));
  assert.ok(run.host.querySelector('[aria-label="原报告正文"]').value.includes('独立DOCX原件正文'));
  await run.rebuild();const stored=await ordinaryResearchMaterialClient('guest').request(view.scope,'original');assert.deepEqual(materialBytes(stored.snapshot.input.attachment),bytes);assert.equal(run.writes(),0);
  await click(run.host,'生成原报告待核对内容');assert.ok(run.host.textContent.includes('请先明确重新读取恢复的原件'));assert.equal(run.host.querySelector('[aria-label="研究事实 JSON"]').value,'');
  await click(run.host,'重新读取恢复的原件');await click(run.host,'生成原报告待核对内容');await authorize(run.host);await click(run.host,'保存研究事实');assert.equal(run.writes(),1);assert.deepEqual(Uint8Array.from(view.facts.at(-1).fact.document),bytes);
  await run.rebuild();assert.equal((await ordinaryResearchMaterialClient('guest').request(view.scope,'original')).snapshot,null);assert.equal(run.host.querySelector('[aria-label="原报告正文"]').value,'');
 }finally{await run.close()}
});
for(const kind of ['original','evidence'])for(const committed of [true,false])test(`${kind} unknown rebuild retains original id, checks exact fact and never replays`,async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view),frozen=structuredClone(view.report.publications);let saved;
 const run=await harness(view,async fact=>{saved=structuredClone(fact);if(committed)view.facts.push(structuredClone(fact));throw Error('Synthetic outcome unknown')});
 try{
  if(kind==='original'){await change(run.host,'原报告来源','Public unknown source');await change(run.host,'原报告UTC发布时间','2026-10-01T12:00');await change(run.host,'原报告正文','完整未决原报告正文。');await click(run.host,'生成原报告待核对内容');}
  else{await change(run.host,'证据原报告',view.facts.find(f=>f.kind==='original').fact.id);await click(run.host,'采用原报告全文');await change(run.host,'证据标题','未决完整证据');await change(run.host,'证据作者','Public author');await click(run.host,'生成证据待核对内容');}
  await authorize(run.host);await click(run.host,'保存研究事实');assert.equal(run.writes(),1);assert.equal(run.uncertain(),true);const id=saved.fact.id;
  await run.rebuild();assert.equal(run.writes(),1);assert.equal(run.uncertain(),true);assert.equal(run.host.querySelector('[aria-label="研究事实 JSON"]').value,'');
  if(committed){const row=view.facts.find(f=>f.fact.id===id);const good=structuredClone(row.fact);row.fact.collected_ms++;await click(run.host,'核对研究事实保存状态');assert.equal(run.uncertain(),true);assert.ok(run.host.textContent.includes('内容不匹配'));row.fact=good;}
  await click(run.host,'核对研究事实保存状态');assert.equal(run.uncertain(),false);assert.equal(run.writes(),1);
  const receipt=await ordinaryResearchMaterialClient('guest').request(view.scope,kind);
  if(committed)assert.equal(receipt.snapshot,null);
  else{assert.equal(receipt.snapshot.retry_id,id);assert.equal(receipt.snapshot.pending,null);await run.rebuild();assert.equal(run.uncertain(),false);await click(run.host,kind==='original'?'生成原报告待核对内容':'生成证据待核对内容');assert.equal(JSON.parse(run.host.querySelector('[aria-label="研究事实 JSON"]').value).fact.id,id);await click(run.host,kind==='original'?'丢弃普通原件草稿':'丢弃普通证据草稿');assert.equal((await ordinaryResearchMaterialClient('guest').request(view.scope,kind)).snapshot,null);}
  assert.deepEqual(view.report.publications,frozen);
 }finally{await run.close()}
});
test('material scope order, corrupt bytes, capacity, stale writers and namespaces preserve stored input',async()=>{
 window.localStorage.clear();const client=ordinaryResearchMaterialClient('guest'),scope=actual.ready.research_view.scope,reordered={entity:scope.entity,owner:scope.owner,catalog:scope.catalog},attachment=await materialAttachment(file('public.txt',new TextEncoder().encode('完整实际材料')));
 const snapshot={version:1,kind:'original',input:{sourceKind:'archive',source:'public',publishedUtc:'',text:'完整实际材料',attachment},refs:{},retry_id:null,pending:null};const key='nanfeng.ordinary-research-materials.v1:guest';
 try{
  const first=await client.request(scope,'original',0,snapshot);assert.deepEqual((await client.request(reordered,'original')).snapshot,snapshot);const baseline=window.localStorage.getItem(key);
  const parsed=JSON.parse(baseline);parsed.records.push({...parsed.records[0],scope:reordered});window.localStorage.setItem(key,JSON.stringify(parsed));await assert.rejects(client.request(scope,'original'),/范围重复/);assert.equal(JSON.parse(window.localStorage.getItem(key)).records.length,2);window.localStorage.setItem(key,baseline);
  const bad=structuredClone(snapshot);bad.input.attachment.data=btoa('changed');await assert.rejects(client.request(scope,'original',first.revision,bad),/字节或指纹/);assert.equal(window.localStorage.getItem(key),baseline);
  for(const mutate of [v=>v.input.access_id='forbidden',v=>v.pending={id:'a'.repeat(32),kind:'original',fingerprint:'b'.repeat(64),authorized:true},v=>v.input.attachment.name='../invalid\0.txt',v=>v.version=2,v=>v.input.text='x'.repeat(1048577)]){const invalid=structuredClone(snapshot);mutate(invalid);await assert.rejects(client.request(scope,'original',first.revision,invalid));assert.equal(window.localStorage.getItem(key),baseline);}
  await client.request(reordered,'original',first.revision,null);await assert.rejects(client.request(scope,'original',first.revision,snapshot),/版本冲突/);assert.equal((await ordinaryResearchMaterialClient('other').request(scope,'original')).snapshot,null);
  for(let n=0;n<32;n++){const s={...scope,entity:n.toString(16).padStart(32,'0')},old=await client.request(s,'original');await client.request(s,'original',old.revision,{...snapshot,input:{...snapshot.input,attachment:null}})}const full=window.localStorage.getItem(key);const other={...scope,entity:'f'.repeat(32)},old=await client.request(other,'original');await assert.rejects(client.request(other,'original',old.revision,snapshot),/数量或容量/);assert.equal(window.localStorage.getItem(key),full);
 }finally{window.localStorage.clear()}
});
test('ordinary storage quota failure keeps new body and previous bytes; explicit reread does not replace edits',async()=>{
 window.localStorage.clear();const run=await harness(structuredClone(actual.ready.research_view),async()=>{throw Error('No business write expected')});const storage=window.localStorage,originalSet=storage.setItem;
 try{
  await change(run.host,'原报告来源','Public source');await change(run.host,'原报告正文','已存旧正文');const key='nanfeng.ordinary-research-materials.v1:guest',before=storage.getItem(key);
  Object.defineProperty(window,'localStorage',{configurable:true,value:{getItem:k=>storage.getItem(k),setItem:(key,value)=>{if(key.includes('ordinary-research-materials'))throw Error('Synthetic WebView quota unavailable');storage.setItem(key,value)}}});
  await change(run.host,'原报告正文','应保留的新正文');assert.ok(run.host.textContent.includes('保存失败'));assert.equal(storage.getItem(key),before);assert.equal(run.host.querySelector('[aria-label="原报告正文"]').value,'应保留的新正文');
  Object.defineProperty(window,'localStorage',{configurable:true,value:storage});await click(run.host,'重读普通原件草稿');await tick();assert.equal(run.host.querySelector('[aria-label="原报告正文"]').value,'应保留的新正文');const receipt=await ordinaryResearchMaterialClient('guest').request(actual.ready.research_view.scope,'original');assert.equal(receipt.snapshot.input.text,'应保留的新正文');assert.equal(run.writes(),0);
  await click(run.host,'丢弃普通原件草稿');await run.rebuild();assert.equal(run.host.querySelector('[aria-label="原报告正文"]').value,'');
 }finally{Object.defineProperty(window,'localStorage',{configurable:true,value:storage});await run.close()}
});
test('material checkpoint write succeeded but its readback failed: original id reconciliation releases unknown without sending business',async()=>{
 window.localStorage.clear();const run=await harness(structuredClone(actual.ready.research_view),async()=>{throw Error('No business write allowed')});const storage=window.localStorage,oldSet=storage.setItem,oldGet=storage.getItem;let fail=false;
 try{
  await change(run.host,'原报告来源','Public pending source');await change(run.host,'原报告UTC发布时间','2026-10-01T12:00');await change(run.host,'原报告正文','未发送的完整原文');await click(run.host,'生成原报告待核对内容');
  Object.defineProperty(window,'localStorage',{configurable:true,value:{setItem:(key,value)=>{storage.setItem(key,value);if(key.includes('ordinary-research-materials')&&JSON.parse(value).records.some(r=>r.snapshot.pending!==null))fail=true},getItem:key=>{if(fail&&key.includes('ordinary-research-materials')){fail=false;throw Error('Synthetic exact readback failed')}return storage.getItem(key)}}});
  await authorize(run.host);await click(run.host,'保存研究事实');assert.equal(run.writes(),0);assert.equal(run.uncertain(),true);
  Object.defineProperty(window,'localStorage',{configurable:true,value:storage});await click(run.host,'核对研究事实保存状态');assert.equal(run.uncertain(),false);assert.equal(run.host.querySelector('[aria-label="原报告正文"]').value,'未发送的完整原文');await click(run.host,'丢弃普通原件草稿');assert.equal((await ordinaryResearchMaterialClient('guest').request(actual.ready.research_view.scope,'original')).snapshot,null);
 }finally{Object.defineProperty(window,'localStorage',{configurable:true,value:storage});await run.close()}
});
test('changed or missing archived source cannot silently rebind restored evidence',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view),run=await harness(view,async()=>{throw Error('No business write expected')});
 try{
  const original=view.facts.find(f=>f.kind==='original');await change(run.host,'证据原报告',original.fact.id);await click(run.host,'采用原报告全文');await change(run.host,'证据标题','保留的证据正文含义');await change(run.host,'证据作者','Public author');
  original.fact.collected_ms++;await run.rebuild();assert.equal(run.host.querySelector('[aria-label="证据标题"]').value,'保留的证据正文含义');await click(run.host,'生成证据待核对内容');assert.ok(run.host.textContent.includes('已缺失／改变'));assert.equal(run.host.querySelector('[aria-label="研究事实 JSON"]').value,'');assert.equal(run.writes(),0);
  view.facts=view.facts.filter(f=>f!==original);await run.rebuild();assert.equal(run.host.querySelector('[aria-label="证据标题"]').value,'保留的证据正文含义');assert.equal([...run.host.querySelectorAll('button')].find(b=>b.textContent==='生成证据待核对内容').disabled,true);await click(run.host,'丢弃普通证据草稿');assert.equal((await ordinaryResearchMaterialClient('guest').request(view.scope,'evidence')).snapshot,null);
 }finally{await run.close()}
});
test('late initial material read preserves newer input and cannot restore another namespace',async()=>{
 window.localStorage.clear();const scope=actual.ready.research_view.scope,client=ordinaryResearchMaterialClient('guest');const input={sourceKind:'archive',source:'Public late source',publishedUtc:'',text:'旧本机正文',attachment:null};await client.request(scope,'original',0,{version:1,kind:'original',input,refs:{},retry_id:null,pending:null});let release;
 const delayed={namespace:'guest',request:async(...args)=>{const receipt=await client.request(...args);await new Promise(resolve=>{release=()=>resolve()});return receipt}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const render=client=>root.render(h(OrdinaryResearchMaterialContext.Provider,{value:client},h(ResearchOriginalForm,{scope,ordinaryDraft:true,disabled:false,onPrepared:()=>{},onEdit:()=>{}})));
 try{
  await act(async()=>render(delayed));await tick();await change(host,'原报告正文','读回前的新输入');await act(async()=>release());await tick();assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'读回前的新输入');assert.ok(host.textContent.includes('读取期间已输入新内容'));
  await act(async()=>render(ordinaryResearchMaterialClient('other')));await tick();assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'');assert.equal((await ordinaryResearchMaterialClient('other').request(scope,'original')).snapshot,null);assert.equal((await client.request(scope,'original')).snapshot.input.text,'旧本机正文');
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear()}
});
test('namespace byte limit and persisted attachment corruption fail without deleting prior actual bytes',async()=>{
 window.localStorage.clear();const scope=actual.ready.research_view.scope,client=ordinaryResearchMaterialClient('guest'),attachment=await materialAttachment(file('bounded-public.txt',new Uint8Array(1048576).fill(97)));
 const snapshot={version:1,kind:'original',input:{sourceKind:'archive',source:'Public bounded source',publishedUtc:'',text:'b'.repeat(262144),attachment},refs:{},retry_id:null,pending:null},key='nanfeng.ordinary-research-materials.v1:guest';
 try{
  const s1={...scope,entity:'b'.repeat(32)},s2={...scope,entity:'c'.repeat(32)},s3={...scope,entity:'d'.repeat(32)};
  for(const s of [s1,s2]){const before=await client.request(s,'original');await client.request(s,'original',before.revision,snapshot)}const baseline=window.localStorage.getItem(key),old=await client.request(s3,'original');await assert.rejects(client.request(s3,'original',old.revision,snapshot),/容量/);assert.equal(window.localStorage.getItem(key),baseline);
  const broken=JSON.parse(baseline);broken.records[0].snapshot.input.attachment.sha256='0'.repeat(64);const corrupt=JSON.stringify(broken);window.localStorage.setItem(key,corrupt);await assert.rejects(client.request(s1,'original'),/字节或指纹/);assert.equal(window.localStorage.getItem(key),corrupt);
 }finally{window.localStorage.clear()}
});
for(const format of ['png','pdf'])test(`${format} restores actual bytes but not OCR session, preview or review; explicit reread failure preserves new input`,async()=>{
 window.localStorage.clear();const scope=actual.ready.research_view.scope,client=ordinaryResearchMaterialClient('guest');let calls=0,failing=false,output,raw;
 if(format==='png'){
  raw=Uint8Array.from(readFileSync('../../.runtime/g11-synthetic-research.png'));const text='合成原图';output={format:'png',parser_version:'windows-media-ocr-png-v1',text,text_sha256:createHash('sha256').update(text).digest('hex'),paragraphs:[{number:1,byte_start:0,byte_end:Buffer.byteLength(text)}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text,bounds:[10,10,300,100]}]}};
 }else{const first=JSON.parse(readFileSync('../../.runtime/g11-scan-archive-native-snapshots.json','utf8'))[0].original;raw=Uint8Array.from(first.document);output=structuredClone(first.archive_extraction);output.pdf_scan.reviewed=false;}
 const recognize=async()=>{calls++;if(failing)throw Error('Synthetic local OCR unavailable');return structuredClone(output)};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>root.render(h(OrdinaryResearchMaterialContext.Provider,{value:client},h((format==='png'?ResearchImageContext:ResearchPdfScanContext).Provider,{value:recognize},h(ResearchOriginalForm,{scope,ordinaryDraft:true,disabled:false,onEdit:()=>{},onPrepared:()=>{throw Error('No business preparation expected')}}))));
 try{
  await act(async()=>render());await tick();if(format==='pdf'){await change(host,'PDF读取方式','scan');await change(host,'图像OCR语言',output.pdf_scan.language);}await selectFile(host,file('public-material.'+format,raw));await idle(host);assert.equal(calls,1);const label=format==='png'?'本人已核对图像OCR候选':'本人已核对扫描PDF候选';assert.ok(host.querySelector(`[aria-label="${label}"]`),[...host.querySelectorAll('[role="status"]')].map(e=>e.textContent).join(' | '));await act(async()=>host.querySelector(`[aria-label="${label}"]`).click());await tick();
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();assert.equal(calls,1);assert.equal(host.querySelector(`[aria-label="${label}"]`),null);const receipt=await client.request(scope,'original');assert.deepEqual(materialBytes(receipt.snapshot.input.attachment),raw);const serialized=JSON.stringify(receipt.snapshot);assert.equal(serialized.includes('candidate_id'),false);assert.equal(serialized.includes('reviewed'),false);assert.equal(serialized.includes('preview'),false);
  if(format==='pdf'){await change(host,'PDF读取方式','scan');await change(host,'图像OCR语言',output.pdf_scan.language);}await change(host,'原报告正文','本人重建后的新核对内容');failing=true;await click(host,'重新读取恢复的原件');await idle(host);assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'本人重建后的新核对内容');assert.ok(host.textContent.includes('Synthetic local OCR unavailable'));assert.deepEqual(materialBytes((await client.request(scope,'original')).snapshot.input.attachment),raw);
  failing=false;await click(host,'重新读取恢复的原件');await idle(host);assert.equal(calls,3);assert.equal(host.querySelector(`[aria-label="${label}"]`).checked,false);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear()}
});
