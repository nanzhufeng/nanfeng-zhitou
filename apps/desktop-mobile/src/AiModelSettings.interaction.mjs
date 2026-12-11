import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AiModelSettings}=await server.ssrLoadModule('/src/AiModelSettings.tsx');
const {ProviderKeyContext,ServiceSettingsContext}=await server.ssrLoadModule('/src/AiServiceConfiguration.tsx');
const {platformOf}=await server.ssrLoadModule('/src/aiServicePresets.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const stages=[['background_evidence','DeepSeek V4.1 Flash 1017'],['preliminary','DeepSeek V4 Pro 0813'],['core_judgment','GPT-6.2 Sol'],['independent_review','Claude Opus 5.5'],['extreme_review','Claude Fable 5.2']].map(([role,display_model])=>({role,display_model}));
function fixture(options={}){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let settings=structuredClone(options.settings??{revision:0,services:[]});const calls=[];
 const store={scope:'synthetic-owner:lease',writable:true,route:async(mode,risks,preparation)=>[...(preparation?[stages[0]]:[]),...(mode==='manual_quick'?[stages[1]]:mode==='manual_standard'?[stages[2]]:mode==='manual_deep'?[stages[2],stages[3]]:mode==='manual_extreme'?[stages[3],stages[4]]:mode==='realtime_sentiment'?[stages[5]]:[stages[1],stages[2]])],read:async()=>structuredClone(settings),readPending:async()=>[],save:async value=>{calls.push({kind:'settings',value:structuredClone(value)});settings={...value,revision:settings.revision+1};return structuredClone(settings)},...options.store};
 const writer=options.writer??(async(provider,secret)=>{calls.push({kind:'key',provider,synthetic:secret==='SYNTHETIC_NOT_A_REAL_KEY'});return {owner:'synthetic-owner',provider,id:'synthetic-reference',version:1}});
 const render=()=>h(ServiceSettingsContext.Provider,{value:store},h(ProviderKeyContext.Provider,{value:writer},h(AiModelSettings)));
 return {c,root,calls,store,render,settings:()=>settings,close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text||text==='保存'&&b.textContent==='保存线路'||b.getAttribute('aria-label')===text);assert.ok(b,text);assert.equal(b.disabled,false,text);await act(async()=>b.click())}
async function role(c,name){const b=[...c.querySelectorAll('[aria-label="设置模型"] button')].find(b=>b.getAttribute('aria-label').endsWith(name));assert.ok(b);await act(async()=>b.click())}
const keyValue=c=>c.querySelector('[aria-label="API Key"]').value;
async function input(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))})}

test('settings exposes every fixed responsibility and the provider/model browser without sending',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));
  const models=f.c.querySelectorAll('[aria-label="设置模型"] [role="radio"]');
  assert.equal(models.length,5);
  assert.deepEqual([...f.c.querySelectorAll('[role="tab"]')].map(tab=>tab.textContent),['OpenRouter','DeepSeek']);
  assert.deepEqual([...models].map(model=>model.querySelector('strong').textContent),stages.map(stage=>stage.display_model));
  assert.ok(f.c.querySelector('[aria-label="服务平台"]'));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');
  assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('one save securely stores a key and exact metadata; a second responsibility reuses its reference',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.equal(f.settings().revision,1);assert.equal(f.settings().services[0].provider.model_id,'deepseek/deepseek-v4-pro-0813');
  assert.match(keyValue(f.c),/^•{32}$/);
  await role(f.c,'核心判断');
  assert.match(f.c.querySelector('.ai-model-heading').textContent,/服务商已配置/);
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.equal(f.settings().revision,1,'browsing a model does not write its route or the shared key');
  await click(f.c,'保存线路');
  assert.equal(f.settings().revision,2);assert.equal(f.settings().services.length,2);
  assert.equal(f.settings().services[1].provider.model_id,'openai/gpt-6.2-sol');
  assert.deepEqual(f.settings().services[1].credential,f.settings().services[0].credential);
  assert.equal(f.calls.filter(c=>c.kind==='key').length,1);
  assert.match(f.c.querySelector('.ai-model-heading').textContent,/已配置/);
  assert.ok(!JSON.stringify(f.settings()).includes('SYNTHETIC_NOT_A_REAL_KEY'));
 }finally{await f.close()}
});

test('saving each provider on the same model role keeps both keys after a cold reopen',async()=>{
 const keyFor={OpenRouter:'FIXTURE_OPENROUTER_KEY',DeepSeek:'FIXTURE_DEEPSEEK_KEY'};
 const references={OpenRouter:{owner:'synthetic-owner',provider:'OpenRouter',id:'router-reference',version:1},
  DeepSeek:{owner:'synthetic-owner',provider:'DeepSeek',id:'deepseek-reference',version:1}};
 const writer=async(provider,key)=>{assert.equal(key,keyFor[provider]);return references[provider];};
 for(const first of ['OpenRouter','DeepSeek']){
  const second=first==='OpenRouter'?'DeepSeek':'OpenRouter';
  let persisted={revision:0,services:[],provider_keys:[]};
  const ownedKeys=new Map();
  let writes=0;
  const f=fixture({writer:async(...args)=>{writes++;return writer(...args)},store:{read:async()=>structuredClone(persisted),save:async value=>{
   assert.equal(value.revision,persisted.revision);
   assert.equal(value.services.length,1);
   const {provider,credential}=value.services[0];
   ownedKeys.set(platformOf(provider.provider,provider.endpoint),{endpoint:provider.endpoint,credential});
   persisted={revision:value.revision+1,services:value.services,provider_keys:[...ownedKeys.values()]};
   return structuredClone(persisted);
  }}});
  try{
   await act(async()=>f.root.render(f.render()));
   if(first!=='OpenRouter')await click(f.c,first);
   await input(f.c,'API Key',keyFor[first]);await click(f.c,'保存');
   await click(f.c,second);
   await input(f.c,'API Key',keyFor[second]);await click(f.c,'保存');
   await click(f.c,first);
   assert.match(keyValue(f.c),/^•{32}$/);
   await click(f.c,'保存');
   assert.equal(writes,2,'Rebinding a model uses the retained key without asking for it again');
   assert.equal(persisted.services[0].provider.provider,first);
  }finally{await f.close()}
  const g=fixture({settings:persisted,store:{reveal:async ref=>{assert.deepEqual(ref,references[ref.provider]);return keyFor[ref.provider];}}});
  try{
   await act(async()=>g.root.render(g.render()));
   assert.match(keyValue(g.c),/^•{32}$/);
   await click(g.c,'显示 API Key');
   assert.equal(keyValue(g.c),keyFor[first]);
   await click(g.c,second);
   assert.match(keyValue(g.c),/^•{32}$/);
   await click(g.c,'显示 API Key');
   assert.equal(keyValue(g.c),keyFor[second]);
  }finally{await g.close()}
 }
});

test('switching platform never carries another platform key; cancel restores the saved binding',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'显示 API Key');assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'text');
  await click(f.c,'DeepSeek');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');assert.equal(f.settings().services[0].provider.model_id,'deepseek-v4-pro');
  await click(f.c,'OpenRouter');assert.equal(f.c.querySelector('button[aria-label="显示 API Key"]').getAttribute('aria-pressed'),'false');
  assert.ok(!f.c.querySelector('.ai-model-heading').textContent.includes('已配置'),'another saved platform must not mark the current unsaved platform configured');
  await click(f.c,'取消修改');assert.equal(f.c.querySelector('[aria-label="服务平台"] button[aria-selected="true"]').textContent,'DeepSeek');assert.equal(f.calls.filter(c=>c.kind==='settings').length,1);
 }finally{await f.close()}
});

test('incomplete save receipt blocks retries until explicit reread and preserves unrelated services',async()=>{
 const untouched={...stages[0],provider:{provider:'custom-original',endpoint:'https://fixture.invalid/v1/chat/completions',model_id:'source-exact',verification:'configured'},credential:{owner:'synthetic-owner',provider:'custom-original',id:'original-reference',version:7}};
 const f=fixture({settings:{revision:4,services:[untouched]},store:{save:async()=>({revision:5,services:[]})}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.match(f.c.textContent,/保存结果待核对/);assert.equal([...f.c.querySelectorAll('button')].find(b=>/^保存(?:线路)?$/.test(b.textContent)).disabled,true);
  assert.deepEqual(f.settings().services,[untouched]);await click(f.c,'重新读取模型设置');assert.ok(!f.c.textContent.includes('保存结果待核对'));
 }finally{await f.close()}
});

test('AI disabled is readable across all roles, has no key writes and cannot save',async()=>{
 const f=fixture({store:{writable:false}});try{await act(async()=>f.root.render(f.render()));await role(f.c,'极致审查');assert.match(f.c.querySelector('[role=radio][aria-checked=true]').textContent,/Claude Fable 5.2/);assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,true);assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('a retired custom binding does not open an editor or expose its key',async()=>{
 const custom={...stages[2],provider:{provider:'custom-original',endpoint:'https://fixture.invalid/v1/chat/completions',model_id:'source-exact',verification:'configured'},credential:{owner:'synthetic-owner',provider:'custom-original',id:'original-reference',version:7}};
 const f=fixture({settings:{revision:1,services:[custom]}});
 try{
  await act(async()=>f.root.render(f.render()));
  await role(f.c,'核心判断');
  assert.match(f.c.querySelector('[role="radio"][aria-checked="true"]').textContent,/GPT-6\.2 Sol/);
  assert.equal(f.c.querySelector('[aria-label="自定义接口地址"]'),null);
  assert.equal(keyValue(f.c),'');
  assert.deepEqual(f.settings().services,[custom]);
  assert.equal(f.calls.length,0);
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

test('an unconfigured model can reuse the same saved platform key when selected after reopening',async()=>{
 const credential={owner:'synthetic-owner',provider:'OpenRouter',id:'saved-core-reference',version:1};
 const service={role:'core_judgment',display_model:'GPT-6.2 Sol',provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'openai/gpt-5.6-sol',verification:'configured'},credential};
 const f=fixture({settings:{revision:2,services:[service]},writer:async()=>{throw Error('must reuse key')}});
 try{await act(async()=>f.root.render(f.render()));await role(f.c,'初步分析');await click(f.c,'保存');assert.deepEqual(f.settings().services.find(s=>s.role==='preliminary').credential,credential)}finally{await f.close()}
});

test('a full Native routing response never sends read-only route fields into the strict settings command',async()=>{
 let accepted=false;
 const f=fixture({store:{route:async()=>stages.map(s=>({...s,may_produce_investment_conclusion:true,provider:{provider_display:null,endpoint_configured:false,provider_model_id:null}})),save:async value=>{
  for(const service of value.services)assert.deepEqual(Object.keys(service).sort(),['credential','display_model','provider','role'],'matches Native Service with deny_unknown_fields');
  accepted=true;return {...value,revision:value.revision+1};
 }}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');assert.equal(accepted,true,'Native must accept the metadata schema');assert.equal(f.c.querySelector('[role=alert]'),null)}finally{await f.close()}
});

test('an existing OpenRouter key can still be used when its only saved binding is for Grok',async()=>{
 const retired={role:'evidence_only',display_model:'Grok 4.7',provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'x-ai/grok-4.7',verification:'configured'},credential:{owner:'synthetic-owner',provider:'OpenRouter',id:'retired-key',version:1}};
 const f=fixture({settings:{revision:1,services:[retired]}});
 try{
  await act(async()=>f.root.render(f.render()));
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.equal(f.c.querySelector('[role="radio"][aria-checked="true"] strong').textContent,'DeepSeek V4 Pro 0813');
  await click(f.c,'保存');
  assert.deepEqual(f.settings().services[0],retired);
  assert.deepEqual(f.settings().services[1].credential,retired.credential);
  assert.equal(f.calls.filter(call=>call.kind==='key').length,0);
 }finally{await f.close()}
});

test('clicking the selected model does not erase an edited platform key',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await role(f.c,'初步分析');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'SYNTHETIC_NOT_A_REAL_KEY');assert.equal(f.calls.length,0)}finally{await f.close()}
});

test('changing model within one platform keeps its edited key, while changing platform clears it',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await role(f.c,'核心判断');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'SYNTHETIC_NOT_A_REAL_KEY');assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');await click(f.c,'DeepSeek');assert.equal(f.c.querySelector('[aria-label="API Key"]').value,'');assert.equal(f.calls.length,0)}finally{await f.close()}
});

test('each preset tests directly with its saved platform key and never saves a route',async()=>{
 const {aiRoles,aiPlatforms}=await server.ssrLoadModule('/src/aiServicePresets.ts');
 const provider_keys=aiPlatforms.map(({id,endpoint},i)=>({endpoint,credential:{owner:'synthetic-owner',provider:id,id:'synthetic-reference-'+i,version:1}}));
 const tests=[];
 const f=fixture({settings:{revision:4,services:[],provider_keys},store:{connection:{read:async()=>[],test:async(...args)=>{tests.push(args);return []}}}});
 try{
  await act(async()=>f.root.render(f.render()));
  for(const {id} of aiPlatforms){
   if(id==='DeepSeek')await click(f.c,id);
   for(const item of aiRoles.filter(role=>id==='OpenRouter'||'deepseek' in role)){
    await role(f.c,item.name);
    await click(f.c,'测试连接');
    const [revision,service,confirmed,retry]=tests.at(-1);
    assert.deepEqual([revision,service.role,service.provider.model_id,confirmed,retry],[4,item.role,id==='DeepSeek'?item.deepseek:item.slug,true,false]);
    assert.deepEqual(service.credential,provider_keys.find(item=>item.credential.provider===id).credential);
    assert.equal(f.c.querySelector('dialog'),null);
   }
  }
  assert.equal(tests.length,7);assert.equal(f.calls.length,0);assert.equal(f.settings().revision,4);
  await input(f.c,'API Key','SYNTHETIC_REPLACEMENT_NOT_SAVED');
  assert.equal([...f.c.querySelectorAll('button')].find(b=>b.textContent==='测试连接').disabled,true);
 }finally{await f.close()}
});

test('an in-flight billable connection test locks model, key and save until its receipt returns',async()=>{
 let release;
 const f=fixture({store:{connection:{supported:true,read:async()=>[],test:()=>new Promise(r=>release=r)}}});
 try{await act(async()=>f.root.render(f.render()));await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');await click(f.c,'测试连接');assert.equal(f.c.querySelector('dialog'),null);
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,true,'a new key cannot invalidate the live attempt');
  assert.equal(f.c.querySelector('#ai-service-editor').disabled,true,'platform and model browser is locked during sending');
  await act(async()=>release([]));assert.equal(f.c.querySelector('#ai-service-editor').disabled,false);
 }finally{await f.close()}
});

test('opening a legacy binding preserves its model and credential; explicit latest preset replaces only that role',async()=>{
 const credential={owner:'synthetic-owner',provider:'OpenRouter',id:'synthetic-legacy-reference',version:2};
 const legacy={role:'core_judgment',display_model:'GPT-5.6 Sol',provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'openai/gpt-5.6-sol',verification:'configured'},credential};
 const other={...legacy,role:'preliminary',display_model:'DeepSeek V4 Pro',provider:{...legacy.provider,model_id:'my-preserved-custom-model'}};
 const f=fixture({settings:{revision:5,services:[other,legacy]}});try{await act(async()=>f.root.render(f.render()));await role(f.c,'核心判断');assert.equal(f.calls.length,0);assert.deepEqual(f.settings().services,[other,legacy]);assert.ok(f.c.textContent.includes('openai/gpt-5.6-sol'));await click(f.c,'使用最新预设');assert.equal(f.settings().revision,5);await click(f.c,'保存');assert.equal(f.settings().services.length,2);assert.deepEqual(f.settings().services[0],other);const updated=f.settings().services[1];assert.equal(updated.display_model,'GPT-6.2 Sol');assert.equal(updated.provider.model_id,'openai/gpt-6.2-sol');assert.deepEqual(updated.credential,credential);assert.equal(f.calls.filter(c=>c.kind==='key').length,0)}finally{await f.close()}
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
  assert.equal([...f.c.querySelectorAll('button')].find(b=>/^保存(?:线路)?$/.test(b.textContent)).disabled,true);
  assert.equal(f.c.querySelector('[role="alert"]'),null,'old receipt must not mark the new scope unknown');
  await act(async()=>releases[1].resolve({...requests[1],revision:1}));
  assert.equal(f.c.querySelector('[aria-label="API Key"]').disabled,false);
  assert.equal(f.c.querySelector('[role="alert"]'),null);
  assert.equal(requests.length,2);
 }finally{await f.close()}
});

const fixtureKey = 'SYNTHETIC_STORED_KEY';
const storedCredential = {owner:'synthetic-owner',provider:'OpenRouter',id:'stored-reference',version:1};
const storedSettings = {revision:1,services:[{...stages[1],provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'deepseek/deepseek-v4-pro-0813',verification:'configured'},credential:storedCredential}]};

test('a saved DeepSeek Key on the older official v1 endpoint reappears on entry',async()=>{
 const provider={provider:'DeepSeek',endpoint:'https://api.deepseek.com/v1/chat/completions',model_id:'deepseek-flash',verification:'configured'};
 const credential={...storedCredential,provider:'DeepSeek'};
 const f=fixture({settings:{revision:1,services:[{...stages[0],provider,credential}]},
  store:{reveal:async ref=>{assert.deepEqual(ref,credential);return fixtureKey}}});
 try{
  await act(async()=>f.root.render(f.render()));
  assert.equal(f.c.querySelector('[role="tab"][aria-selected="true"]').textContent,'DeepSeek');
  assert.match(f.c.querySelector('[aria-label="API Key"]').value,/^•+$/);
  await click(f.c,'显示 API Key');
  assert.equal(f.c.querySelector('[aria-label="API Key"]').value,fixtureKey);
  assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('unbound restore metadata cannot remove an already stored Key from the initial official platform',async()=>{
 const retired={...storedSettings.services[0],role:'evidence_only',display_model:'Grok 4.7'};
 const pending={...stages[1],provider:'DeepSeek',endpoint:'https://api.deepseek.com/chat/completions',model_id:'deepseek-v4-pro'};
 const f=fixture({settings:{revision:1,services:[retired]},store:{readPending:async()=>[pending]}});
 try{
  await act(async()=>f.root.render(f.render()));
  assert.equal(f.c.querySelector('[role="tab"][aria-selected="true"]').textContent,'OpenRouter');
  assert.match(f.c.querySelector('[aria-label="API Key"]').value,/^•+$/);
  assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('the stored mask is visible inside the password input and is never written as part of a new key',async()=>{
 const f=fixture({settings:storedSettings});
 try{
  await act(async()=>f.root.render(f.render()));
  const field=f.c.querySelector('[aria-label="API Key"]');
  assert.equal(field.type,'password');
  assert.match(field.value,/^•{24,}$/);
  const save=[...f.c.querySelectorAll('button')].find(b=>/^保存(?:线路)?$/.test(b.textContent));
  assert.ok(save.disabled);
  await input(f.c,'API Key',field.value+'SYNTHETIC_NOT_A_REAL_KEY');
  await click(f.c,'保存');
  assert.deepEqual(f.calls.filter(call=>call.kind==='key'),[{kind:'key',provider:'OpenRouter',synthetic:true}]);
  assert.match(field.value,/^•{24,}$/);
 }finally{await f.close()}
});

test('an official provider keeps a legacy case-sensitive reference when reopening and revealing',async()=>{
 const original=storedSettings.services[0];
 const provider={...original.provider,provider:'openrouter'};
 const credential={...original.credential,provider:'openrouter'};
 const f=fixture({settings:{revision:1,services:[{...original,provider,credential}]},
  store:{reveal:async ref=>{assert.deepEqual(ref,credential);return fixtureKey}}});
 try{
  await act(async()=>f.root.render(f.render()));
  assert.match(keyValue(f.c),/^•{32}$/);
  await click(f.c,'显示 API Key');
  assert.equal(keyValue(f.c),fixtureKey);
  assert.equal(f.calls.length,0);
 }finally{await f.close()}
});

test('a saved API Key is masked until the eye explicitly reads it and hides it again',async()=>{
 const revealed=[];
 const f=fixture({settings:storedSettings,store:{reveal:async credential=>{revealed.push(credential);return fixtureKey}}});
 try{
  await act(async()=>f.root.render(f.render()));
  const field=f.c.querySelector('[aria-label="API Key"]');
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.equal(revealed.length,0);
  await click(f.c,'显示 API Key');
  assert.deepEqual(revealed,[storedCredential]);
  assert.equal(field.type,'text');
  assert.equal(field.value,fixtureKey);
  await click(f.c,'隐藏 API Key');
  assert.equal(field.type,'password');
  assert.match(field.value,/^•{32}$/);
  await click(f.c,'显示 API Key');
  assert.equal(revealed.length,2);
 }finally{await f.close()}
});

test('a failed optional backup lookup or routing request leaves the saved Key available',async()=>{
 const fail=async()=>{throw Error('fixture unavailable')};
 const f=fixture({settings:storedSettings,store:{readPending:fail,route:fail}});
 try{
  await act(async()=>f.root.render(f.render()));
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.match(f.c.querySelector('.ai-model-heading').textContent,/已配置/);
  assert.equal(f.c.querySelector('[role="alert"]'),null);
 }finally{await f.close()}
});

test('a reply after changing models cannot reveal a saved Key in the new line',async()=>{
 let complete;
 const f=fixture({settings:storedSettings,store:{reveal:()=>new Promise(resolve=>complete=resolve)}});
 try{
  await act(async()=>f.root.render(f.render()));
  await click(f.c,'显示 API Key');
  assert.equal(typeof complete,'function');
  await role(f.c,'核心判断');
  await act(async()=>complete(fixtureKey));
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');
 }finally{await f.close()}
});

test('relocking the editor drops a pending reveal, even after the same identity unlocks again',async()=>{
 let complete;
 const f=fixture({settings:storedSettings,store:{reveal:()=>new Promise(resolve=>complete=resolve)}});
 try{
  await act(async()=>f.root.render(f.render()));
  await click(f.c,'显示 API Key');
  f.store.writable=false;
  await act(async()=>f.root.render(f.render()));
  assert.equal(f.c.querySelector('[aria-label="显示 API Key"]').disabled,true);
  f.store.writable=true;
  await act(async()=>f.root.render(f.render()));
  await act(async()=>complete(fixtureKey));
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.equal(f.c.querySelector('[aria-label="API Key"]').type,'password');
 }finally{await f.close()}
});

test('stored key errors are reported without exposing the reply contents or removing the mask',async()=>{
 const f=fixture({settings:storedSettings,store:{reveal:async()=>{throw Error(fixtureKey)}}});
 try{
  await act(async()=>f.root.render(f.render()));
  await click(f.c,'显示 API Key');
  assert.match(f.c.querySelector('[role="alert"]').textContent,/无法读取已保存的 API Key/);
  assert.equal(f.c.textContent.includes(fixtureKey),false);
  assert.match(keyValue(f.c),/^•{32}$/);
 }finally{await f.close()}
});

test('a confirmed unreadable device key can be replaced on the current provider without reopening settings',async()=>{
 const f=fixture({settings:storedSettings,store:{reveal:async()=>{throw 'AI_CREDENTIAL_UNREADABLE'}}});
 try{
  await act(async()=>f.root.render(f.render()));
  await click(f.c,'显示 API Key');
  assert.match(f.c.querySelector('[role="alert"]').textContent,/可重新填写并保存/);
  assert.match(keyValue(f.c),/^•{32}$/);
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');await click(f.c,'保存');
  assert.equal(f.c.querySelector('[role="alert"]'),null);
  assert.match(keyValue(f.c),/^•{32}$/);
 }finally{await f.close()}
});

test('the last saved line stays selected and visibly masked after closing and reopening settings',async()=>{
 const first=fixture({settings:storedSettings});let receipt;
 try{
  await act(async()=>first.root.render(first.render()));
  await click(first.c,'DeepSeek');
  await role(first.c,'资料处理');
  await input(first.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');
  await click(first.c,'保存');
  receipt=structuredClone(first.settings());
  assert.equal(receipt.services.at(-1).role,'background_evidence');
 }finally{await first.close()}
 const second=fixture({settings:receipt,store:{reveal:async()=>fixtureKey}});
 try{
  await act(async()=>second.root.render(second.render()));
  assert.equal(second.c.querySelector('[role=tab][aria-selected=true]').textContent,'DeepSeek');
  assert.match(second.c.querySelector('[role=radio][aria-checked=true]').textContent,/资料处理/);
  assert.match(second.c.querySelector('.ai-model-heading').textContent,/已配置/);
  assert.match(keyValue(second.c),/^•{32}$/);
  await click(second.c,'显示 API Key');
  assert.equal(second.c.querySelector('[aria-label="API Key"]').value,fixtureKey);
 }finally{await second.close()}
});

test('a failed secure write keeps the new input masked and available to retry',async()=>{
 let writes=0;
 const f=fixture({writer:async(provider,secret)=>{
  writes++;
  if(writes===1)throw Error('SYNTHETIC_KEYSTORE_BUSY');
  assert.equal(secret,'SYNTHETIC_NOT_A_REAL_KEY');
  return {owner:'synthetic-owner',provider,id:'new-reference',version:1};
 }});
 try{
  await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');
  await click(f.c,'显示 API Key');
  await click(f.c,'保存');
  const field=f.c.querySelector('[aria-label="API Key"]');
  assert.equal(field.type,'password');
  assert.equal(field.value,'SYNTHETIC_NOT_A_REAL_KEY');
  assert.match(f.c.querySelector('[role=alert]').textContent,/未能安全保存/);
  await click(f.c,'保存');
  assert.equal(writes,2);
  assert.match(field.value,/^•{32}$/);
 }finally{await f.close()}
});

test('surrounding whitespace from a pasted key is not submitted to the secure store',async()=>{
 let received='';
 const f=fixture({writer:async(provider,secret)=>{
  received=secret;
  return {owner:'synthetic-owner',provider,id:'new-reference',version:1};
 }});
 try{
  await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','  SYNTHETIC_NOT_A_REAL_KEY  ');
  await click(f.c,'保存');
  assert.equal(received,'SYNTHETIC_NOT_A_REAL_KEY');
 }finally{await f.close()}
});

test('an uncertain save and a failed reread never erase the last confirmed mask',async()=>{
 let reads=0;
 const f=fixture({settings:storedSettings,store:{
  read:async()=>{if(reads++)throw Error('SYNTHETIC_TEMPORARY_FAILURE');return storedSettings},
  save:async()=>{throw Error('SYNTHETIC_MISSING_RECEIPT')},
 }});
 try{
  await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');
  await click(f.c,'保存');
  assert.match(f.c.querySelector('[role=alert]').textContent,/保存结果待核对/);
  assert.match(keyValue(f.c),/^•{32}$/);
  await click(f.c,'重新读取模型设置');
  assert.match(f.c.querySelector('[role=alert]').textContent,/上次确认/);
  assert.match(keyValue(f.c),/^•{32}$/);
  assert.equal(f.c.querySelector('[aria-label="显示 API Key"]').matches(':disabled'),true);
 }finally{await f.close()}
});

test('window blur hides an unsaved key but page hide discards it',async()=>{
 const f=fixture();
 try{
  await act(async()=>f.root.render(f.render()));
  await input(f.c,'API Key','SYNTHETIC_NOT_A_REAL_KEY');
  await click(f.c,'显示 API Key');
  const field=f.c.querySelector('[aria-label="API Key"]');
  await act(async()=>window.dispatchEvent(new window.Event('blur')));
  assert.equal(field.type,'password');
  assert.equal(field.value,'SYNTHETIC_NOT_A_REAL_KEY');
  await act(async()=>window.dispatchEvent(new window.Event('pagehide')));
  assert.equal(field.value,'');
 }finally{await f.close()}
});
