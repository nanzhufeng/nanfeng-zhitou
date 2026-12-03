import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFileSync} from 'node:fs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','navigator','HTMLElement','Event','MouseEvent','Node'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {OrdinaryBackupPanel,checkedOrdinaryStatus}=await server.ssrLoadModule('/src/OrdinaryBackupPanel.tsx');
const {OrdinaryBackupSummary}=await server.ssrLoadModule('/src/OrdinaryBackupSummary.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const watchlist={version:1,revision:3,entries:[{id:'US:ONE:USD:stock',symbol:'ONE',name:'One',venue:'US',currency:'USD',kind:'stock',changed_ms:123}]};
const current={namespace:'guest',readonly:false,active:null,pending:false,workspaces:[]};
async function fixture(props,work){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const button=text=>[...host.querySelectorAll('button')].find(e=>e.textContent===text);
 const click=async text=>{assert.ok(button(text),text);await act(async()=>{button(text).click();await new Promise(r=>setTimeout(r,0))})};
 await act(async()=>{root.render(h(OrdinaryBackupPanel,{namespace:'guest',blocked:false,onStatus:()=>{},android:true,snapshot:async()=>structuredClone(watchlist),...props}));await new Promise(r=>setTimeout(r,0))});
 try{await work({host,button,click})}finally{await act(async()=>root.unmount());host.remove()}
}
test('ordinary cancel does not preflight, and the nonempty original snapshot is exported without asset material',async()=>{
 const calls=[];await fixture({request:async op=>{calls.push(op);return op.action==='status'?current:{namespace:'guest',export:{namespace:'guest',id:op.id,bytes:24,sha256:'a'.repeat(64)}}},fileRequest:async op=>({status:op.action==='status'?'empty':'cancelled'})},async({click,host})=>{
  await click('选择普通备份文件');assert.equal(calls.length,1);assert.match(host.textContent,/取消选择/);
  await click('创建普通资料备份');assert.deepEqual(calls[1].watchlist,watchlist);assert.deepEqual(Object.keys(calls[1]).sort(),['action','id','watchlist']);
 });
});
test('restore preview distinguishes included observations and zero reviews from legacy missing observations',async()=>{
 for(const summary of [{market_included:true,market_insights:2,market_original_links:1},{}]){
  await fixture({fileRequest:async op=>op.action==='status'?{status:'empty'}:{status:'ready',raw:[1]},request:async op=>op.action==='prepare'?{namespace:'guest',preview:{token:'a'.repeat(32),summary}}:current},async({click,host})=>{
   await click('选择普通备份文件');
   if(summary.market_included){const rows=Object.fromEntries([...host.querySelectorAll('[aria-label="普通备份预检摘要"] .workspace-record-fields > div')].map(e=>[e.querySelector('dt').textContent,e.querySelector('dd').textContent]));assert.equal(rows['产业观察'],'2');assert.equal(rows['观察修订'],'0');assert.equal(rows['原文关联'],'1');assert.doesNotMatch(host.textContent,/产业观察：未包含/);}
   else assert.match(host.textContent,/产业观察：未包含（旧备份）/);
  });
 }
});
test('lost system SAVE stays blocked on empty or unrelated closed receipts, matching cancellation resolves it',async()=>{
 let id,reads=0,saves=0;await fixture({request:async op=>op.action==='status'?current:{namespace:'guest',export:{namespace:'guest',id:op.id,bytes:24,sha256:'a'.repeat(64)}},fileRequest:async op=>{
  if(op.action==='save'){id=op.id;saves++;throw Error('lost save reply')}
  if(!id)return {status:'empty'};
  assert.equal(op.id,id);return ++reads===1?{status:'empty'}:reads===2?{status:'completed',id:'f'.repeat(32)}:{status:'cancelled',id};
 }},async({button,click})=>{await click('创建普通资料备份');await click('保存普通备份文件');assert.equal(saves,1);
  for(let i=0;i<2;i++){await click('核对普通来源与文件回执');assert.equal(button('保存普通备份文件').disabled,true)}
  await click('核对普通来源与文件回执');assert.equal(button('保存普通备份文件').disabled,false);
 });
});
test('preflight cancellation publishes no workspace; confirmed source is readonly, return reuses current source',async()=>{
 let pending=false,active=null,confirmed=0;const seen=[];const token='b'.repeat(32),w={id:token,namespace:'guest',package_id:'a'.repeat(32),watchlist,summary:{securities:1,research_facts:4}};
 const state=()=>({...current,pending,active,readonly:!!active,workspaces:confirmed?[w]:[]});
 await fixture({onStatus:s=>seen.push(s),fileRequest:async op=>op.action==='status'?{status:'empty'}:{status:'ready',raw:[1,2,3]},request:async op=>{
  if(op.action==='prepare'){pending=true;return {namespace:'guest',preview:{token,summary:w.summary}}}
  if(op.action==='cancel')pending=false;
  if(op.action==='confirm'){assert.equal(op.token,token);assert.equal(op.confirmed,true);pending=false;active=w;confirmed++}
  if(op.action==='open'){assert.equal(op.workspace,null);active=null}
  return state();
 }},async({click,button})=>{
  await click('选择普通备份文件');await click('取消普通恢复预览');assert.equal(confirmed,0);assert.equal(active,null);
  await click('选择普通备份文件');await click('确认新只读普通目录');assert.deepEqual(seen.at(-1).active.watchlist,watchlist);assert.equal(button('创建普通资料备份').disabled,true);
  await click('返回当前普通资料');assert.equal(seen.at(-1).readonly,false);
 });
});
test('cross-scope or inconsistent readonly results are refused; corrupt catalog remains unknown',()=>{
 assert.throws(()=>checkedOrdinaryStatus({...current,namespace:'account:other'},'guest'));
 assert.throws(()=>checkedOrdinaryStatus({...current,readonly:true},'guest'));
 assert.equal(checkedOrdinaryStatus({...current,workspaces:null,workspaces_error:'partial directory'},'guest').workspaces,null);
});
test('complete SAVE payload binds actual bytes and hash; a completed reply missing integrity fields stays blocked',async()=>{
 let id,saves=0,read=0;const hash='a'.repeat(64);
 await fixture({request:async op=>op.action==='status'?current:{namespace:'guest',export:{namespace:'guest',id:op.id,bytes:24,sha256:hash}},fileRequest:async op=>{
  if(op.action==='save'){id=op.id;return ++saves===1?{status:'completed',id,bytes:24,sha256:hash}:{status:'completed',id}}
  return id?++read===1?{status:'completed',id,bytes:24,sha256:'b'.repeat(64)}:{status:'completed',id,bytes:24,sha256:hash}:{status:'empty'};
 }},async({click,button})=>{
  await click('创建普通资料备份');await click('保存普通备份文件');assert.equal(button('保存普通备份文件').disabled,false);
  await click('保存普通备份文件');assert.equal(button('保存普通备份文件').disabled,true);
  await click('核对普通来源与文件回执');assert.equal(button('保存普通备份文件').disabled,true);
  await click('核对普通来源与文件回执');assert.equal(button('保存普通备份文件').disabled,false);
 });
});
test('existing ordinary package is selected and saved without recreating or merging a source; bad catalog is unknown',async()=>{
 const id='e'.repeat(32),pkg={namespace:'guest',id,bytes:385473,sha256:'a'.repeat(64)};let reads=0,saves=0;
 await fixture({request:async op=>{if(op.action==='status')return current;assert.equal(op.action,'packages');if(++reads===1)throw Error('partial directory');return {namespace:'guest',packages:[pkg]}},fileRequest:async op=>{if(op.action==='status')return {status:'empty'};assert.deepEqual(op,{action:'save',id});saves++;return {status:'completed',id,bytes:pkg.bytes,sha256:pkg.sha256}}},async({click,host})=>{
  await click('读取已有普通备份包');assert.match(host.textContent,/partial directory/);assert.doesNotMatch(host.textContent,/本次完整核对未发现/);
  await click('读取已有普通备份包');await click('使用普通备份包 eeeeeeee');await click('保存普通备份文件');assert.equal(saves,1);
 });
});

test('blocked restore explains the original pending work and returns to it without switching or writing',async()=>{
 const calls=[];let resolved=0;
 await fixture({blocked:true,blockedReason:'普通研究草稿尚未处理。请先核对并保留草稿。',onResolveBlocked:()=>resolved++,request:async op=>{calls.push(op);return current},fileRequest:async()=>({status:'empty'})},async({host,button,click})=>{
  assert.match(host.querySelector('.ordinary-backup-blocked').textContent,/普通研究草稿/);
  for(const text of ['创建普通资料备份','选择普通备份文件','返回当前普通资料'])assert.equal(button(text).disabled,true);
  await click('处理未提交内容');assert.equal(resolved,1);
  assert.deepEqual(calls.map(x=>x.action),['status']);
  await click('核对普通来源与文件回执');assert.equal(button('选择普通备份文件').disabled,true);
  assert.deepEqual(calls.map(x=>x.action),['status','status']);
 });
});

test('backup preview distinguishes included rule history, known empty rules and legacy absence',async()=>{for(const summary of [{monitoring_included:true,monitoring_versions:2},{monitoring_included:true,monitoring_versions:0},{}])await fixture({fileRequest:async op=>op.action==='status'?{status:'empty'}:{status:'ready',raw:[1]},request:async op=>op.action==='prepare'?{namespace:'guest',preview:{token:'a'.repeat(32),summary}}:current},async({click,host})=>{await click('选择普通备份文件');if(summary.monitoring_included){const rows=Object.fromEntries([...host.querySelectorAll('[aria-label="普通备份预检摘要"] .workspace-record-fields > div')].map(e=>[e.querySelector('dt').textContent,e.querySelector('dd').textContent]));assert.equal(rows['指标规则版本'],String(summary.monitoring_versions));}else assert.match(host.textContent,/指标规则：未包含（旧备份）/)})});

test('restored ordinary quarter summary shows its actual audited cash and correction records, with missing counts kept unknown',async()=>{
 const receipt=JSON.parse(readFileSync(new URL('../tests/fixtures/quarter-backup-store111.json',import.meta.url),'utf8'));
 assert.equal(receipt.scope.includes('no inherited backup'),true);
 const summary=receipt.restored_summary,before=JSON.stringify(summary);
 assert.equal(summary.table_rows.ordinary_cash_snapshots,1);assert.equal(summary.table_rows.ordinary_financial_supplements,4);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const render=async s=>act(async()=>root.render(h(OrdinaryBackupSummary,{label:'隔离季度备份摘要',summary:s})));
 const fields=()=>Object.fromEntries([...host.querySelectorAll('.workspace-record-fields > div')].map(e=>[e.querySelector('dt').textContent,e.querySelector('dd').textContent]));
 try{
  await render(summary);assert.equal(fields()['财报快照'],'1');assert.equal(fields()['补充财报及更正'],'4');assert.equal(fields()['研究记录'],'1');assert.equal(JSON.stringify(summary),before);
  await render({...summary,table_rows:{ordinary_cash_snapshots:0,ordinary_financial_supplements:0}});assert.equal(fields()['财报快照'],'0');assert.equal(fields()['补充财报及更正'],'0');assert.equal(fields()['盈利预期快照'],'未提供');
  for(const table_rows of [undefined,[],{ordinary_cash_snapshots:-1,ordinary_financial_supplements:'4'}]){await render({...summary,table_rows});assert.equal(fields()['财报快照'],'未提供');assert.equal(fields()['补充财报及更正'],'未提供');}
 }finally{await act(async()=>root.unmount());host.remove()}
});
