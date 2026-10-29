import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFile} from 'node:fs/promises';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchArchiveTradeTable}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const fields=['reference','symbol','venue','currency','side','quantity','price','fee','tax','trade_utc','settlement_utc','description','gross'];
const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);
const row='R9 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 新交易 25';
const rule={id:'1'.repeat(64),owner:scope.owner,source_id:'本人机构A',institution:'本人映射',version:'v1',columns:fields,saved_by:scope.owner,saved_ms:1791072000000,seed_original_id:'2'.repeat(32),seed_original_sha256:'3'.repeat(64),seed_parser_version:'utf8-original-v1',seed_preview_fingerprint:'4'.repeat(64)};
const view={scope,facts:[{kind:'original',fact:{id,scope,document_sha256:sha,document:[...new TextEncoder().encode('新原件\n'+row)]}}]};
async function change(container,label,value){const e=container.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
function fixture(request){const container=document.createElement('div');document.body.append(container);const root=createRoot(container);return {container,root,button:t=>[...container.querySelectorAll('button')].find(b=>b.textContent===t),request};}
test('persisted rule is explicitly loaded and reused without seed positions or authorization; owner switch rejects late list',async()=>{
 const calls=[];let delay=false,resolve;const request=async o=>{calls.push(o);if(delay)return new Promise(r=>resolve=r);return {archive_mapping_templates:[rule]}};
 const f=fixture(request);try{await act(async()=>f.root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  assert.equal(calls.length,0);assert.ok(f.button('读取本人已保存模板'));
  await change(f.container,'表行原报告',id);await change(f.container,'表行原文行号','2');await change(f.container,'表行字段划分',row.split(' ').join('|'));
  await act(async()=>f.button('读取本人已保存模板').click());assert.equal(calls[0].action,'archive_mapping_templates');
  await change(f.container,'已保存本人模板',rule.id);await act(async()=>f.button('复用所选列规则').click());
  assert.equal(f.container.querySelector('[aria-label="表行原报告"]').value,id);assert.equal(f.container.querySelector('[aria-label="表行模板版本"]').value,'v1');
  assert.equal(f.container.querySelector('[aria-label="表行原文行号"]').value,'');assert.equal(f.container.querySelector('[aria-label="表行字段划分"]').value,'');
  assert.equal(f.container.querySelectorAll('input[type="checkbox"]:checked').length,0);assert.equal(calls.length,1);
  assert.match(f.container.textContent,/新原件.*重新|重新.*新原件/);
  delay=true;await act(async()=>f.button('读取本人已保存模板').click());
  await act(async()=>f.root.render(createElement(ResearchArchiveTradeTable,{view:{...view,scope:{...scope,owner:'f'.repeat(32)}},request,disabled:false})));
  await act(async()=>resolve({archive_mapping_templates:[rule]}));assert.equal(f.container.querySelector('[aria-label="表行声明来源标识"]').value,'');
  assert.equal(f.container.querySelector('[aria-label="已保存本人模板"]').options.length,1);
 }finally{await act(async()=>f.root.unmount());f.container.remove()}
});
test('saving rule is source-only; lost response uses exact list read and no automatic repeat',async()=>{
 const calls=[];let persisted=false;let preview;
 const request=async o=>{calls.push(o);if(o.action==='archive_trade_table_preview'){let offset=10;preview={original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:o.template,corrections:[],fingerprint:'5'.repeat(64),rows:[{line:2,issues:[],cells:row.split(' ').map((raw,i)=>{const start=offset;offset+=new TextEncoder().encode(raw).length+1;return {field:fields[i],raw,value:raw,byte_start:start,byte_end:offset-1,page:null,regions:[]}})}]};return {archive_trade_table_preview:preview}}
  if(o.action==='archive_mapping_template_save'){persisted=true;throw new Error('response lost')}
  if(o.action==='archive_mapping_templates')return {archive_mapping_templates:persisted?[rule]:[]};throw new Error('unexpected action');};
 const f=fixture(request);try{await act(async()=>f.root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',id],['表行声明来源标识',rule.source_id],['表行模板名称',rule.institution],['表行模板版本','v1'],['表行原文行号','2']])await change(f.container,label,value);
  await act(async()=>f.button('解析并校验当前字段').click());assert.ok(f.button('保存本人列规则版本'));assert.equal(f.button('保存本人列规则版本').disabled,false,f.container.querySelector('[role="alert"]')?.textContent);
  await act(async()=>f.button('保存本人列规则版本').click());assert.equal(calls.filter(o=>o.action==='archive_mapping_template_save').length,1);
  assert.equal(calls.at(-1).expected_preview,preview.fingerprint);assert.ok(f.button('保存本人列规则版本').disabled);
  await act(async()=>f.button('读取本人已保存模板').click());assert.match(f.container.textContent,/模板.*已保存|已保存.*模板/);
  assert.equal(calls.filter(o=>o.action==='archive_mapping_template_save').length,1);assert.equal(calls.filter(o=>o.action==='archive_trade_table_confirm').length,0);
  for(const field of fields)await act(async()=>f.container.querySelector(`[aria-label="核对行2 ${field}"]`).click());
  await change(f.container,'已保存本人模板',rule.id);await act(async()=>f.button('复用所选列规则').click());
  assert.equal(f.container.querySelectorAll('input[type="checkbox"]:checked').length,0);assert.equal(f.container.querySelector('[aria-label="核对行2 reference"]'),null);
 }finally{await act(async()=>f.root.unmount());f.container.remove()}
});
if(process.env.NANFENG_MAPPING_TEMPLATE_SNAPSHOT)test('authenticated native reopened template and new-instance provenance drive explicit client reuse and source confirmation',async()=>{
 const native=JSON.parse(await readFile(process.env.NANFENG_MAPPING_TEMPLATE_SNAPSHOT,'utf8'));
 assert.notEqual(native.rule.seed_original_id,native.original.id);assert.equal(native.rule.seed_original_id,native.seed.id);
 const calls=[],request=async o=>{calls.push(o);if(o.action==='archive_mapping_templates')return {archive_mapping_templates:[native.rule]};
  if(o.action==='archive_trade_table_preview'){assert.equal(o.original_id,native.original.id);assert.equal(o.template.source_id,native.rule.source_id);assert.equal(o.template.version,native.rule.version);assert.deepEqual(o.template.lines,[2]);assert.deepEqual(o.corrections,[]);assert.equal(o.template.manual_evidence,undefined);assert.equal(o.template.omitted_text,undefined);assert.equal(o.template.spans,undefined);return {archive_trade_table_preview:native.preview};}
  if(o.action==='archive_trade_table_confirm'){assert.equal(o.confirmation.original_id,native.original.id);assert.equal(o.confirmation.expected_preview,native.preview.fingerprint);assert.equal(o.confirmation.checked.length,13);return {file:native.file};}throw new Error('unexpected action');};
 const f=fixture(request);try{await act(async()=>f.root.render(createElement(ResearchArchiveTradeTable,{view:{scope:native.scope,facts:[{kind:'original',fact:native.original}]},request,disabled:false})));
  await change(f.container,'表行原报告',native.original.id);await act(async()=>f.button('读取本人已保存模板').click());await change(f.container,'已保存本人模板',native.rule.id);await act(async()=>f.button('复用所选列规则').click());
  assert.equal(f.container.querySelector('[aria-label="表行原文行号"]').value,'');await change(f.container,'表行原文行号','2');await act(async()=>f.button('解析并校验当前字段').click());
  assert.equal(f.button('保存已核对派生来源').disabled,true);for(const field of fields)await act(async()=>f.container.querySelector(`[aria-label="核对行2 ${field}"]`).click());
  await act(async()=>f.button('保存已核对派生来源').click());assert.match(f.container.textContent,/已保存，尚未入账/);assert.equal(calls.filter(o=>o.action==='archive_trade_table_confirm').length,1);
 }finally{await act(async()=>f.root.unmount());f.container.remove()}
});
