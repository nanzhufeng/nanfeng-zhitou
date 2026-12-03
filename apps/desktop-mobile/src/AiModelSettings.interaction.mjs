import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AiPanel}=await server.ssrLoadModule('/src/AiPanel.tsx');
const {ProviderKeyContext,ServiceSettingsContext}=await server.ssrLoadModule('/src/AiServiceConfiguration.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const stages=[['background_evidence','DeepSeek V4.1 Flash 1017'],['preliminary','DeepSeek V4 Pro 0813'],['core_judgment','GPT-6.1 Sol'],['independent_review','Claude Opus 5.5'],['extreme_review','Claude Fable 5.1'],['evidence_only','Grok 4.7']].map(([role,display_model])=>({role,display_model}));
function fixture(options={}){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let settings=structuredClone(options.settings??{revision:0,services:[]});const calls=[];
 const store={scope:'synthetic-owner:lease',writable:true,route:async(mode,risks,preparation)=>[...(preparation?[stages[0]]:[]),...(mode==='manual_quick'?[stages[1]]:mode==='manual_standard'?[stages[2]]:mode==='manual_deep'?[stages[2],stages[3]]:mode==='manual_extreme'?[stages[3],stages[4]]:mode==='realtime_sentiment'?[stages[5]]:[stages[1],stages[2]])],read:async()=>structuredClone(settings),readPending:async()=>[],save:async value=>{calls.push({kind:'settings',value:structuredClone(value)});settings={...value,revision:settings.revision+1};return structuredClone(settings)},...options.store};
 const writer=options.writer??(async(provider,secret)=>{calls.push({kind:'key',provider,synthetic:secret==='SYNTHETIC_NOT_A_REAL_KEY'});return {owner:'synthetic-owner',provider,id:'synthetic-reference',version:1}});
 const render=()=>h(ServiceSettingsContext.Provider,{value:store},h(ProviderKeyContext.Provider,{value:writer},h(AiPanel,{settingsOnly:true,readonly:false,securities:[],request:async()=>({})})));
 return {c,root,calls,store,render,settings:()=>settings,close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text||b.getAttribute('aria-label')===text);assert.ok(b,text);assert.equal(b.disabled,false,text);await act(async()=>b.click())}
async function role(c,name){const b=[...c.querySelectorAll('[aria-label="设置模型"] button')].find(b=>b.getAttribute('aria-label').endsWith(name));assert.ok(b);await act(async()=>b.click())}
async function input(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))})}

test('settings exposes every fixed responsibility and the provider/model browser without sending',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));
  assert.equal(f.c.querySelectorAll('[aria-label="设置模型"] [role="radio"]').length,6);
  assert.ok(f.c.querySelector('[aria-label="服务平台"]'));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');
  assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('one save securely stores a key and exact metadata; a second responsibility reuses its reference',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.equal(f.settings().revision,1);assert.equal(f.settings().services[0].provider.model_id,'deepseek/deepseek-v4-pro-0813');
  assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');
  await role(f.c,'核心判断');await click(f.c,'保存');
  assert.equal(f.settings().revision,2);assert.equal(f.settings().services.length,2);
  assert.equal(f.settings().services[1].provider.model_id,'openai/gpt-6.1-sol');
  assert.deepEqual(f.settings().services[1].credential,f.settings().services[0].credential);
  assert.equal(f.calls.filter(c=>c.kind==='key').length,1);
  assert.ok(!f.c.querySelector('.ai-route-summary').textContent.includes('待配置'),'saved services immediately update the new analysis route');
  assert.ok(!JSON.stringify(f.settings()).includes('SYNTHETIC_NOT_A_REAL_KEY'));
 }finally{await f.close()}
});

test('switching platform never carries another platform key; cancel restores the saved binding',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'显示 API Key');assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'text');
  await click(f.c,'DeepSeek');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');assert.equal(f.settings().services[0].provider.model_id,'deepseek-v4-pro');
  await click(f.c,'OpenRouter');assert.equal(f.c.querySelector('button[aria-label="显示 API Key"]').getAttribute('aria-pressed'),'false');
  assert.ok(!f.c.querySelector('.ai-provider-line').textContent.includes('已配置'),'another saved platform must not mark the current unsaved platform configured');
  await click(f.c,'取消修改');assert.equal(f.c.querySelector('[aria-label="服务平台"] button[aria-selected="true"]').textContent,'DeepSeek');assert.equal(f.calls.filter(c=>c.kind==='settings').length,1);
 }finally{await f.close()}
});

test('incomplete save receipt blocks retries until explicit reread and preserves unrelated services',async()=>{
 const untouched={...stages[0],provider:{provider:'custom-original',endpoint:'https://fixture.invalid/v1/chat/completions',model_id:'source-exact',verification:'configured'},credential:{owner:'synthetic-owner',provider:'custom-original',id:'original-reference',version:7}};
 const f=fixture({settings:{revision:4,services:[untouched]},store:{save:async()=>({revision:5,services:[]})}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.match(f.c.textContent,/保存结果待核对/);assert.equal([...f.c.querySelectorAll('button')].find(b=>b.textContent==='保存').disabled,true);
  assert.deepEqual(f.settings().services,[untouched]);await click(f.c,'重新读取模型设置');assert.ok(!f.c.textContent.includes('保存结果待核对'));
 }finally{await f.close()}
});

test('AI disabled is readable across all roles, has no key writes and cannot save',async()=>{
 const f=fixture({store:{writable:false}});try{await act(async()=>f.root.render(f.render()));await role(f.c,'极致审查');assert.match(f.c.querySelector('[role=radio][aria-checked=true]').textContent,/Claude Fable 5.1/);assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,true);assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('custom HTTPS metadata remains exact; invalid endpoint fails before secure key persistence',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await click(f.c,'自定义');await input(f.c,'自定义服务商','authorized-provider');await input(f.c,'自定义接口地址','http://fixture.invalid/v1/chat/completions');await input(f.c,'自定义模型标识','exact-private-model');await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');assert.match(f.c.textContent,/有效 HTTPS/);assert.equal(f.calls.length,0);
  await input(f.c,'自定义接口地址','https://fixture.invalid/v1/chat/completions');await click(f.c,'保存');assert.equal(f.settings().services[0].provider.model_id,'exact-private-model');
 }finally{await f.close()}
});

test('an old account key completion cannot save metadata into a replacement session',async()=>{
 let release;const f=fixture({writer:()=>new Promise(r=>release=r)});try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');f.store.scope='replacement-owner:lease';await act(async()=>f.root.render(f.render()));await act(async()=>release({owner:'old-owner',provider:'OpenRouter',id:'old-reference',version:1}));assert.equal(f.calls.filter(c=>c.kind==='settings').length,0);assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');
 }finally{await f.close()}
});

test('reopened settings can bind another model using the saved same-platform key without entering it again',async()=>{
 const first=fixture();let saved;
 try{await act(async()=>first.root.render(first.render()));await input(first.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(first.c,'保存');saved=structuredClone(first.settings())}finally{await first.close()}
 const f=fixture({settings:saved,writer:async()=>{throw Error('must reuse existing secure reference')}});
 try{await act(async()=>f.root.render(f.render()));await role(f.c,'核心判断');await click(f.c,'保存');assert.deepEqual(f.settings().services.find(s=>s.role==='core_judgment').credential,saved.services[0].credential);assert.equal(f.calls.filter(c=>c.kind==='key').length,0)}finally{await f.close()}
});

test('the initially selected unconfigured model can reuse a saved platform key on reopening',async()=>{
 const credential={owner:'synthetic-owner',provider:'OpenRouter',id:'saved-core-reference',version:1};
 const service={role:'core_judgment',display_model:'GPT-6.1 Sol',provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'openai/gpt-5.6-sol',verification:'configured'},credential};
 const f=fixture({settings:{revision:2,services:[service]},writer:async()=>{throw Error('must reuse key')}});
 try{await act(async()=>f.root.render(f.render()));await click(f.c,'保存');assert.deepEqual(f.settings().services.find(s=>s.role==='preliminary').credential,credential)}finally{await f.close()}
});

test('a full Native routing response never sends read-only route fields into the strict settings command',async()=>{
 let accepted=false;
 const f=fixture({store:{route:async()=>stages.map(s=>({...s,may_produce_investment_conclusion:true,provider:{provider_display:null,endpoint_configured:false,provider_model_id:null}})),save:async value=>{
  for(const service of value.services)assert.deepEqual(Object.keys(service).sort(),['credential','display_model','provider','role'],'matches Native Service with deny_unknown_fields');
  accepted=true;return {...value,revision:value.revision+1};
 }}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');assert.equal(accepted,true,'Native must accept the metadata schema');assert.equal(f.c.querySelector('[role=alert]'),null)}finally{await f.close()}
});

test('an edited key never transfers between different custom endpoints with the same provider label',async()=>{
 const service=(stage,endpoint,id)=>({...stage,provider:{provider:'authorized-provider',endpoint,model_id:id,verification:'configured'},credential:{owner:'synthetic-owner',provider:'authorized-provider',id,version:1}});
 const f=fixture({settings:{revision:1,services:[service(stages[1],'https://first.invalid/v1/chat/completions','first-key'),service(stages[2],'https://second.invalid/v1/chat/completions','second-key')]}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await role(f.c,'核心判断');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');assert.equal(f.c.querySelector('[aria-label="自定义接口地址"]').value,'https://second.invalid/v1/chat/completions');assert.equal(f.calls.length,0)}finally{await f.close()}
});

test('clicking the selected model does not erase an edited platform key',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await role(f.c,'初步分析');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'SYNTHETIC_NOT_A_REAL_KEY');assert.equal(f.calls.length,0)}finally{await f.close()}
});

test('changing model within one platform keeps its edited key, while changing platform clears it',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await role(f.c,'核心判断');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'SYNTHETIC_NOT_A_REAL_KEY');assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');await click(f.c,'DeepSeek');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');assert.equal(f.calls.length,0)}finally{await f.close()}
});

test('an in-flight billable connection test locks model, key and save until its receipt returns',async()=>{
 let release;
 const f=fixture({store:{connection:{supported:true,read:async()=>[],test:()=>new Promise(r=>release=r)}}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');await click(f.c,'测试连接');await act(async()=>f.c.querySelector('[aria-label="授权本次连接测试"]').click());await click(f.c,'发送本次连接测试');
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,true,'a new key cannot invalidate the live attempt');
  assert.equal(f.c.querySelector('#ai-service-editor').disabled,true,'platform and model browser is locked during sending');
  await act(async()=>release([]));assert.equal(f.c.querySelector('#ai-service-editor').disabled,false);
 }finally{await f.close()}
});

test('opening a legacy binding preserves its model and credential; explicit latest preset replaces only that role',async()=>{
 const credential={owner:'synthetic-owner',provider:'OpenRouter',id:'synthetic-legacy-reference',version:2};
 const legacy={role:'core_judgment',display_model:'GPT-5.6 Sol',provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'openai/gpt-5.6-sol',verification:'configured'},credential};
 const other={...legacy,role:'preliminary',display_model:'DeepSeek V4 Pro',provider:{...legacy.provider,model_id:'my-preserved-custom-model'}};
 const f=fixture({settings:{revision:5,services:[other,legacy]}});try{await act(async()=>f.root.render(f.render()));await role(f.c,'核心判断');assert.equal(f.calls.length,0);assert.deepEqual(f.settings().services,[other,legacy]);assert.ok(f.c.textContent.includes('openai/gpt-5.6-sol'));await click(f.c,'使用最新预设');assert.equal(f.settings().revision,5);await click(f.c,'保存');assert.equal(f.settings().services.length,2);assert.deepEqual(f.settings().services[0],other);const updated=f.settings().services[1];assert.equal(updated.display_model,'GPT-6.1 Sol');assert.equal(updated.provider.model_id,'openai/gpt-6.1-sol');assert.deepEqual(updated.credential,credential);assert.equal(f.calls.filter(c=>c.kind==='key').length,0)}finally{await f.close()}
});

for(const transition of ['owner','writable','A-B-A'])test(`model settings can save in a fresh ${transition} scope while the old key request is unresolved`,async()=>{
 let oldRelease;let writes=0;
 const f=fixture({writer:async(provider)=>{writes++;if(writes===1)return new Promise(resolve=>{oldRelease=resolve});return {owner:'new-owner',provider,id:'new-key-reference',version:1}}});
 try{
  await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,true);
  if(transition==='writable')f.store.writable=false;else f.store.scope='replacement-owner:lease';
  await act(async()=>f.root.render(f.render()));
  if(transition==='writable')f.store.writable=true;
  if(transition==='A-B-A')f.store.scope='synthetic-owner:lease';
  if(transition!=='owner')await act(async()=>f.root.render(f.render()));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,false,'new scope must not wait for the old key operation');
  assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.equal(f.calls.filter(c=>c.kind==='settings').length,1);
  assert.equal(f.settings().services[0].credential.id,'new-key-reference');
  await act(async()=>oldRelease({owner:'old-owner',provider:'OpenRouter',id:'old-key-reference',version:1}));
  assert.equal(f.calls.filter(c=>c.kind==='settings').length,1,'late old key must never save settings');
  assert.equal(f.settings().services[0].credential.id,'new-key-reference');
 }finally{await f.close()}
});

for(const oldOutcome of ['success','failure'])test(`late old settings ${oldOutcome} cannot unlock or alter a new pending save`,async()=>{
 const requests=[];const releases=[];
 const f=fixture({store:{save:value=>{requests.push(structuredClone(value));return new Promise((resolve,reject)=>releases.push({resolve,reject}))}}});
 try{
  await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.equal(requests.length,1);
  f.store.scope='replacement-owner:lease';await act(async()=>f.root.render(f.render()));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,false);
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');assert.equal(requests.length,2);
  await act(async()=>oldOutcome==='success'?releases[0].resolve({...requests[0],revision:1}):releases[0].reject(Error('SYNTHETIC_OLD_RECEIPT_LOST')));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,true,'new save remains pending despite the old finally');
  assert.equal([...f.c.querySelectorAll('button')].find(b=>b.textContent==='保存').disabled,true);
  assert.equal(f.c.querySelector('[role="alert"]'),null,'old receipt must not mark the new scope unknown');
  await act(async()=>releases[1].resolve({...requests[1],revision:1}));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,false);
  assert.equal(f.c.querySelector('[role="alert"]'),null);
  assert.equal(requests.length,2);
 }finally{await f.close()}
});
