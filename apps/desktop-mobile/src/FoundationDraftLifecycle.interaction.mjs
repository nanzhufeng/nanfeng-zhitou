import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const modules={};
for(const name of ['LiabilityPanel','SecurityRevisionPanel','MarketQuotePanel','CurrencySummaryPanel','ResearchPanel','JournalDraftState','WorkspacePanel','FoundationHistory'])modules[name]=await server.ssrLoadModule('/src/'+name+'.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const change=async(e,value)=>{assert.ok(e,'input exists');await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})};

test('a cancelled automatic summary read cannot leave an unknown write or block a clean journal exit',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 let release,reads=0;
 const request=async operation=>{assert.equal(operation.action,'summary_scope_view');reads++;return new Promise(resolve=>{release=resolve})};
 const render=autoRead=>act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.CurrencySummaryPanel.CurrencySummaryPanel,{accounts:[],revision:0,readonly:false,request,autoRead}))));
 try{
  await render(true);assert.equal(reads,1);
  assert.equal([...states.values()].some(s=>s.uncertain),false,'an automatic read is not a write receipt while in flight');
  await render(false);
  await act(async()=>release({summary_scope_inventory:{scopes:[],definitions:[]}}));
  assert.equal([...states.values()].some(s=>s.uncertain),false,'a cancelled pure read is not an unknown financial write');
  assert.equal([...states.values()].some(s=>s.dirty),false);
  assert.equal(c.querySelector('[aria-label="FX归档理由"]').disabled,false,'late cancelled read cannot keep the live form busy');
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('foundation drafts aggregate, survive hidden pages and unregister at identity removal',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let requests=0;
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const dirty=()=>[...states.values()].some(s=>s.dirty);
 const request=async()=>{requests++;throw Error('no write authorized')};
 const forms=[h(modules.LiabilityPanel.LiabilityPanel,{key:'liability',account:{id:'a',currency:'USD'},readonly:false,request}),h(modules.MarketQuotePanel.MarketQuotePanel,{key:'quote',readonly:false,request}),h(modules.CurrencySummaryPanel.CurrencySummaryPanel,{key:'fx',accounts:[],revision:0,readonly:false,request})];
 const render=active=>act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.WorkspacePanel.WorkspacePanel,{active},...forms))));
 try{
  await render(true);assert.equal(dirty(),false,'defaults are clean');
  for(const label of ['报价快照确认理由','FX归档理由']){
   const input=c.querySelector(`[aria-label="${label}"]`);await change(input,'保留草稿');assert.equal(dirty(),true);
   await render(false);await render(true);assert.equal(input.value,'保留草稿');await change(input,'');assert.equal(dirty(),false);
  }
  const liability=c.querySelector('[aria-label="负债事实与只读计算"] input');await change(liability,'2026-09-30T09:00');assert.equal(dirty(),true);
  await render(false);await render(true);assert.equal(liability.value,'2026-09-30T09:00');assert.equal(requests,0);
  await act(async()=>root.unmount());assert.equal(states.size,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('security identity replacement requires explicit discard and source loss preserves evidence',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const securities=['a','b'].map(listing=>({listing,editable:true,symbol:listing.toUpperCase(),venue:'XNAS',currency:'USD',timezone:'America/New_York',from_ms:0,revision:1,name:listing}));
 const render=values=>act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.SecurityRevisionPanel.SecurityRevisionPanel,{securities:values,readonly:false,request:async()=>{throw Error('no write authorized')}}))));
 const click=text=>act(async()=>{const button=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);button.click()});
 try{
  await render(securities);assert.equal([...states.values()].some(s=>s.dirty),false);
  const select=c.querySelector('[aria-label="当前证券身份"]');await change(select,'a');
  const symbol=c.querySelector('[aria-label="新代码"]');await change(symbol,'KEPT');
  await change(select,'b');assert.ok(c.querySelector('[aria-label="证券草稿替换确认"]'));
  await click('继续编辑当前证券草稿');assert.equal(select.value,'a');assert.equal(symbol.value,'KEPT');
  await change(select,'b');await click('丢弃证券草稿并更换身份');assert.equal(select.value,'b');assert.equal(symbol.value,'B');
  await change(symbol,'LOSTSOURCE');await render([]);assert.equal(symbol.value,'LOSTSOURCE');assert.match(c.textContent,/输入保留/);assert.equal([...states.values()].some(s=>s.dirty),true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('lost security revision publication clears all inputs only after exact normal identity version read',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let prepared,writes=0,mode='wrong';
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const security={listing:'listing',editable:true,symbol:'OLD',venue:'XNAS',currency:'USD',timezone:'America/New_York',from_ms:0,revision:1,name:'synthetic',instrument:'instrument',catalog:'catalog',kind:'stock'};
 const request=async o=>{
  if(o.action==='security_revision_prepare'){prepared={owner:'owner',proof:'proof',publication_fingerprint:'publication-fingerprint',token:'revision-token',prepared_ms:100,change:'symbol',before:security,after:{...security,symbol:'NEW',revision:2,from_ms:101}};return {security_revision_preview:prepared}}
  if(o.action==='security_revision_finish'){writes++;throw Error('lost publication response')}
  if(o.action==='foundation_recover')return {foundation_receipt:{query:o.query,owner:'owner',terminal:mode!=='pending',record:mode==='absent'||mode==='pending'?null:{kind:'security',publication_fingerprint:mode==='wrong-proof'?'conflict':prepared.publication_fingerprint,security:mode==='wrong'?{...prepared.after,symbol:'CONFLICT'}:prepared.after}}};
  throw Error('unexpected '+o.action);
 };
 const click=text=>act(async()=>{const button=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);assert.equal(button.disabled,false,text);button.click()});
 try{
  await act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.SecurityRevisionPanel.SecurityRevisionPanel,{securities:[security],readonly:false,request}))));
  await change(c.querySelector('[aria-label="当前证券身份"]'),'listing');await change(c.querySelector('[aria-label="新代码"]'),'NEW');
  for(const label of ['变更依据','证券变更审阅理由'])await change(c.querySelector(`[aria-label="${label}"]`),'synthetic basis');
  await click('生成身份变更预览');await act(async()=>c.querySelector('[aria-label="证券身份变更确认预览"] input[type="checkbox"]').click());await click('确认发布身份版本');assert.equal(writes,1);assert.ok([...states.values()].some(s=>s.uncertain));
  await click('核对本次证券修订保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(c.querySelector('[aria-label="新代码"]').value,'NEW');
  for(const state of ['pending','wrong-proof']){mode=state;await click('核对本次证券修订保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(writes,1)}
  mode='match';await click('核对本次证券修订保存结果');assert.equal(writes,1);assert.equal([...states.values()].some(s=>s.dirty||s.uncertain),false);
  for(const label of ['当前证券身份','新代码','新市场代码 MIC','新交易币种'])assert.equal(c.querySelector(`[aria-label="${label}"]`).value,'',label);
  await change(c.querySelector('[aria-label="当前证券身份"]'),'listing');await change(c.querySelector('[aria-label="新代码"]'),'NEW');
  for(const label of ['变更依据','证券变更审阅理由'])await change(c.querySelector(`[aria-label="${label}"]`),'keep after absence');
  await click('生成身份变更预览');await act(async()=>c.querySelector('[aria-label="证券身份变更确认预览"] input[type="checkbox"]').click());await click('确认发布身份版本');
  mode='absent';await click('核对本次证券修订保存结果');assert.equal(writes,2);assert.equal([...states.values()].some(s=>s.uncertain),false);assert.equal(c.querySelector('[aria-label="变更依据"]').value,'keep after absence');assert.equal(c.querySelector('[aria-label="证券身份变更确认预览"]'),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('FX archive recovery rejects wrong hash and reason, and explicit absence preserves input for reauthorization',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let writes=0,mode='lost',digest;
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const raw=new TextEncoder().encode('{"synthetic":"FX"}');digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',raw))).map(v=>v.toString(16).padStart(2,'0')).join('');
 const request=async o=>{
  if(o.action==='fx_file'){writes++;if(mode==='lost')throw Error('lost archive response');return {fx_context:{id:'c'.repeat(32)}}}
  if(o.action==='fx_archive_receipt')return {fx_archive_receipt:{command_id:o.command_id,terminal:true,raw_sha256:mode==='wrong-hash'?'wrong':digest,reason:mode==='wrong-reason'?'different':o.reason,context_id:mode==='absent'?null:'c'.repeat(32),observation_id:mode==='absent'?null:'d'.repeat(32),absent:mode==='absent'}};
  throw Error('unexpected '+o.action);
 };
 const click=text=>act(async()=>{const button=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);assert.equal(button.disabled,false,text);button.click()});
 try{
  await act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.CurrencySummaryPanel.CurrencySummaryPanel,{accounts:[],revision:0,readonly:false,request}))));
  const fileInput=c.querySelector('[aria-label="本地FX文件"]');const transfer=new window.DataTransfer();transfer.items.add(new window.File([raw],'synthetic-fx.json'));fileInput.files=transfer.files;await act(async()=>fileInput.dispatchEvent(new window.Event('change',{bubbles:true})));
  const reason=c.querySelector('[aria-label="FX归档理由"]');await change(reason,'original reason');const permission=c.querySelector('[aria-label="确认汇率文件权限"]');await act(async()=>permission.click());await click('归档汇率原始证据');
  assert.equal(writes,1);assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(reason.disabled,true);
  mode='wrong-hash';await click('核对本次汇率归档保存结果');assert.ok([...states.values()].some(s=>s.uncertain));
  mode='wrong-reason';await click('核对本次汇率归档保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(reason.value,'original reason');assert.equal(writes,1);
  mode='absent';await click('核对本次汇率归档保存结果');assert.equal([...states.values()].some(s=>s.uncertain),false);assert.equal(reason.value,'original reason');assert.equal(permission.checked,false);assert.ok([...states.values()].some(s=>s.dirty));
  assert.equal(fileInput.files.length,1);
  mode='match';await act(async()=>permission.click());await click('归档汇率原始证据');assert.equal(writes,2);assert.equal(reason.value,'');assert.equal(fileInput.value,'');assert.equal(fileInput.files.length,0);assert.equal([...states.values()].some(s=>s.dirty||s.uncertain),false);
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('ordinary foundation history exposes saved fields and rejects inconsistent ownership without any recovery command',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const calls=[];let foreign=false;
 const record={context:{id:'context',owner:'owner',confirmed_by:'owner',utc_offset_minutes:0,recorded_ms:200},observation:{id:'observation',base_currency:'USD',quote_currency:'EUR',rate:'0.91',effective_ms:100},raw:'{"independent":"original"}',raw_sha256:'hash',reason:'original basis',local_use_declared:true};
 const request=async o=>{calls.push(o);assert.equal(o.action,'fx_archive_history');return {fx_archive_history:{owner:foreign?'other':'owner',since_ms:o.since_ms,records:[foreign?{...record,context:{...record.context,owner:'other',confirmed_by:'other'}}:record]}}};
 try{
  await act(async()=>root.render(h(modules.FoundationHistory.FoundationHistory,{kind:'fx',owner:'owner',request})));
  const read=[...c.querySelectorAll('button')].find(v=>v.textContent==='读取汇率完整归档历史');await act(async()=>read.click());
  const pre=c.querySelector('pre');assert.deepEqual(JSON.parse(pre.textContent),record);assert.equal(calls.length,1);
  foreign=true;await act(async()=>read.click());assert.equal(c.querySelector('pre'),null);assert.match(c.querySelector('[role="alert"]').textContent,/身份/);
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('security history requires the authenticated owner even when foreign listing and version data are self-consistent',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let owner='foreign',calls=0;
 const request=async o=>{calls++;assert.equal(o.action,'security_history');return {security_history:{owner,listing:'listing',instrument:{id:'instrument'},versions:[{id:'listing',instrument:'instrument',revision:2,reason:'source'}],evidence:[]}}};
 const render=authenticated=>act(async()=>root.render(h(modules.FoundationHistory.FoundationHistory,{kind:'security',owner:authenticated,securities:[{listing:'listing',editable:true,symbol:'A',venue:'XNAS',name:'synthetic'}],request})));
 try{
  await render('owner');const select=c.querySelector('select');await act(async()=>{select.value='listing';select.dispatchEvent(new window.Event('change',{bubbles:true}))});
  const read=c.querySelector('button');await act(async()=>read.click());assert.equal(c.querySelector('pre'),null);assert.match(c.querySelector('[role="alert"]').textContent,/身份/);
  owner='owner';await act(async()=>read.click());assert.equal(JSON.parse(c.querySelector('pre').textContent).owner,'owner');
  await render(undefined);await act(async()=>read.click());assert.equal(c.querySelector('pre'),null);assert.equal(calls,2);assert.match(c.querySelector('[role="alert"]').textContent,/身份尚未核实/);
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('lost liability history save preserves input and reconciles the exact persisted event without a second write',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let event,writes=0,mode='missing';
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const request=async o=>{
  if(o.action==='liability_history_preview'){
   event={id:'history-id',context:{owner:'owner',account:'account',currency:'USD'},recorded_ms:'100',evidence:{raw:[]},action:{kind:'declare',history:{flat_at:{effective_ms:'100',order:1},evidence:{raw:[]}}}};
   return {liability_history_preview:{token:'history-token',event,before_history:null,after_history:event.action.history,before_projection:null,after_projection:null}};
  }
  if(o.action==='liability_history_confirm'){writes++;throw Error('lost history response')}
  if(o.action==='foundation_recover')return mode==='missing'?{}:{foundation_receipt:{query:o.query,owner:'owner',terminal:mode!=='pending',record:mode==='absent'||mode==='pending'?null:{kind:'liability_history',event:mode==='wrong'?{...event,id:'other'}:mode==='wrong-account'?{...event,context:{...event.context,account:'other'}}:event}}};
  if(o.action==='liability_read')return {liability_view:{events:[],history_events:mode==='missing'?[]:[mode==='wrong'?{...event,id:'other'}:event],active_history:null,active_history_event_id:null,projection:null,blocked_reason:null}};
  throw Error('unexpected '+o.action);
 };
 const click=text=>act(async()=>{const button=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);assert.equal(button.disabled,false,text);button.click()});
 try{
  await act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.LiabilityPanel.LiabilityPanel,{account:{id:'account',currency:'USD'},readonly:false,request}))));
  const inputs=c.querySelectorAll('fieldset')[0].querySelectorAll('input');await change(inputs[0],'2026-09-30T09:00');await change(inputs[2],'independent basis');await act(async()=>inputs[3].click());
  await click('生成历史声明预览');await act(async()=>c.querySelector('[aria-label="零负债历史确认预览"] input').click());await click('确认写入零负债历史');assert.equal(writes,1);assert.ok([...states.values()].some(s=>s.uncertain));
  await click('核对本次负债保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(inputs[2].value,'independent basis');
  mode='wrong';await click('核对本次负债保存结果');assert.ok([...states.values()].some(s=>s.uncertain));
  for(const state of ['pending','wrong-account']){mode=state;await click('核对本次负债保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(writes,1)}
  mode='match';await click('核对本次负债保存结果');assert.equal(writes,1);assert.equal([...states.values()].some(s=>s.dirty||s.uncertain),false);assert.equal(inputs[2].value,'');
  await change(inputs[0],'2026-09-30T09:00');await change(inputs[2],'keep after absence');await act(async()=>inputs[3].click());
  await click('生成历史声明预览');await act(async()=>c.querySelector('[aria-label="零负债历史确认预览"] input').click());await click('确认写入零负债历史');
  mode='absent';await click('核对本次负债保存结果');assert.equal(writes,2);assert.equal([...states.values()].some(s=>s.uncertain),false);assert.equal(inputs[2].value,'keep after absence');assert.equal(inputs[3].checked,false);assert.equal(c.querySelector('[aria-label="零负债历史确认预览"]'),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('lost quote save keeps the original command and rejects mismatched normal reads without repeating writes',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let prepared,writes=0,reads=0,mode='missing',releaseFinish;
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const request=async o=>{
  if(o.action==='sell_followup_view')return {sell_followup_view:{now_ms:100,plans:[],plan_states:[],cancellations:[],reports:[],candidates:[]}};
  if(o.action==='accounts')return {securities:[{listing:'listing',symbol:'SYN',currency:'USD'}]};
  if(o.action==='market_quote_prepare'){
   const query={...o.draft,known_at_ms:o.draft.known_ms,owner:'owner',catalog:'catalog',currency:'USD',listing_revision:1,timezone:'UTC',utc_offset_minutes:0,market_date:'2026-09-30'};
   const view={query,value:'10',quality:'last_known',coverage:'partial',effective_ms:100,selected_ids:['source'],records:[],issues:[],blocked:false,verified_external_source:false,session_status:'trading',session_conflict:false};
   prepared={token:'snapshot-id',prepared_ms:100,command:{id:'snapshot-id',query,confirmed_ms:100,reason:o.draft.reason,expected_fingerprint:'fingerprint',quote_action_basis:o.draft.quote_action_basis},view,inventory:{items:[]}};
   return {market_quote_preview:prepared};
  }
  if(o.action==='market_quote_finish'){writes++;if(writes===1)await new Promise(resolve=>releaseFinish=resolve);throw Error('lost finish response')}
  if(o.action==='foundation_recover'){
   reads++;assert.equal(o.query.id,'snapshot-id');if(mode==='missing')return {};
   const command={...prepared.command,confirmed_ms:101,...(mode==='wrong'?{reason:'different'}:{})};
   return {foundation_receipt:{query:o.query,owner:mode==='wrong-owner'?'other':'owner',terminal:mode!=='pending',record:mode==='absent'||mode==='pending'?null:{kind:'quote',snapshot:{command:Object.fromEntries(Object.entries(command).reverse()),view:prepared.view}}}};
  }
  throw Error('unexpected operation '+o.action);
 };
 const click=text=>act(async()=>{const button=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);assert.equal(button.disabled,false,text);button.click()});
 try{
  await act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.ResearchPanel.ResearchPanel,{readonly:false,securities:[],journal:true,request}))));
  await click('读取卖后跟踪');
  await click('读取取价证券');await change(c.querySelector('[aria-label="报价快照证券"]'),'listing');await change(c.querySelector('[aria-label="报价快照确认理由"]'),'original reason');
  await click('预览规范报价快照');await act(async()=>c.querySelector('[aria-label="确认规范报价快照"]').click());
  await act(async()=>{const b=[...c.querySelectorAll('button')].find(b=>b.textContent==='确认保存规范报价快照');b.click();b.click()});
  assert.equal(writes,1,'two confirmation events in the same React batch submit once');
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='核对本次报价快照保存结果').disabled,true,'cannot recover while original write is pending');
  await act(async()=>releaseFinish());
  assert.equal(writes,1);assert.equal(c.querySelector('[aria-label="报价快照确认理由"]').value,'original reason');assert.ok([...states.values()].some(s=>s.uncertain&&s.page==='journal'&&s.label==='行情快照草稿'),'nested research provider forwards the original domain');assert.ok(c.querySelector('[aria-label="规范报价快照预览"]'));
  await click('核对本次报价快照保存结果');assert.equal(reads,1);assert.ok([...states.values()].some(s=>s.uncertain));
  mode='wrong';await click('核对本次报价快照保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(writes,1);
  for(const state of ['pending','wrong-owner']){mode=state;await click('核对本次报价快照保存结果');assert.ok([...states.values()].some(s=>s.uncertain));assert.equal(writes,1)}
  mode='match';await click('核对本次报价快照保存结果');assert.equal(writes,1);assert.equal([...states.values()].some(s=>s.uncertain||s.dirty),false);assert.ok(c.querySelector('[aria-label="已确认规范报价快照"]'));assert.equal(c.querySelector('[aria-label="报价快照确认理由"]').value,'');
  await change(c.querySelector('[aria-label="报价快照证券"]'),'listing');await change(c.querySelector('[aria-label="报价快照确认理由"]'),'preserve after absence');
  await click('预览规范报价快照');await act(async()=>c.querySelector('[aria-label="确认规范报价快照"]').click());await click('确认保存规范报价快照');
  mode='absent';await click('核对本次报价快照保存结果');assert.equal(writes,2);assert.equal([...states.values()].some(s=>s.uncertain),false);assert.ok([...states.values()].some(s=>s.dirty));assert.equal(c.querySelector('[aria-label="报价快照确认理由"]').value,'preserve after absence');assert.equal(c.querySelector('[aria-label="规范报价快照预览"]'),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});
