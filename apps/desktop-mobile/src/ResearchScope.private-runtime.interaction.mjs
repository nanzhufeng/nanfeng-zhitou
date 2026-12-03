import assert from 'node:assert/strict';import {test,after} from 'node:test';import {spawn} from 'node:child_process';import {createInterface} from 'node:readline';import {writeFile} from 'node:fs/promises';import {Window} from 'happy-dom';import {createServer} from 'vite';
const window=new Window({url:'http://private-question.local.invalid'});for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx'),{PrivateDraftContext}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
const binary=process.env.NANFENG_PRIVATE_UI_RUNTIME;
test('private candidate parent discard and failed clear preserve scope through mobile Runtime and SQLCipher',{skip:!binary,timeout:60000},async()=>{
 const child=spawn(binary,['--private-opportunity','--private-summary-rpc'],{stdio:['pipe','pipe','pipe']});let stderr='',serial=Promise.resolve();const queue=[],waiters=[],trace=[];child.stderr.on('data',v=>stderr+=v);const exited=new Promise(r=>child.once('exit',r));createInterface({input:child.stdout}).on('line',line=>{if(!line.startsWith('{')){stderr+=line+'\n';return;}const v=JSON.parse(line);if(waiters.length)waiters.shift()(v);else queue.push(v)});
 const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('RPC timeout '+stderr)),15000);waiters.push(v=>{clearTimeout(timer);resolve(v)})});
 const rpc=operation=>{const task=serial.then(async()=>{child.stdin.write(JSON.stringify(operation)+'\n');const reply=await next();trace.push({operation,reply});if(reply.error)throw Error(reply.error);return reply;});serial=task.catch(()=>{});return task;};
 let ready,session=0,failClear=false;const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 const request=async op=>(await rpc(op)).finance;
 const client=()=>({scope:`private-candidate-${session}`,owner:ready.scope.owner,request:async operation=>{if(failClear&&operation.action==='save'&&operation.snapshot===null)throw Error('Synthetic draft transport unavailable');const r=await rpc({control:'private_draft',operation});assert.equal(r.profile.user_id,ready.scope.owner);assert.ok(r.private_task_draft);return r.private_task_draft;}});
 const render=()=>root.render(h(PrivateDraftContext.Provider,{value:client()},h(ResearchPanel,{readonly:false,securities:[{catalog:ready.scope.catalog,instrument:ready.scope.entity,symbol:'SYNPRIVATE'}],request})));
 const wait=()=>new Promise(r=>setTimeout(r,60));
 const field=label=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);return e;};
 const click=async text=>{await act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false,text);b.click();await wait();});await act(wait);};
 const change=async(label,value)=>{await act(async()=>{const e=field(label);assert.equal(e.disabled,false);const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await wait();});await act(wait);};
 const reopen=async()=>{await act(async()=>root.unmount());await rpc({control:'reopen'});session++;root=createRoot(host);await act(async()=>{render();await wait()});await act(wait);};
 try{
  ready=await next();assert.equal(ready.ready,true);await act(async()=>{render();await wait()});await change('研究证券',ready.scope.entity);await click('新建研究');
  const thesis=field('Thesis ID').value,scope={...ready.scope,thesis_id:thesis,branch:'main'};
  await change('候选研究标题','私人候选丢弃验收');await change('候选研究正文','尚未保存的私人判断');
  const read=async()=>(await rpc({control:'private_draft',operation:{action:'read',scope}})).private_task_draft;
  assert.equal((await read()).snapshot.input.title,'私人候选丢弃验收');
  await click('新建研究');failClear=true;await click('丢弃研究草稿并读取');assert.equal(field('Thesis ID').value,thesis);assert.ok((await read()).snapshot);
  failClear=false;await reopen();await change('研究证券',ready.scope.entity);await change('Thesis ID',thesis);await click('读取研究报告');assert.equal(field('候选研究标题').value,'私人候选丢弃验收',[...host.querySelectorAll('[role=status]')].map(e=>e.textContent).join(' | '));
  await click('新建研究');await click('丢弃研究草稿并读取');assert.equal((await read()).snapshot,null);
  await reopen();await change('研究证券',ready.scope.entity);await change('Thesis ID',thesis);await click('读取研究报告');assert.equal(field('候选研究标题').value,'');assert.equal((await read()).snapshot,null);
  assert.equal(trace.filter(x=>x.operation.action==='research_save').length,0);assert.equal(window.localStorage.length,0);assert.equal(window.sessionStorage.length,0);
 }finally{await act(async()=>root.unmount());host.remove();child.stdin.end();await exited;if(process.env.NANFENG_RESEARCH_TRANSCRIPT)await writeFile(process.env.NANFENG_RESEARCH_TRANSCRIPT,JSON.stringify({same_process_runtime_reopens:session,trace,stderr},null,2));}
});
