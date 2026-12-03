import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchArchiveTradeTable}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('two logical row ranges map native normalized selection to raw multiline UTF8 and revoke checks on range edits',async()=>{
 for(const eol of ['\n','\r\n']){
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64),fields=['reference','symbol','venue','currency','side','quantity','price','fee','tax','trade_utc','settlement_utc','description','gross'];
 const chunks=['R1','TEST','XNAS','USD','buy','2','12.5','0.1','0','2026-10-01T00:00:00Z','2026-10-02T00:00:00Z',`中文${eol}😀交易`,'25'];
 const first=chunks.slice(0,11).join(' ')+eol+chunks.slice(11).join(' '),second=first.replace('R1','R2'),text='头😀'+eol+first+eol+second;let calls=[];
 const view={scope,facts:[{kind:'original',fact:{id,scope,document_sha256:sha,document:[...new TextEncoder().encode(text)]}}],questions:[],report:{}};
 const request=async op=>{calls.push(op);return {archive_trade_table_preview:{original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:op.template,corrections:op.corrections,rows:[2,5].map(line=>({line,issues:[],cells:fields.map((field,i)=>{const s=op.template.spans.find(s=>s.line===line&&s.field===field);return {field,raw:chunks[i],value:chunks[i],byte_start:s.byte_start,byte_end:s.byte_end,page:null,regions:[]}})})),fingerprint:'f'.repeat(64)}}};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container),button=t=>[...container.querySelectorAll('button')].find(b=>b.textContent===t);
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',id],['表行声明来源标识','source'],['表行模板名称','manual'],['表行模板版本','v1'],['表行原文行号','2-4,5-7']])await change(container,label,value);
  const area=container.querySelector('[aria-label="选择冻结原文字段"]'),display=text.replace(/\r\n?/g,'\n');area.value=display;
  for(const [line,reference] of [[2,'R1'],[5,'R2']]){let at=display.indexOf(reference);for(let i=0;i<13;i++){const part=(i===0?reference:chunks[i]).replace(/\r\n/g,'\n');at=display.indexOf(part,at);area.setSelectionRange(at,at+part.length);await change(container,'所选原文字段',fields[i]);at+=part.length;}}
  await act(async()=>button('解析并校验当前字段').click());assert.equal(calls.length,1);assert.deepEqual(calls[0].template.row_ranges,[{line:2,end_line:4},{line:5,end_line:7}]);assert.deepEqual(calls[0].template.lines,[2,5]);assert.equal(calls[0].template.spans.length,26);
  const bytes=new TextEncoder().encode(text);for(const s of calls[0].template.spans.filter(s=>s.field==='description'))assert.equal(new TextDecoder().decode(bytes.slice(s.byte_start,s.byte_end)),`中文${eol}😀交易`);
  for(const line of [2,5])for(const field of fields)await act(async()=>container.querySelector(`[aria-label="核对行${line} ${field}"]`).click());assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,26);
  await change(container,'表行原文行号','2-4,4-7');assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,0);await act(async()=>button('解析并校验当前字段').click());assert.equal(calls.length,1);assert.match(container.textContent,/重叠|递增/);
 }finally{await act(async()=>root.unmount());container.remove()}
 }
});
test('frozen text selection converts whole emoji and split OCR fields to exact UTF8 spans; changes revoke checks',async()=>{
 for(const eol of ['\n','\r\n']){
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);
 const chunks=['R1','TEST','XNAS','USD','b uy','2','12.5','0.1','0','2026-10-01T00:00:00Z','2026-10-02T00:00:00Z','中文😀','25'],text='头😀'+eol+chunks.join(' ');let calls=[];
 const view={scope,facts:[{kind:'original',fact:{id,scope,document_sha256:sha,document:[...new TextEncoder().encode(text)]}}],questions:[],report:{}};
 const request=async op=>{calls.push(op);const cells=op.template.columns.map((field,i)=>({field,raw:chunks[i],value:chunks[i],byte_start:op.template.spans[i].byte_start,byte_end:op.template.spans[i].byte_end,page:null,regions:[]}));return {archive_trade_table_preview:{original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:op.template,corrections:op.corrections,rows:[{line:2,cells,issues:[]}],fingerprint:'f'.repeat(64)}}};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container),button=t=>[...container.querySelectorAll('button')].find(b=>b.textContent===t);
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',id],['表行声明来源标识','source'],['表行模板名称','manual'],['表行模板版本','v1'],['表行原文行号','2']])await change(container,label,value);
  const area=container.querySelector('[aria-label="选择冻结原文字段"]'),fields=[...container.querySelectorAll('[aria-label^="表行第"]')].map(s=>s.value);
  // Simulate the HTML textarea value normalization absent from happy-dom.
  area.value=text.replace(/\r\n?/g,'\n');
  area.setSelectionRange(2,3);await change(container,'所选原文字段','reference');assert.match(container.textContent,/勿跨行或截断字符/);assert.equal(calls.length,0);
  let at='头😀\n'.length;
  for(let i=0;i<13;i++){area.setSelectionRange(at,at+chunks[i].length);await change(container,'所选原文字段',fields[i]);if(i===0){await act(async()=>button('解析并校验当前字段').click());assert.equal(calls.length,0)}at+=chunks[i].length+1;}
  await act(async()=>button('解析并校验当前字段').click());assert.equal(calls.length,1);assert.equal(calls[0].template.spans[0].byte_start,eol==='\n'?8:9);
  assert.equal(new TextDecoder().decode(new TextEncoder().encode(text).slice(calls[0].template.spans[11].byte_start,calls[0].template.spans[11].byte_end)),'中文😀');assert.equal(container.querySelector('[aria-label="行2 side核对值"]').value,'b uy');
  for(const field of fields)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,13);
  await change(container,'表行字段划分',container.querySelector('[aria-label="表行字段划分"]').value+' ');assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,0);
  await change(container,'表行字段划分',chunks.join('|').replace('中文😀','中文'));await act(async()=>button('解析并校验当前字段').click());assert.equal(calls.length,1);assert.match(container.textContent,/不得改字、漏字/);
 }finally{await act(async()=>root.unmount());container.remove()}
 }
});
async function change(container,label,value){const field=container.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{const proto=field.tagName==='SELECT'?window.HTMLSelectElement.prototype:field.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
test('all fields required, edits revoke authority and unknown save recovers by exact candidate',async()=>{
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);
 const fields=['reference','symbol','venue','currency','side','quantity','price','fee','tax','trade_utc','settlement_utc','description','gross'];
 const view={scope,facts:[{kind:'original',fact:{id,scope,document:[97],document_sha256:sha}}],questions:[],report:{}};
 let preview,failSave=true,found=false,calls=[];
 const request=async op=>{calls.push(op);if(op.action==='archive_trade_table_preview'){preview={original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:Object.fromEntries(Object.entries(op.template).reverse()),corrections:op.corrections.map(c=>Object.fromEntries(Object.entries(c).reverse())),rows:[{line:2,issues:[],cells:fields.map((field,i)=>({field,raw:'v'+i,value:'v'+i,byte_start:i,byte_end:i+1,page:null,regions:[]}))}],fingerprint:'f'.repeat(64)};return {archive_trade_table_preview:preview}}
 if(op.action==='archive_trade_table_confirm'){if(failSave)throw new Error('模拟响应丢失');found=true;return {file:{id:'saved',raw_sha256:sha,parser:'nanfeng-reviewed-archive-trade-table-v1',archive_table:preview,archive_table_confirmation:{confirmed_by:scope.owner,confirmed_ms:1,original_id:id,original_sha256:sha,preview_fingerprint:preview.fingerprint}}}}
 if(op.action==='archive_trade_table_receipt')return {archive_trade_table_preview:preview,archive_trade_table_absent:!found,...(found?{file:{id:'saved',raw_sha256:sha,parser:'nanfeng-reviewed-archive-trade-table-v1',archive_table:preview,archive_table_confirmation:{confirmed_by:scope.owner,confirmed_ms:1,original_id:id,original_sha256:sha,preview_fingerprint:preview.fingerprint}}}:{})};throw new Error('unexpected action')};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',id],['表行声明来源标识','fixture-source'],['表行模板名称','本人列模板'],['表行模板版本','v1'],['表行原文行号','2']])await change(container,label,value);
  await act(async()=>button('解析并校验当前字段').click());assert.ok(button('保存已核对派生来源').disabled);
  for(const field of fields.slice(0,12))await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>container.querySelector('[aria-label="核对行2 gross"]').click());assert.equal(button('保存已核对派生来源').disabled,false);
  await change(container,'表行模板版本','v2');assert.ok(button('保存已核对派生来源').disabled);assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,0);
  await act(async()=>button('解析并校验当前字段').click());for(const field of fields)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());
  await act(async()=>button('保存已核对派生来源').click());assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:true})));assert.ok(button('回读精确派生来源保存结果').disabled);assert.ok(container.querySelector('[aria-label="核对行2 gross"]').checked);
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));assert.equal(button('回读精确派生来源保存结果').disabled,false);assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>button('回读精确派生来源保存结果').click());assert.equal(button('保存已核对派生来源').disabled,false);
  const recover=calls.find(c=>c.action==='archive_trade_table_receipt');assert.equal(recover.confirmation.expected_preview,preview.fingerprint);assert.equal(recover.confirmation.checked.length,13);
  failSave=false;await act(async()=>button('保存已核对派生来源').click());assert.match(container.textContent,/已保存，尚未入账/);assert.equal(calls.filter(c=>c.action==='file_confirm').length,0);
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('structural issues stay visible and cannot authorize saving',async()=>{
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);const view={scope,facts:[{kind:'original',fact:{id,scope,document:[97],document_sha256:sha}}],questions:[],report:{}};
 const request=async op=>({archive_trade_table_preview:{original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:op.template,corrections:op.corrections,rows:[{line:2,issues:['缺失或多余列：仅支持13个字段'],cells:[]}],fingerprint:'f'.repeat(64)}});
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));for(const [label,value] of [['表行原报告',id],['表行声明来源标识','source-A'],['表行模板名称','本人模板'],['表行模板版本','v1'],['表行原文行号','2']])await change(container,label,value);await act(async()=>button('解析并校验当前字段').click());assert.match(container.textContent,/缺失或多余列/);assert.ok(button('保存已核对派生来源').disabled);assert.equal(container.querySelectorAll('input[type="checkbox"]').length,0);
 }finally{await act(async()=>root.unmount());container.remove();}
});

test('scope change and unmount discard late preview and rejected save',async()=>{
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);
 const view={scope,facts:[{kind:'original',fact:{id,scope,document:[97],document_sha256:sha}}],questions:[],report:{}};
 for(const stage of ['scope-preview','scope-save','unmount-save']) {
  let pending,preview;const request=async op=>{if(op.action==='archive_trade_table_preview'){preview={original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:op.template,corrections:op.corrections,rows:[{line:2,issues:[],cells:op.template.columns.map((field,i)=>({field,raw:'v'+i,value:'v'+i,byte_start:i,byte_end:i+1,page:null,regions:[]}))}],fingerprint:'f'.repeat(64)};if(stage==='scope-preview')return new Promise(resolve=>pending=()=>resolve({archive_trade_table_preview:preview}));return {archive_trade_table_preview:preview};}return new Promise((_,reject)=>pending=()=>reject(new Error('late save rejection')))};
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container);let mounted=true;const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);
  try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
   for(const [label,value] of [['表行原报告',id],['表行声明来源标识','source-A'],['表行模板名称','本人模板'],['表行模板版本','v1'],['表行原文行号','2']])await change(container,label,value);
   await act(async()=>button('解析并校验当前字段').click());
   if(stage!=='scope-preview'){for(const field of preview.template.columns)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());await act(async()=>button('保存已核对派生来源').click());}
   assert.equal(typeof pending,'function');
   if(stage==='unmount-save'){await act(async()=>root.unmount());mounted=false;}
   else {const next={...view,scope:{...scope,entity:'9'.repeat(32)},facts:[]};await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:next,request,disabled:false})));}
   await act(async()=>pending());assert.doesNotMatch(container.textContent,/late save rejection|回读精确派生来源保存结果|逐字段核对 原文行2/);
  }finally{if(mounted)await act(async()=>root.unmount());container.remove();}
 }
});

function tableFixture(){
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);
 const columns=['reference','symbol','venue','currency','side','quantity','price','fee','tax','trade_utc','settlement_utc','description','gross'];
 const view={scope,facts:[{kind:'original',fact:{id,scope,document:[97],document_sha256:sha}}],questions:[],report:{}};
 const preview=op=>({original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:structuredClone(op.template),corrections:structuredClone(op.corrections),rows:[{line:2,issues:[],cells:columns.map((field,i)=>({field,raw:'v'+i,value:op.corrections.find(c=>c.field===field)?.value??'v'+i,byte_start:i,byte_end:i+1,page:null,regions:[]}))}],fingerprint:(op.corrections.length?'1':'f').repeat(64)});
 const file=p=>({id:'saved',raw_sha256:sha,parser:'nanfeng-reviewed-archive-trade-table-v1',archive_table:structuredClone(p),archive_table_confirmation:{confirmed_by:scope.owner,confirmed_ms:1,original_id:id,original_sha256:sha,preview_fingerprint:p.fingerprint}});
 return {view,id,columns,preview,file};
}
async function enterTable(container,button,id){for(const [label,value] of [['表行原报告',id],['表行声明来源标识','source-A'],['表行模板名称','本人模板'],['表行模板版本','v1'],['表行原文行号','2']])await change(container,label,value);await act(async()=>button('解析并校验当前字段').click());}
test('corrected value and reason revoke all checks and bind a newly reviewed candidate',async()=>{
 const f=tableFixture();let p,calls=[];const request=async op=>{calls.push(structuredClone(op));if(op.action==='archive_trade_table_preview'){if(op.corrections.some(c=>!c.reason.trim()))throw new Error('人工修正需理由');p=f.preview(op);return {archive_trade_table_preview:p};}return {file:f.file(p)}};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);const check=async()=>{for(const field of f.columns)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click())};
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:f.view,request,disabled:false})));await enterTable(container,button,f.id);await check();assert.equal(button('保存已核对派生来源').disabled,false);
  await change(container,'行2 description核对值','修正说明');assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);
  await act(async()=>button('解析并校验当前字段').click());assert.match(container.textContent,/人工修正需理由/);assert.ok(button('保存已核对派生来源').disabled);
  await change(container,'行2 description修正理由','对照原图中文字');await act(async()=>button('解析并校验当前字段').click());assert.equal(container.querySelector('[aria-label="行2 description核对值"]').value,'修正说明');assert.ok(button('保存已核对派生来源').disabled);await check();
  await change(container,'行2 description修正理由','二次对照原图中文字');assert.equal(container.querySelectorAll('input[type="checkbox"]:checked').length,0);assert.ok(button('保存已核对派生来源').disabled);await act(async()=>button('解析并校验当前字段').click());await check();await act(async()=>button('保存已核对派生来源').click());
  const saved=calls.find(c=>c.action==='archive_trade_table_confirm');assert.deepEqual(saved.confirmation.corrections,[{line:2,field:'description',value:'修正说明',reason:'二次对照原图中文字'}]);assert.equal(saved.confirmation.expected_preview,'1'.repeat(64));assert.equal(saved.confirmation.checked.length,13);assert.match(container.textContent,/已保存，尚未入账/);
 }finally{await act(async()=>root.unmount());container.remove()}
});
test('mismatched source, template, correction and original parser cannot authorize preview',async()=>{
 for(const mutate of [p=>p.template.source_id='source-B',p=>p.template.version='v2',p=>p.corrections=[{line:2,field:'description',value:'other',reason:'other'}],p=>p.parser_version='other-parser']){
  const f=tableFixture();const request=async op=>{const p=f.preview(op);mutate(p);return {archive_trade_table_preview:p}};const container=document.createElement('div');document.body.append(container);const root=createRoot(container);const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);
  try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:f.view,request,disabled:false})));await enterTable(container,button,f.id);assert.match(container.querySelector('[role="alert"]').textContent,/不匹配/);assert.equal(container.querySelectorAll('input[type="checkbox"]').length,0);assert.equal(button('保存已核对派生来源'),undefined);}finally{await act(async()=>root.unmount());container.remove()}
 }
});
test('identical fingerprint cannot hide changed source, version, correction or cell semantics in save and recovery',async()=>{
 const mutations=[p=>p.template.source_id='source-B',p=>p.template.version='v2',p=>p.corrections=[{line:2,field:'description',value:'other',reason:'other'}],p=>p.parser_version='other-parser',p=>p.rows[0].cells[0].raw='other',p=>p.rows[0].cells[0].byte_start=99];
 for(const mutate of mutations){const f=tableFixture();let p;const request=async op=>{if(op.action==='archive_trade_table_preview'){p=f.preview(op);return {archive_trade_table_preview:p};}const file=f.file(p);mutate(file.archive_table);if(op.action==='archive_trade_table_confirm')return {file};return {archive_trade_table_preview:p,archive_trade_table_absent:false,file}};
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container);const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);
  try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:f.view,request,disabled:false})));await enterTable(container,button,f.id);for(const field of f.columns)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());await act(async()=>button('保存已核对派生来源').click());assert.doesNotMatch(container.textContent,/已保存，尚未入账/);assert.ok(button('回读精确派生来源保存结果'));await act(async()=>button('回读精确派生来源保存结果').click());assert.doesNotMatch(container.textContent,/已保存，尚未入账/);assert.ok(button('保存已核对派生来源').disabled);assert.ok(button('回读精确派生来源保存结果'));
  }finally{await act(async()=>root.unmount());container.remove()}
 }
});
if(process.env.NANFENG_ARCHIVE_TABLE_MULTILINE_SNAPSHOT&&process.env.NANFENG_ARCHIVE_TABLE_MULTILINE_ACTUAL_SNAPSHOT)test('current authenticated and actual multiline Native snapshots bind range selection, raw display and exact recovery',async()=>{
 const {readFile}=await import('node:fs/promises');
 for(const path of [process.env.NANFENG_ARCHIVE_TABLE_MULTILINE_SNAPSHOT,process.env.NANFENG_ARCHIVE_TABLE_MULTILINE_ACTUAL_SNAPSHOT]){
  const native=JSON.parse(await readFile(path,'utf8')),view={scope:native.scope,facts:[{kind:'original',fact:native.original}],questions:[],report:{}};let forged=true;
  const request=async op=>{if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,native.preview.template);if(!op.corrections.length)return {archive_trade_table_preview:native.raw_preview};assert.deepEqual(op.corrections,native.preview.corrections);return {archive_trade_table_preview:native.preview}}if(op.action==='archive_trade_table_confirm'){assert.deepEqual(op.confirmation,native.confirmation);throw Error('lost response after Native saved')}if(op.action==='archive_trade_table_receipt'){if(!forged)return native.receipt;const result=structuredClone(native.receipt);result.file.archive_table.template.row_ranges[0].end_line++;return result}throw Error('unexpected')};
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container),button=t=>[...container.querySelectorAll('button')].find(b=>b.textContent===t);
  try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
   const t=native.preview.template;
   for(const[label,value]of [['表行原报告',native.original.id],['表行声明来源标识',t.source_id],['表行模板名称',t.institution],['表行模板版本',t.version],['表行原文行号',t.row_ranges.map(r=>`${r.line}-${r.end_line}`).join(',')]])await change(container,label,value);
   const text=native.original.archive_extraction?.text??new TextDecoder().decode(Uint8Array.from(native.original.document)),bytes=new TextEncoder().encode(text),decoder=new TextDecoder(),area=container.querySelector('[aria-label="选择冻结原文字段"]');area.value=text.replace(/\r\n?/g,'\n');
   for(const s of t.spans){const start=decoder.decode(bytes.slice(0,s.byte_start)).replace(/\r\n?/g,'\n').length,end=decoder.decode(bytes.slice(0,s.byte_end)).replace(/\r\n?/g,'\n').length;area.setSelectionRange(start,end);await change(container,'所选原文字段',s.field)}
   await act(async()=>button('解析并校验当前字段').click());assert.ok(button('保存已核对派生来源').disabled);assert.ok(native.raw_preview.rows.some(r=>r.issues.length));
   for(const c of native.preview.corrections){await change(container,`行${c.line} ${c.field}核对值`,c.value);await change(container,`行${c.line} ${c.field}修正理由`,c.reason)}await act(async()=>button('解析并校验当前字段').click());
   for(const r of t.row_ranges)assert.ok([...container.querySelectorAll('summary')].some(s=>s.textContent.includes(`原文行 ${r.line}–${r.end_line}`)));
   const raw=native.preview.rows[0].cells.find(c=>c.field==='description').raw;assert.ok(raw.includes('\n'));assert.ok([...container.querySelectorAll('span')].some(s=>s.textContent===raw&&s.style.whiteSpace==='pre-wrap'));
   for(const row of native.preview.rows)for(const field of t.columns)await act(async()=>container.querySelector(`[aria-label="核对行${row.line} ${field}"]`).click());await act(async()=>button('保存已核对派生来源').click());await act(async()=>button('回读精确派生来源保存结果').click());assert.doesNotMatch(container.textContent,/已保存，尚未入账/);
   forged=false;await act(async()=>button('回读精确派生来源保存结果').click());assert.match(container.textContent,/已保存，尚未入账/);assert.ok(container.textContent.includes(native.file.archive_table_confirmation.confirmed_by));
  }finally{await act(async()=>root.unmount());container.remove()}
 }
});
if(process.env.NANFENG_ARCHIVE_TABLE_NATIVE_SNAPSHOT)test('actual authenticated Native serialization binds preview, audit and saved receipt recovery',async()=>{
 const {readFile}=await import('node:fs/promises');const native=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_NATIVE_SNAPSHOT,'utf8'));
 const view={scope:native.scope,facts:[{kind:'original',fact:native.original}],questions:[],report:{}};let mode='lost',calls=[];
 const request=async op=>{calls.push(op);if(op.action==='archive_trade_table_preview')return {archive_trade_table_preview:native.preview};if(op.action==='archive_trade_table_confirm'){if(mode==='lost')throw new Error('response lost after Native saved');return {file:{...native.file,archive_table_confirmation:{...native.file.archive_table_confirmation,confirmed_by:'foreign'}}};}if(op.action==='archive_trade_table_receipt')return native.receipt;throw new Error('unexpected')};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);const button=text=>[...container.querySelectorAll('button')].find(b=>b.textContent===text);
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',native.original.id],['表行声明来源标识',native.preview.template.source_id],['表行模板名称',native.preview.template.institution],['表行模板版本',native.preview.template.version],['表行原文行号','2']])await change(container,label,value);
  await act(async()=>button('解析并校验当前字段').click());assert.match(container.textContent,/中文交易/);
  for(const field of native.preview.template.columns)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());
  await act(async()=>button('保存已核对派生来源').click());await act(async()=>button('回读精确派生来源保存结果').click());
  assert.match(container.textContent,/已保存，尚未入账/);assert.ok(container.textContent.includes(native.file.archive_table_confirmation.confirmed_by));assert.ok(container.textContent.includes(native.preview.template.source_id));assert.equal(calls.filter(c=>c.action==='file_confirm').length,0);
  await act(async()=>root.render(null));await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
  for(const [label,value] of [['表行原报告',native.original.id],['表行声明来源标识',native.preview.template.source_id],['表行模板名称',native.preview.template.institution],['表行模板版本',native.preview.template.version],['表行原文行号','2']])await change(container,label,value);
  await act(async()=>button('解析并校验当前字段').click());for(const field of native.preview.template.columns)await act(async()=>container.querySelector(`[aria-label="核对行2 ${field}"]`).click());mode='invalid';await act(async()=>button('保存已核对派生来源').click());assert.ok(container.querySelector('[role="alert"]').textContent.includes('来源保存回执无法核对'));assert.equal(container.querySelectorAll('[role="status"]').length,0);
 }finally{await act(async()=>root.unmount());container.remove();}
});
if(process.env.NANFENG_ARCHIVE_TABLE_ACTUAL_SNAPSHOTS)test('actual rendered PNG/PDF Native snapshots bind human span mapping, corrections and exact receipt recovery',async()=>{
 const {readFile}=await import('node:fs/promises');const snapshots=JSON.parse(await readFile(process.env.NANFENG_ARCHIVE_TABLE_ACTUAL_SNAPSHOTS,'utf8'));
 assert.deepEqual(snapshots.map(s=>s.kind),['png','pdf']);
 for(const native of snapshots){const view={scope:native.scope,facts:[{kind:'original',fact:native.original}],questions:[],report:{}};let altered=true;
  const request=async op=>{if(op.action==='archive_trade_table_preview'){assert.deepEqual(op.template,native.preview.template);if(op.corrections.length){assert.deepEqual(op.corrections,native.preview.corrections);return {archive_trade_table_preview:native.preview}}return {archive_trade_table_preview:native.raw_preview}}if(op.action==='archive_trade_table_confirm'){assert.deepEqual(op.confirmation,native.confirmation);throw Error('lost saved response')}if(op.action==='archive_trade_table_receipt'){if(!altered)return native.receipt;const r=structuredClone(native.receipt);r.file.archive_table.template.spans[0].byte_start++;return r}throw Error('unexpected action')};
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container),button=t=>[...container.querySelectorAll('button')].find(b=>b.textContent===t);
  try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
   for(const [label,value] of [['表行原报告',native.original.id],['表行声明来源标识',native.preview.template.source_id],['表行模板名称',native.preview.template.institution],['表行模板版本',native.preview.template.version],['表行原文行号',native.preview.template.lines.join(',')]])await change(container,label,value);
   const text=native.original.archive_extraction.text,source=text.split('\n'),bytes=new TextEncoder().encode(text),decoder=new TextDecoder();
   const marked=native.preview.template.lines.map(line=>{let at=new TextEncoder().encode(source.slice(0,line-1).join('\n')+(line>1?'\n':'')).length;const end=at+new TextEncoder().encode(source[line-1]).length;const spans=native.preview.template.spans.filter(s=>s.line===line);return spans.map((s,i)=>{const part=decoder.decode(bytes.slice(at,i===12?end:s.byte_end));at=s.byte_end;return part}).join('|')}).join('\n');
   await change(container,'表行字段划分',marked);await act(async()=>button('解析并校验当前字段').click());assert.ok(!container.querySelector('[role="alert"]')?.textContent.includes('预览与当前'));
   for(const c of native.preview.corrections){await change(container,`行${c.line} ${c.field}核对值`,c.value);await change(container,`行${c.line} ${c.field}修正理由`,c.reason)}
   await act(async()=>button('解析并校验当前字段').click());
   for(const row of native.preview.rows)for(const field of native.preview.template.columns)await act(async()=>container.querySelector(`[aria-label="核对行${row.line} ${field}"]`).click());
   await act(async()=>button('保存已核对派生来源').click());await act(async()=>button('回读精确派生来源保存结果').click());assert.equal(container.querySelectorAll('[role="status"]').length,0);assert.match(container.textContent,/无法核对|不匹配/);
   altered=false;await act(async()=>button('回读精确派生来源保存结果').click());assert.match(container.textContent,/已保存，尚未入账/);if(native.kind==='pdf'){assert.match(container.textContent,/PDF页 2/);assert.match(container.textContent,/PDF页 3/);assert.match(container.textContent,/原PDF毫点框/)}
  }finally{await act(async()=>root.unmount());container.remove()}
 }
});


test('one synchronous event burst cannot submit an archive source twice',async()=>{
 const scope={owner:'a'.repeat(32),catalog:'b'.repeat(32),entity:'c'.repeat(32)},id='d'.repeat(32),sha='e'.repeat(64);
 const fields=['reference','symbol','venue','currency','side','quantity','price','fee','tax','trade_utc','settlement_utc','description','gross'];
 const view={scope,facts:[{kind:'original',fact:{id,scope,document:[97],document_sha256:sha}}],questions:[],report:{}};
 let preview,settle;const calls=[];
 const request=async op=>{calls.push(op);if(op.action==='archive_trade_table_preview'){preview={original_id:id,original_sha256:sha,parser_version:'utf8-original-v1',template:op.template,corrections:[],rows:[{line:1,issues:[],cells:fields.map((field,i)=>({field,raw:'v'+i,value:'v'+i,byte_start:i,byte_end:i+1,page:null,regions:[]}))}],fingerprint:'f'.repeat(64)};return {archive_trade_table_preview:preview}}
 if(op.action==='archive_trade_table_confirm')return await new Promise(resolve=>{settle=resolve});throw Error('unexpected action')};
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container),button=t=>[...container.querySelectorAll('button')].find(b=>b.textContent===t);
 try{await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));
 for(const [label,value] of [['表行原报告',id],['表行声明来源标识','source'],['表行模板名称','manual'],['表行模板版本','v1'],['表行原文行号','1']])await change(container,label,value);
 await act(async()=>button('解析并校验当前字段').click());for(const field of fields)await act(async()=>container.querySelector(`[aria-label="核对行1 ${field}"]`).click());
 await act(async()=>{button('保存已核对派生来源').click();button('保存已核对派生来源').click()});
 assert.equal(calls.filter(c=>c.action==='archive_trade_table_confirm').length,1,'one confirmation must own the pending result');
 }finally{if(settle)await act(async()=>settle({}));await act(async()=>root.unmount());container.remove()}
});
