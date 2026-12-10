import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,StrictMode}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {AiServiceConfiguration,ProviderKeyContext,ServiceSettingsContext}=await server.ssrLoadModule('/src/AiServiceConfiguration.tsx');
const {AiPanel}=await server.ssrLoadModule('/src/AiPanel.tsx');
const {AiConnectionTest}=await server.ssrLoadModule('/src/AiConnectionTest.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const route=[{role:'preliminary',display_model:'DeepSeek V4 Pro'}];
const reference={owner:'1'.repeat(32),provider:'synthetic-provider',id:'2'.repeat(32),version:1};

test('restored nonempty definition remains visible and unbound while AI is disabled',async()=>{
 const {c,root}=setup();let configuration='unset',writes=0;
 const definition={...route[0],provider:'synthetic-provider',endpoint:'https://synthetic.example.invalid/v1/chat/completions',model_id:'restored-model'};
 const store={scope:'restored:lease',writable:false,read:async()=>({revision:2,services:[]}),readPending:async()=>[definition],save:async()=>{writes++;throw Error()}};
 try{await act(async()=>root.render(h(ServiceSettingsContext.Provider,{value:store},h(AiServiceConfiguration,{mode:'manual_quick',risks:[],includePreparation:false,onChange:v=>configuration=v,loadRoute:async()=>route}))));
  assert.match(c.textContent,/恢复定义待绑定 1 项/);assert.equal(c.querySelector('[aria-label="AI服务商0"]').value,definition.provider);assert.equal(c.querySelector('[aria-label="AI端点0"]').value,definition.endpoint);assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'restored-model');assert.equal(c.querySelector('[aria-label="AI密钥0"]').value,'');assert.equal(configuration,null);assert.equal(writes,0);assert.equal(c.querySelector('fieldset').disabled,true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('service save rejects mismatched receipt, and cancelled drafts leave the original settings unchanged',async()=>{
 const {c,root}=setup();let configuration=null,writes=0;
 const original={revision:3,services:[{...route[0],provider:{provider:reference.provider,endpoint:'https://synthetic.example.invalid/v1/chat/completions',model_id:'original-model',verification:'configured'},credential:reference}]};
 const store={scope:'A:lease',writable:true,read:async()=>structuredClone(original),save:async()=>{writes++;return {revision:4,services:[]}}};
 const onChange=v=>configuration=v;
 const render=()=>h(ServiceSettingsContext.Provider,{value:store},h(AiServiceConfiguration,{mode:'manual_quick',risks:[],includePreparation:false,onChange,loadRoute:async()=>route}));
 try{await act(async()=>root.render(render()));await change(c,'AI实际模型0','cancelled-model');await click(c,'放弃服务修改，使用最新已读设置');assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'original-model');await act(async()=>root.render(null));
  assert.equal(writes,0);await act(async()=>root.render(render()));assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'original-model');
  await change(c,'AI实际模型0','new-model');await click(c,'将逐职责配置用于新任务');
  assert.equal(writes,1);assert.equal(configuration,null,'mismatched Native receipt cannot activate requested configuration');
  assert.ok(!c.textContent.includes('本人服务设置已保存'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('lost service save response locks resend and reopening reads the committed configuration once',async()=>{
 const {c,root}=setup();let writes=0,configuration=null;
 let saved={revision:3,services:[{...route[0],provider:{provider:reference.provider,endpoint:'https://synthetic.example.invalid/v1/chat/completions',model_id:'original-model',verification:'configured'},credential:reference}]};
 const store={scope:'A:lease',writable:true,read:async()=>structuredClone(saved),save:async value=>{writes++;saved={revision:value.revision+1,services:structuredClone(value.services)};throw Error('lost reply')}};
 const onChange=v=>configuration=v;const render=()=>h(ServiceSettingsContext.Provider,{value:store},h(AiServiceConfiguration,{mode:'manual_quick',risks:[],includePreparation:false,onChange,loadRoute:async()=>route}));
 try{await act(async()=>root.render(render()));await change(c,'AI实际模型0','committed-model');await click(c,'将逐职责配置用于新任务');
  assert.equal(configuration,null);assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='将逐职责配置用于新任务').disabled,true);
  await act(async()=>root.render(null));await act(async()=>root.render(render()));
  assert.equal(writes,1);assert.equal(saved.revision,4);assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'committed-model');assert.equal(configuration.stages[0].provider.model_id,'committed-model');
 }finally{await act(async()=>root.unmount());c.remove()}
});
async function change(c,label,value){const f=c.querySelector(`[aria-label="${label}"]`);assert.ok(f,label);await act(async()=>{const p=f.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(f,value);f.dispatchEvent(new window.Event(f.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,label){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false,label);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,15))})}
async function check(c,label){const f=c.querySelector(`[aria-label="${label}"]`);assert.ok(f,label);await act(async()=>f.click())}
function setup(){const c=document.createElement('div');document.body.append(c);return {c,root:createRoot(c)}}
const connectionService={...route[0],provider:{provider:reference.provider,endpoint:'https://synthetic.example.invalid/v1/chat/completions',model_id:'synthetic-model',verification:'configured'},credential:reference};
function connectionView(status='response_verified',current_session=true){return {current_session,receipt:{version:1,settings_revision:1,service:connectionService,session_hash:'a'.repeat(64),attempt_id:'b'.repeat(32),started_ms:1,elapsed_ms:2,status,actual_model:status==='response_verified'?'synthetic-model':null,usage:{input_tokens:11,output_tokens:7,kind:'reported'},cost:'unknown'}}}
test('connection settings sends once when the confirmation dialog is accepted',async()=>{
 const {c,root}=setup();const calls=[];const onChange=()=>{};
 const store={scope:'A:lease',writable:true,read:async()=>({revision:1,services:[connectionService]}),save:async v=>v,connection:{read:async()=>[],test:async(...args)=>{calls.push(args);return [connectionView()]}}};
 try{await act(async()=>root.render(h(ServiceSettingsContext.Provider,{value:store},h(AiServiceConfiguration,{mode:'manual_quick',risks:[],includePreparation:false,onChange,loadRoute:async()=>route}))));
  assert.equal(calls.length,0);await click(c,'审阅单次连接测试');
  const dialog=c.querySelector('dialog[open]');assert.ok(dialog);assert.equal(dialog.querySelector('input[type="checkbox"]'),null);
  assert.match(dialog.textContent,/只发送一条测试消息，可能产生费用/);assert.equal(calls.length,0);
  await click(c,'确认测试');assert.equal(calls.length,1);assert.deepEqual(calls[0],[1,connectionService,true,false]);assert.match(c.textContent,/本次响应已核验/);
  await click(c,'审阅单次连接测试');assert.ok(c.querySelector('dialog[open]'));await click(c,'取消');assert.equal(calls.length,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('connection unknown result needs a separate retry acknowledgement even after a new lease',async()=>{
 const {c,root}=setup();const calls=[];const store={read:async()=>[connectionView('result_unknown',false)],test:async(...args)=>{calls.push(args);return [connectionView('authentication')]}};
 try{await act(async()=>root.render(h(AiConnectionTest,{store,scope:'A:new-lease',revision:1,service:connectionService,enabled:true})));
  await click(c,'审阅单次连接测试');assert.equal(c.querySelector('[aria-label="确认未知测试可能重复计费"]').checked,false);
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='确认重试').disabled,true);await check(c,'确认未知测试可能重复计费');await click(c,'确认重试');
  assert.equal(calls.length,1);assert.equal(calls[0][3],true);assert.match(c.textContent,/鉴权失败/);assert.match(c.textContent,/费用未知/);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('a lost connection response requires repeat-charge acknowledgement even if history is unavailable',async()=>{
 const {c,root}=setup();let calls=0;
 const store={read:async()=>{throw Error('unavailable')},test:async()=>{calls++;throw Error('response lost')}};
 try{
  await act(async()=>root.render(h(AiConnectionTest,{store,scope:'A:lease',revision:1,service:connectionService,enabled:true,compact:true})));
  await click(c,'测试连接');await click(c,'确认测试');assert.equal(calls,1);
  await click(c,'测试连接');assert.ok(c.querySelector('[aria-label="确认未知测试可能重复计费"]'));
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='确认重试').disabled,true);
  await click(c,'取消');assert.equal(calls,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('connection late response cannot apply after config change, lease change or real unmount',async()=>{
 for(const change of ['config','lease','toggle','unmount']){const {c,root}=setup();let release;let calls=0;const store={read:async()=>[],test:async()=>{calls++;return new Promise(r=>release=()=>r([connectionView()]))}};
   try{const render=(scope='A:lease',revision=1,enabled=true)=>h(AiConnectionTest,{store,scope,revision,service:connectionService,enabled});
   await act(async()=>root.render(render()));await click(c,'审阅单次连接测试');await click(c,'确认测试');assert.equal(calls,1);
   await act(async()=>root.render(change==='unmount'?null:render(change==='lease'?'A:new-lease':'A:lease',change==='config'?2:1)));
   if(change==='toggle'){await act(async()=>root.render(render('A:lease',1,false)));await act(async()=>root.render(render()));}
   await act(async()=>release());assert.ok(!c.textContent.includes('本次响应已核验'));assert.equal(calls,1);
   if(change!=='unmount'){await click(c,'审阅单次连接测试');assert.ok(c.querySelector('dialog[open]'));}
  }finally{await act(async()=>root.unmount());c.remove()}
 }
});
test('connection AI-off shows history but never enables testing or claims current availability',async()=>{
 const {c,root}=setup();let calls=0;const store={read:async()=>[connectionView('response_verified',false)],test:async()=>{calls++;return []}};
 try{await act(async()=>root.render(h(AiConnectionTest,{store,scope:'A:new-lease',revision:1,service:connectionService,enabled:false})));
  assert.match(c.textContent,/历史回执.*当前配置或会话未核验/);assert.match(c.textContent,/历史响应不保证现在可调用/);
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='审阅单次连接测试').disabled,true);assert.equal(calls,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('unsupported platform reads safe history and disables connection sending even with AI permission',async()=>{
 const {c,root}=setup();let calls=0;const store={supported:false,read:async()=>[],test:async()=>{calls++;throw Error('must not send')}};
 try{await act(async()=>root.render(h(AiConnectionTest,{store,scope:'A:lease',revision:1,service:connectionService,enabled:true})));
  assert.ok(c.textContent.includes('当前平台尚未接通连接测试'));assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='审阅单次连接测试').disabled,true);assert.equal(calls,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('independent settings are reachable with zero securities and valuations, including AI-off read-only echo',async()=>{
 const {c,root}=setup();const requests=[];let writes=0,keys=0;
 window.__TAURI_INTERNALS__={invoke:async cmd=>{assert.equal(cmd,'identity_ai_route');return route}};
 const service={...route[0],provider:{provider:reference.provider,endpoint:'https://synthetic.example.invalid/v1/chat/completions',model_id:'synthetic-exact-model',verification:'configured'},credential:reference};
 const saved={revision:3,services:[service]};
 const render=writable=>h(ServiceSettingsContext.Provider,{value:{scope:'A:lease',writable,read:async()=>saved,save:async v=>{writes++;return v}}},h(ProviderKeyContext.Provider,{value:async()=>{keys++;return reference}},h(AiPanel,{readonly:!writable,settingsReadonly:false,securities:[],request:async o=>{requests.push(o);return {}}})));
 try{await act(async()=>root.render(render(true)));assert.ok(c.querySelector('[aria-label="独立AI服务设置"]'));assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'synthetic-exact-model');assert.equal(requests.length,0);assert.equal(c.querySelector('[aria-label="AI估值版本"]'),null);
  await act(async()=>root.render(render(false)));assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'synthetic-exact-model');assert.equal(c.querySelector('[aria-label="AI实际模型0"]').closest('fieldset').disabled,true);assert.ok(c.textContent.includes('AI 已关闭'));assert.ok(c.textContent.includes('当前可调用性与凭据可读性未知'));assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='将逐职责配置用于新任务').disabled,true);assert.equal(writes,0);assert.equal(keys,0);assert.equal(requests.length,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('owner service settings survive remount and routing changes without losing other roles; conflict stays unapplied',async()=>{
 const {c,root}=setup();let config=null,conflict=false;let saved={revision:0,services:[]};
 const store={scope:'owner-A:lease',read:async()=>structuredClone(saved),save:async v=>{if(conflict||v.revision!==saved.revision)throw Error('conflict');saved={revision:v.revision+1,services:structuredClone(v.services)};return structuredClone(saved)}};
 const onChange=v=>config=v,saveKey=async()=>reference;
 const render=(mode,stages)=>h(ServiceSettingsContext.Provider,{value:store},h(AiServiceConfiguration,{mode,risks:[],includePreparation:false,onChange,saveKey,loadRoute:async()=>stages}));
 try{await act(async()=>root.render(render('manual_quick',route)));
  await change(c,'AI服务商0',reference.provider);await change(c,'AI端点0','https://synthetic.example.invalid/v1/chat/completions');await change(c,'AI实际模型0','synthetic-exact-model');await change(c,'AI密钥0','synthetic-key');await click(c,'安全保存本机凭据 · 职责 1');await click(c,'将逐职责配置用于新任务');assert.equal(saved.revision,1);
  await act(async()=>root.render(null));await act(async()=>root.render(render('manual_quick',route)));
  assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'synthetic-exact-model');assert.deepEqual(config.stages[0].credential,reference);assert.ok(c.textContent.includes('当前可调用性与凭据可读性未知'));assert.equal(c.querySelector('[aria-label="AI密钥0"]').value,'');
  await act(async()=>root.render(render('manual_standard',[{role:'core_judgment',display_model:'GPT-5.6 Sol'}])));assert.equal(config,null);
  await change(c,'AI服务商0',reference.provider);await change(c,'AI端点0','https://synthetic.example.invalid/v1/chat/completions');await change(c,'AI实际模型0','synthetic-sol');await change(c,'AI密钥0','synthetic-key');await click(c,'安全保存本机凭据 · 职责 1');await click(c,'将逐职责配置用于新任务');assert.equal(saved.services.length,2);
  await act(async()=>root.render(render('manual_quick',route)));assert.equal(c.querySelector('[aria-label="AI实际模型0"]').value,'synthetic-exact-model');
  const before=structuredClone(saved);conflict=true;await change(c,'AI实际模型0','changed');await click(c,'将逐职责配置用于新任务');assert.equal(config,null);assert.deepEqual(saved,before);assert.ok(c.textContent.includes('保存结果待核对'));assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='将逐职责配置用于新任务').disabled,true);
  const other={scope:'owner-B:new-lease',read:async()=>({revision:0,services:[]}),save:async()=>{throw Error()}};
  await act(async()=>root.render(h(ServiceSettingsContext.Provider,{value:other},h(AiServiceConfiguration,{mode:'manual_quick',risks:[],includePreparation:false,onChange,saveKey,loadRoute:async()=>route}))));
  assert.equal(config,null);assert.equal(c.querySelector('[aria-label="AI服务商0"]').value,'');
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('late ai_prepare after session change never restores preview or authorization',async()=>{
 const {c,root}=setup();let release;const requests=[];
 const request=async o=>{requests.push(o);if(o.action==='ai_view')return {ai_view:{tasks:[task('local',true)],facts:[]}};if(o.action==='ai_prepare')return new Promise(r=>release=()=>r({ai_preview:{token:'old-session-token',command:o.command,report:task('local',true)}}));return {}};
 const render=scope=>h(ServiceSettingsContext.Provider,{value:{scope,read:async()=>({revision:0,services:[]}),save:async v=>v}},h(AiPanel,{readonly:false,securities:[],request}));
 try{await act(async()=>root.render(render('A:lease-1')));await click(c,'读取AI任务与本地估值');await change(c,'AI任务选择','local');await click(c,'预览推进下一AI阶段');
  await act(async()=>root.render(render('A:lease-2')));await act(async()=>release());
  assert.equal(c.querySelector('[aria-label="AI动作预览"]'),null);assert.ok(requests.some(o=>o.action==='ai_send_cancel'&&o.token==='old-session-token'));assert.ok(!requests.some(o=>o.action==='ai_confirm'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('unmounted ai_prepare late cancellation targets its token and preserves newer same-lease preview',async()=>{
 const {c,root}=setup();let release,calls=0,nativePending;const requests=[];
 const request=async o=>{requests.push(o);if(o.action==='ai_view')return {ai_view:{tasks:[task('local',true)],facts:[]}};
  if(o.action==='ai_prepare'){calls++;const response={ai_preview:{token:calls===1?'old-page-token':'new-page-token',command:o.command,report:task('local',true)}};nativePending=response.ai_preview.token;if(calls===1)return new Promise(r=>release=()=>r(response));return response;}
  if(o.action==='ai_send_cancel'&&(!o.token||o.token===nativePending))nativePending=null;return {}};
 const render=()=>h(AiPanel,{readonly:false,securities:[],request});
 try{await act(async()=>root.render(render()));await click(c,'读取AI任务与本地估值');await change(c,'AI任务选择','local');await click(c,'预览推进下一AI阶段');await act(async()=>root.render(null));
  await act(async()=>root.render(render()));await click(c,'读取AI任务与本地估值');await change(c,'AI任务选择','local');await click(c,'预览推进下一AI阶段');assert.equal(nativePending,'new-page-token');
  await act(async()=>release());assert.equal(nativePending,'new-page-token');assert.ok(c.querySelector('[aria-label="AI动作预览"]'));assert.equal(c.querySelector('[aria-label="确认冻结AI动作"]').checked,false);
  assert.ok(requests.some(o=>o.action==='ai_send_cancel'&&o.token==='old-page-token'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('StrictMode secure save succeeds, editing a new Key invalidates the old reference and failure leaks no secret',async()=>{
 const {c,root}=setup();let configuration=null,calls=0;const onChange=v=>configuration=v;
 const saveKey=async(provider,secret)=>{calls++;assert.equal(provider,reference.provider);assert.equal(secret,'synthetic-key');if(calls>1)throw Error('synthetic-key never display');return reference};
 try{await act(async()=>root.render(h(StrictMode,null,h(AiServiceConfiguration,{mode:'manual_quick',risks:[],includePreparation:false,onChange,saveKey,loadRoute:async()=>route}))));
  await change(c,'AI服务商0',reference.provider);await change(c,'AI端点0','https://synthetic.example.invalid/v1/chat/completions');await change(c,'AI实际模型0','synthetic-exact-model');await change(c,'AI密钥0','synthetic-key');
  assert.equal(c.querySelector('[aria-label="AI密钥0"]').type,'password');
  await click(c,'安全保存本机凭据 · 职责 1');assert.equal(c.querySelector('[aria-label="AI密钥0"]').value,'');
  await click(c,'将逐职责配置用于新任务');assert.deepEqual(configuration.stages[0].credential,reference);assert.ok(!JSON.stringify(configuration).includes('synthetic-key'));
  await change(c,'AI密钥0','synthetic-key');assert.equal(configuration,null);assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='将逐职责配置用于新任务').disabled,true);
  await click(c,'安全保存本机凭据 · 职责 1');assert.ok(!c.textContent.includes('synthetic-key'));assert.equal(configuration,null);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('late route and credential receipts are rejected after route change or unmount',async()=>{
 const {c,root}=setup();let resolveRoute,resolveKey,configuration='unset',updates=0;
 const onChange=v=>{configuration=v;updates++};const props={mode:'manual_quick',risks:[],includePreparation:false,onChange,saveKey:()=>new Promise(r=>resolveKey=r)};
 try{await act(async()=>root.render(h(AiServiceConfiguration,{...props,loadRoute:()=>new Promise(r=>resolveRoute=r)})));
  await act(async()=>root.render(h(AiServiceConfiguration,{...props,mode:'manual_standard',loadRoute:async()=>[{role:'core_judgment',display_model:'GPT-5.6 Sol'}]})));
  await act(async()=>resolveRoute(route));assert.match(c.textContent,/Sol/);assert.ok(!c.textContent.includes('DeepSeek Pro'));
  await change(c,'AI服务商0',reference.provider);await change(c,'AI密钥0','synthetic-key');await click(c,'安全保存本机凭据 · 职责 1');
  await act(async()=>root.unmount());const count=updates;await act(async()=>resolveKey(reference));assert.equal(updates,count);assert.equal(configuration,null);
 }finally{c.remove()}
});
const task=(id,local)=>({task:{id,purpose:id,privacy:{local_only:local},source_fingerprint:'fingerprint',plan:{requested_mode:'manual_quick',effective_mode:'manual_quick',stages:[{display_model:'DeepSeek V4 Pro'}]}},state:'queued',next_stage:0,known_cost:'0',unknown_cost_attempts:[],remaining_budget:'3',stages:[{stage_id:'stage',index:0,role:'preliminary',attempts:[{id:'attempt',provider:{model_id:'synthetic-exact-model'}}]}]});
test('ordinary new-task UI obtains a safe Key reference and freezes actual service configuration without sending',async()=>{
 const {c,root}=setup();const commands=[];let created,releasePreview;
 window.__TAURI_INTERNALS__={invoke:async cmd=>{assert.equal(cmd,'identity_ai_route');return route}};
 const request=async o=>{commands.push(o);if(o.action==='ai_view')return {ai_view:{tasks:[],facts:[]}};if(o.action==='valuation_view')return {valuation_view:{facts:[{kind:'publication',value:{id:'valuation',version:1}}]}};if(o.action==='ai_prepare'){created=o.command;return new Promise(resolve=>releasePreview=()=>resolve({ai_preview:{token:'create-token',command:created,report:task('new',false)}}))}throw Error(o.action)};
 try{await act(async()=>root.render(h(ProviderKeyContext.Provider,{value:async()=>reference},h(AiPanel,{readonly:false,securities:[{catalog:'catalog',instrument:'entity',symbol:'FIX'}],request}))));
  await change(c,'AI输入证券','entity');await click(c,'读取AI任务与本地估值');await change(c,'AI估值版本','valuation');await change(c,'AI任务模式','manual_quick');await check(c,'允许本地AI读取研究估值');await check(c,'新任务使用外部AI服务');
  await change(c,'AI服务商0',reference.provider);await change(c,'AI端点0','https://synthetic.example.invalid/v1/chat/completions');await change(c,'AI实际模型0','synthetic-exact-model');await change(c,'AI密钥0','synthetic-key');await click(c,'安全保存本机凭据 · 职责 1');await click(c,'将逐职责配置用于新任务');await click(c,'预览创建AI任务');
  assert.deepEqual(created.external.stages[0].credential,reference);assert.equal(created.external.stages[0].provider.model_id,'synthetic-exact-model');assert.ok(!JSON.stringify(commands).includes('synthetic-key'));assert.ok(!commands.some(o=>o.action==='ai_send_confirm'));
  assert.equal(c.querySelector('[aria-label="AI服务与逐职责配置"]').parentElement.disabled,true,'service configuration is locked while its create preview is pending');assert.equal(c.querySelector('[aria-label="AI任务模式"]').disabled,true);assert.equal(c.querySelector('[aria-label="AI任务目的"]').disabled,true);
  await act(async()=>releasePreview());
  await check(c,'确认冻结AI动作');await change(c,'AI任务目的','new purpose');assert.equal(c.querySelector('[aria-label="AI动作预览"]'),null);assert.equal(commands.at(-1).action,'ai_send_cancel');
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('external tasks cancel the exact request on dismissal and send once on explicit confirmation',async()=>{
 const {c,root}=setup();const commands=[];const view={tasks:[task('external',false),task('local',true)],facts:[]};
 const request=async o=>{commands.push(o);if(o.action==='ai_send_prepare')return {ai_send_preview:{token:'send-token',task_id:o.task_id,provider:{provider:reference.provider,model_id:'synthetic-exact-model',endpoint:'https://synthetic.example.invalid/v1/chat/completions'},credential:reference,input_bytes:20,reservation:'1',stage_index:0}};return {ai_view:view}};
 try{await act(async()=>root.render(h(AiPanel,{readonly:false,securities:[],request})));await click(c,'读取AI任务与本地估值');await change(c,'AI任务选择','external');
  assert.equal(c.querySelector('[aria-label="AI合成结果JSON"]'),null);assert.ok(![...c.querySelectorAll('button')].some(b=>b.textContent==='预览推进下一AI阶段'));assert.ok(c.textContent.includes('预览登记结果未知'));
  await click(c,'发送给 AI');assert.ok(c.querySelector('dialog[open]'));assert.ok(!commands.some(o=>o.action==='ai_send_confirm'));
  await change(c,'AI任务选择','local');assert.ok(c.querySelector('[aria-label="AI合成结果JSON"]'));await change(c,'AI任务选择','external');assert.equal(c.querySelector('[aria-label="确认发送给 AI"]'),null);
  await click(c,'发送给 AI');await click(c,'取消发送');assert.equal(c.querySelector('[aria-label="确认发送给 AI"]'),null);assert.deepEqual(commands.at(-1),{action:'ai_send_cancel',token:'send-token'});assert.ok(!commands.some(o=>o.action==='ai_send_confirm'));
  await click(c,'发送给 AI');
  const dialog=c.querySelector('[aria-label="确认发送给 AI"]');
  assert.match(dialog.textContent,/synthetic\.example\.invalid/);
  assert.equal(dialog.querySelector('input[type="checkbox"]'),null);
  const confirm=[...dialog.querySelectorAll('button')].find(button=>button.textContent==='确认发送');
  await act(async()=>{confirm.click();confirm.click()});
  assert.deepEqual(commands.filter(o=>o.action==='ai_send_confirm'),[{action:'ai_send_confirm',token:'send-token',confirmed:true}]);
  assert.equal(c.querySelector('dialog[open]'),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});
