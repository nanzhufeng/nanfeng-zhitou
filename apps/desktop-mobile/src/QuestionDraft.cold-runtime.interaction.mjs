import assert from 'node:assert/strict';
import {test} from 'node:test';
import {spawn,spawnSync} from 'node:child_process';
import {createInterface} from 'node:readline';
import {mkdtemp,readFile,writeFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
const binary=process.env.NANFENG_ORDINARY_UI_RUNTIME;
if(!process.env.QUESTION_PHASE){
 test('production question editors recover unsubmitted and committed-unacknowledged drafts across six fresh UI/Runtime processes',{skip:!binary,timeout:120000},async()=>{
  const root=await mkdtemp(join(tmpdir(),'nanfeng-question-contract-'));const results=[];
  try{for(let phase=1;phase<=6;phase++){const r=spawnSync(process.execPath,[fileURLToPath(import.meta.url)],{env:{...process.env,QUESTION_PHASE:String(phase),QUESTION_ROOT:root},encoding:'utf8',timeout:20000});assert.equal(r.status,0,`phase ${phase}: ${r.stdout}\n${r.stderr}`);results.push(JSON.parse(await readFile(join(root,`phase-${phase}.json`),'utf8')));}assert.equal(results.flatMap(r=>r.trace).filter(x=>x.request.operation?.action==='research_question_save').length,1);assert.equal(results.flatMap(r=>r.trace).filter(x=>x.request.operation?.action==='research_question_revision_save').length,1);if(process.env.NANFENG_QUESTION_TRANSCRIPT)await writeFile(process.env.NANFENG_QUESTION_TRANSCRIPT,JSON.stringify({fresh_processes:6,results},null,2));}
  finally{await rm(root,{recursive:true,force:true});}
 });
}else{
 const phase=Number(process.env.QUESTION_PHASE),dir=process.env.QUESTION_ROOT;
 const {Window}=await import('happy-dom'),{createServer}=await import('vite');
 const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
 for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
 try{for(const [key,value] of JSON.parse(await readFile(join(dir,'browser-storage.json'),'utf8')))window.localStorage.setItem(key,value);}catch(e){if(phase!==1)throw e;}
 const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
 const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
 const {ResearchQuestions}=await server.ssrLoadModule('/src/ResearchQuestions.tsx');const {OrdinaryResearchDraftContext,ordinaryResearchDraftClient}=await server.ssrLoadModule('/src/OrdinaryResearchDraft.ts');
 const client=ordinaryResearchDraftClient('guest'),child=spawn(binary,['--rpc','--recovery-root',dir],{stdio:['pipe','pipe','pipe']});let stderr='',serial=Promise.resolve();const queue=[],waiters=[],trace=[];
 child.stderr.on('data',v=>stderr+=v);const exited=new Promise(r=>child.once('exit',r));createInterface({input:child.stdout}).on('line',line=>{const v=JSON.parse(line);if(waiters.length)waiters.shift()(v);else queue.push(v)});
 const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('RPC timeout '+stderr)),10000);waiters.push(v=>{clearTimeout(timer);resolve(v)})});
 const security={id:'US:SYNQUESTION:USD:stock',symbol:'SYNQUESTION',name:'隔离问题样本',venue:'US',currency:'USD',kind:'stock'};
 const rpc=operation=>{const task=serial.then(async()=>{const request={namespace:'guest',security,operation};child.stdin.write(JSON.stringify(request)+'\n');const reply=await next();trace.push({request,reply});if(reply.error)throw Error(reply.error);return reply.result;});serial=task.catch(()=>{});return task;};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let view,selection,mode='';
 const request=async op=>{const r=await rpc(op);if(mode==='lost'&&['research_question_save','research_question_revision_save'].includes(op.action))throw Error('drop committed reply');if(mode==='wrong-scope'&&op.action==='research_view')r.research_view.scope.owner='f'.repeat(32);if(mode==='wrong-body'&&op.action==='research_view')r.research_view.questions[0].revisions[0].answer='wrong';return r;};
 const render=()=>root.render(h(OrdinaryResearchDraftContext.Provider,{value:client},h(ResearchQuestions,{view,thesisId:selection.thesis_id,branch:'main',readonly:false,storageKind:'ordinary',request,onRead:v=>{view=v;render()}})));
 const settle=()=>new Promise(r=>setTimeout(r,80));
 const click=async text=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false,text);b.click();await settle();});
 const field=label=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);return e;};
 const change=async(label,value)=>act(async()=>{const e=field(label);assert.equal(e.disabled,false);Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLTextAreaElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await settle();});
 const check=async label=>act(async()=>{const e=field(label);assert.equal(e.disabled,false);e.click();await settle();});
 try{
  assert.equal((await next()).ready,true);const mapped=(await rpc({action:'accounts'})).securities[0];selection={catalog:mapped.catalog,entity:mapped.instrument,thesis_id:'6'.repeat(32),branch:'main'};view=(await rpc({action:'research_view',selection})).research_view;
  await act(async()=>{render();await settle();});await act(settle);
  if(phase===1){await change('研究问题正文','未提交问题冷恢复');await check('确认保存研究问题');}
  if(phase===2){assert.equal(field('研究问题正文').value,'未提交问题冷恢复');assert.equal(field('确认保存研究问题').checked,false);assert.equal(view.questions.length,0);await check('确认保存研究问题');mode='lost';await click('保存研究问题');assert.equal(field('研究问题正文').disabled,true);}
  if(phase===3){assert.equal(field('研究问题正文').value,'未提交问题冷恢复');assert.equal(field('研究问题正文').disabled,true);assert.equal(field('确认保存研究问题').checked,false);assert.equal(view.questions.length,1);mode='wrong-scope';await click('核对保存状态');assert.equal(field('研究问题正文').disabled,true);mode='';await click('核对保存状态');await click('修订问题与回答');await change('研究问题回答','恢复的回答草稿');await change('研究问题行动','核对下一份报告');await change('研究问题修订原因','补充观察');await check('确认研究问题修订');}
  if(phase===4){await click('修订问题与回答');assert.equal(field('研究问题回答').value,'恢复的回答草稿');assert.equal(field('确认研究问题修订').checked,false);assert.equal(view.questions[0].revisions,undefined);await check('确认研究问题修订');mode='lost';await click('保存问题修订');assert.equal(field('研究问题回答').disabled,true);}
  if(phase===5){await click('修订问题与回答');assert.equal(field('研究问题回答').value,'恢复的回答草稿');assert.equal(field('研究问题回答').disabled,true);assert.equal(field('确认研究问题修订').checked,false);mode='wrong-body';await click('核对问题修订');assert.equal(field('研究问题回答').disabled,true);mode='';await click('核对问题修订');assert.equal(host.querySelector('[aria-label="研究问题修订"]'),null);assert.equal(view.questions[0].revisions.length,1);await click('修订问题与回答');await change('研究问题回答','取消后不可恢复');await click('取消问题修订');}
  if(phase===6){assert.equal(view.questions.length,1);assert.equal(view.questions[0].revisions.length,1);await click('修订问题与回答');assert.equal(field('研究问题回答').value,'恢复的回答草稿');assert.equal(field('确认研究问题修订').checked,false);assert.equal(field('研究问题修订原因').value,'');await click('取消问题修订');}
  await act(settle);const storage=Array.from({length:window.localStorage.length},(_,i)=>{const k=window.localStorage.key(i);return [k,window.localStorage.getItem(k)];});await writeFile(join(dir,'browser-storage.json'),JSON.stringify(storage));
  await writeFile(join(dir,`phase-${phase}.json`),JSON.stringify({phase,trace,storage,stderr}));
 }finally{await act(async()=>root.unmount());host.remove();child.stdin.end();await exited;await server.close();await window.happyDOM.close();}
}
