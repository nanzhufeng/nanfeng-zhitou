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
for(const name of ['FundPanel','FundOpeningPanel','FundOrderPanel','FundSettlementPanel','FundOverlapPanel','FundPortfolioScopePanel','JournalDraftState','WorkspacePanel'])modules[name]=await server.ssrLoadModule('/src/'+name+'.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const emptyFund={accounts:[],platforms:[],files:[]};
const change=async(e,value)=>{assert.ok(e,'input exists');await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})};
test('fund drafts aggregate independently, survive hidden pages, guard profile replacement and revoke on identity unmount',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let writes=0;
 const register=(id,state)=>{if(state)states.set(id,state);else states.delete(id)};
 const dirty=()=>[...states.values()].some(s=>s.dirty);
 const request=async o=>{if(o.action==='fund_view')return {fund_view:emptyFund};if(o.action==='fund_orders_view')return {fund_orders_view:{at_ms:1767657600000,rows:[],facts:[]}};writes++;throw new Error('unexpected request '+o.action)};
 const forms=['FundPanel','FundOpeningPanel','FundOrderPanel','FundSettlementPanel','FundOverlapPanel'];
 const render=active=>act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:register},h(modules.WorkspacePanel.WorkspacePanel,{active},...forms.map(name=>h(modules[name][name],{key:name,readonly:false,request,accounts:[],securities:[]}))))));
 try{
  await render(true);assert.equal(dirty(),false,'empty defaults stay clean');
  await act(async()=>[...c.querySelectorAll('button')].find(b=>b.textContent==='读取基金候选与投影').click());
  const labels=['基金配置理由','抄录原件来源','基金申请理由','基金重叠来源名称'];
  for(const label of labels){const e=c.querySelector(`[aria-label="${label}"]`);await change(e,'测试草稿');assert.equal(dirty(),true,label);await render(false);await render(true);assert.equal(e.value,'测试草稿');await change(e,'');assert.equal(dirty(),false,'clears only edited input')}
  const manual=c.querySelector('[aria-label="抄录原件来源"]');await change(manual,'保留原件描述');
  await change(c.querySelector('[aria-label="基金平台"]'),'ccb');assert.ok(c.querySelector('[aria-label="基金草稿替换确认"]'));
  await act(async()=>[...c.querySelectorAll('button')].find(b=>b.textContent==='继续编辑当前基金草稿').click());assert.equal(manual.value,'保留原件描述');assert.equal(c.querySelector('[aria-label="基金平台"]').value,'southern');
  await change(manual,'');assert.equal(dirty(),false);assert.equal(writes,0);
  await change(c.querySelector('[aria-label="基金配置理由"]'),'退出前保留');await act(async()=>root.unmount());assert.equal(dirty(),false);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('order recovery rejects conflicting candidate id, accepts reordered object keys and clears only the submitted form',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let prepared,stored=false,wrong=false,writes=0;
 const source={file:{id:'statement',profile_id:'profile',parsed:{status:'confirmed',fund_code:'SYN',currency:'CNY'}},receipt:{file_id:'statement'}};
 const request=async o=>{
  if(o.action==='fund_view')return {fund_view:{...emptyFund,files:[source]}};
  if(o.action==='fund_order_prepare'){prepared={id:'candidate',prepared_ms:100,draft:o.draft,order:{id:'order',currency:'CNY',source_fingerprint:'fp'},anchor:{statement:{id:'statement',profile_id:'profile'}}};return {fund_order_preview:{kind:'candidate',value:prepared}}}
  if(o.action==='fund_orders_view'){const candidate=prepared&&{...prepared,draft:wrong?{...prepared.draft,reason:'wrong'}:Object.fromEntries(Object.entries(prepared.draft).reverse())};return {fund_orders_view:{at_ms:1767657600000,rows:stored?[{candidate,confirmation:null,lifecycle:{state:'pending'},projection:{state:'unknown'},reconciliation:{result:{unknown:{reason:'projection_not_ready'}}}}]:[],facts:[]}}}
  if(o.action==='fund_order_finish'){writes++;stored=true;throw new Error('lost order response')}
  throw new Error('unexpected '+o.action);
 };
 const click=async text=>act(async()=>{const e=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false);e.click()});
 try{
  await act(async()=>root.render(h(modules.FundOrderPanel.FundOrderPanel,{readonly:false,request})));
  await click('读取基金候选与投影');await change(c.querySelector('[aria-label="基金订单身份来源"]'),'statement');
  for(const [label,value] of [['基金申请币种','CNY'],['基金申请数值','20'],['基金申请理由','独立申请依据']])await change(c.querySelector(`[aria-label="${label}"]`),value);
  await click('预览本地基金候选');await act(async()=>c.querySelector('[aria-label="基金订单发布预览"] input').click());await click('明确保存基金本地记录');
  wrong=true;await click('核对基金本地记录');assert.equal(c.querySelector('[aria-label="基金申请理由"]').value,'独立申请依据');assert.equal([...c.querySelectorAll('button')].some(b=>b.textContent==='放弃旧确认并重新预览'),false);
  wrong=false;await click('核对基金本地记录');assert.equal(c.querySelector('[aria-label="基金申请理由"]').value,'');assert.equal(c.querySelector('[aria-label="基金申请数值"]').value,'');assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('uncertain portfolio scope freezes fund choices and resolves only the original exact preview',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let stored=false,wrong=false,writes=0,selected='';
 const group={id:'group',account:'account',catalog:'catalog',fund:'fund',label:'隔离合成基金',fund_code:'SYN',anchor:'source',explicit_account:true};
 const preview={id:'scope-token',draft:{label:'隔离范围',cash_accounts:[],groups:[group.id],reason:'独立范围依据'},groups:[group],input_fingerprint:'fp'};
 const scope={id:preview.id,owner:'owner',label:preview.draft.label,cash_accounts:[],groups:[group],reason:preview.draft.reason,confirmed_ms:100};
 const inventory=()=>({cash:[],groups:[{group,sources:['source']}],scopes:stored?[wrong?{...scope,groups:[]}:scope]:[]});
 const request=async o=>{
  if(o.action==='summary_scope_view')return {summary_scope_inventory:inventory()};
  if(o.action==='summary_scope_prepare')return {summary_scope_preview:preview};
  if(o.action==='summary_scope_finish'){writes++;stored=true;throw new Error('lost scope response')}
  throw new Error('unexpected '+o.action);
 };
 const click=async text=>act(async()=>{const e=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false);e.click()});
 try{
  await act(async()=>root.render(h(modules.FundPortfolioScopePanel.FundPortfolioScopePanel,{readonly:false,scopeId:'',onSelect:id=>selected=id,request,initialInventory:inventory()})));
  await change(c.querySelector('[aria-label="统计范围名称"]'),preview.draft.label);await change(c.querySelector('[aria-label="统计范围核对理由"]'),preview.draft.reason);
  const checkbox=c.querySelector('[aria-label="范围基金 group"]');await act(async()=>checkbox.click());
  const prepare=[...c.querySelectorAll('button')].find(b=>b.textContent.includes('预览')&&!b.textContent.includes('取消'));assert.ok(prepare);await act(async()=>prepare.click());
  await act(async()=>c.querySelector('[aria-label="统计范围确认预览"] input').click());await click('确认保存统计范围');
  assert.equal(checkbox.disabled,true);await act(async()=>checkbox.click());assert.equal(checkbox.checked,true);
  wrong=true;await click('核对原统计范围预览');assert.equal(checkbox.disabled,true);assert.equal(checkbox.checked,true);assert.equal(selected,'');
  wrong=false;await click('核对原统计范围预览');assert.equal(selected,preview.id);assert.equal(c.querySelector('[aria-label="统计范围名称"]').value,'');assert.equal(checkbox.checked,false);assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('overlap lost response keeps frozen preview locked on conflicting same id and preserves report selection',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let prepared,stored=false,wrong=false,writes=0;
 const old={id:'direct-old',owner:'owner',account:'account',catalog:'catalog',as_of_ms:100,evidence:{source:'synthetic',record_key:'old',fingerprint:'old-fp',recorded_ms:100},coverage:'complete',quality:'confirmed',positions:[]};
 const history=()=>({disclosures:[],directs:[old,...(stored?[wrong?{...prepared.prepared.value.fact,evidence:{...prepared.prepared.value.fact.evidence,source:'wrong'}}:prepared.prepared.value.fact]:[])],reports:[],summaries:[],funds:[]});
 const request=async o=>{
  if(o.action==='fund_overlap_view')return {fund_overlap_view:history()};
  if(o.action==='fund_overlap_fact_prepare'){const d=o.draft.draft;prepared={token:'overlap-token',prepared_ms:200,prepared:{kind:'fact',value:{kind:'direct',fact:{id:'direct-new',owner:'owner',account:d.account,catalog:d.catalog,as_of_ms:d.as_of_ms,evidence:{source:d.source,record_key:d.record_key,fingerprint:'new-fp',recorded_ms:200},coverage:d.coverage,quality:d.quality,positions:d.positions}}}};return {fund_overlap_preview:prepared}}
  if(o.action==='fund_overlap_finish'){writes++;stored=true;throw new Error('lost overlap response')}
  throw new Error('unexpected '+o.action);
 };
 const click=async text=>act(async()=>{const e=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);e.click()});
 try{
  await act(async()=>root.render(h(modules.FundOverlapPanel.FundOverlapPanel,{readonly:false,request,accounts:[{id:'account',label:'隔离账户',currency:'CNY'}],securities:[{catalog:'catalog',instrument:'instrument',name:'隔离证券',symbol:'SYN',kind:'stock'}]})));
  await click('读取披露、直接持仓与历史报告');await change(c.querySelector('[aria-label="基金重叠直接快照"]'),old.id);
  await change(c.querySelector('[aria-label="基金重叠事实类型"]'),'direct');await change(c.querySelector('[aria-label="基金重叠直接持仓账户"]'),'account');
  for(const [label,value] of [['基金重叠来源名称','synthetic'],['基金重叠来源记录编号','new'],['基金重叠证据摘要','独立来源摘要'],['基金重叠成分或持仓行','instrument,10,1']])await change(c.querySelector(`[aria-label="${label}"]`),value);
  await click('预览来源事实');await act(async()=>c.querySelector('[aria-label="确认基金重叠预览"]').click());
  await click('确认追加保存');
  wrong=true;await click('核对原基金重叠预览');assert.match(c.textContent,/内容或唯一性不一致/);assert.equal(c.querySelector('[aria-label="基金重叠来源名称"]').value,'synthetic');assert.equal(c.querySelector('fieldset').disabled,true);
  wrong=false;await click('核对原基金重叠预览');assert.equal(c.querySelector('[aria-label="基金重叠来源名称"]').value,'');assert.equal(c.querySelector('[aria-label="基金重叠直接快照"]').value,old.id);assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('opening candidate uses exact readback and final confirmation clears only its own inputs',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let candidateSaved=false,confirmationSaved=false,wrong=false,writes=0;
 const statement={id:'statement-1',fund:'fund-1',profile_id:'profile-1',shares:'10',nav:'2',as_of_ms:100,nav_date_ms:90,disclosure_date_ms:110};
 const file={id:statement.id,profile_id:'profile-1',name:'synthetic.json',raw:[],raw_sha256:'a'.repeat(64),parsed:{fund_code:'SYN',currency:'CNY',scope:'single_fund_position',shares:'10',nav:'2',as_of_ms:100,nav_date_ms:90,disclosure_date_ms:110,status:'confirmed',source:'synthetic'},issues:[]};
 const fund={...emptyFund,accounts:[{account:{id:'account-1'},profile:{id:'profile-1',capabilities:['manual_confirmation']}}],files:[{file,receipt:{file_id:file.id},account_legacy_unverified:false,account_label:'隔离合成'}]};
 const candidate={id:'candidate-1',prepared_ms:120,draft:{statement_id:file.id,kind:'opening_position',currency:'CNY',amount:'20',shares:'10',order_ms:100,estimate:null,estimate_ms:null,reason:'独立成本依据',distribution_ref:null,corrects:null},order:{id:'order-1',currency:'CNY',source_fingerprint:'fp'},anchor:{statement}};
 const confirmation={id:'confirmation-1',prepared_ms:130,file:{id:'confirmation-file',order_id:candidate.id,raw_sha256:'b'.repeat(64),wire:{shares:'10',value:'20',nav:'2',confirmation_ms:100,nav_ms:90,disclosure_ms:110},issues:[],raw:[]},projection:{state:'ready',projection:{confirmed_shares:'10',book_cost:'20'}}};
 const request=async o=>{
  if(o.action==='fund_view')return {fund_view:fund};
  if(o.action==='fund_orders_view')return {fund_orders_view:{at_ms:1767657600000,rows:candidateSaved?[{candidate:wrong?{...candidate,draft:{...candidate.draft,amount:'999'}}:candidate,confirmation:confirmationSaved?confirmation:null,lifecycle:{state:'pending'},projection:{state:'unknown'}}]:[],facts:[]}};
  if(o.action==='fund_order_prepare')return {fund_order_preview:{kind:'candidate',value:candidate}};
  if(o.action==='fund_order_finish'){writes++;if(o.token===candidate.id){candidateSaved=true;throw new Error('lost candidate response')}confirmationSaved=true;return {fund_orders_view:{at_ms:1767657600000,rows:[],facts:[]}}}
  if(o.action==='fund_confirmation_archive')return {fund_confirmation_file:confirmation.file};
  if(o.action==='fund_confirmation_prepare')return {fund_order_preview:{kind:'confirmation',value:confirmation}};
  throw new Error('unexpected '+o.action);
 };
 const click=async text=>act(async()=>{const e=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);e.click()});
 try{
  await act(async()=>root.render(h(modules.FundOpeningPanel.FundOpeningPanel,{readonly:false,request})));
  await click('读取可登记的基金声明与期初历史');await change(c.querySelector('[aria-label="基金期初来源"]'),file.id);await change(c.querySelector('[aria-label="基金期初账面成本"]'),'20');await change(c.querySelector('[aria-label="基金期初成本依据"]'),'独立成本依据');
  await click('预览基金期初持仓');await act(async()=>c.querySelector('[aria-label="基金期初候选预览"] input').click());await click('保存期初候选并继续核对');
  wrong=true;await click('读取可登记的基金声明与期初历史');assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='保存期初候选并继续核对').disabled,true);assert.equal(c.querySelector('[aria-label="基金期初账面成本"]').value,'20');
  wrong=false;await click('读取可登记的基金声明与期初历史');await click('生成并预览本人期初核对');await act(async()=>c.querySelector('[aria-label="基金期初确认预览"] input').click());await click('明确保存期初持仓');
  assert.equal(c.querySelector('[aria-label="基金期初账面成本"]').value,'');assert.equal(c.querySelector('[aria-label="基金期初成本依据"]').value,'');assert.equal(writes,2);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('lost account configuration preserves unrelated transcription and unlocks only after exact normal read',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),states=new Map();let committed=false,wrong=false,writes=0;
 const profile={id:'profile-new',account_reference:'account-new',enabled:false,recorded_ms:100,source_summary:'本地授权理由',capabilities:['manual_confirmation']};
 const account={account:{id:'account-new',platform:'southern',label:'验收账户',created_ms:100},profile};
 const request=async o=>{
  if(o.action==='fund_view')return {fund_view:{...emptyFund,accounts:committed?[wrong?{...account,profile:{...profile,source_summary:'wrong'}}:account]:[]}};
  if(o.action==='fund_account_configure'){writes++;committed=true;throw new Error('lost response')}
  throw new Error('unexpected '+o.action);
 };
 const click=async text=>act(async()=>{const e=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(e);assert.equal(e.disabled,false);e.click()});
 try{
  await act(async()=>root.render(h(modules.JournalDraftState.JournalDraftContext.Provider,{value:(id,state)=>state?states.set(id,state):states.delete(id)},h(modules.FundPanel.FundPanel,{readonly:false,request}))));
  await change(c.querySelector('[aria-label="基金账户本地别名"]'),'验收账户');
  await change(c.querySelector('[aria-label="基金配置理由"]'),'本地授权理由');
  await change(c.querySelector('[aria-label="抄录原件来源"]'),'无关抄录保留');
  await act(async()=>[...c.querySelectorAll('label')].find(e=>e.textContent.includes('明确追加本地配置版本')).querySelector('input').click());
  await click('确认保存基金平台配置');assert.equal([...states.values()].some(s=>s.uncertain),true);assert.equal(c.querySelector('[aria-label="基金配置理由"]').value,'本地授权理由');
  wrong=true;await click('核对本次基金资料写入');assert.equal([...states.values()].some(s=>s.uncertain),true);
  wrong=false;await click('核对本次基金资料写入');assert.equal([...states.values()].some(s=>s.uncertain),false);
  assert.equal(c.querySelector('[aria-label="基金配置理由"]').value,'');assert.equal(c.querySelector('[aria-label="抄录原件来源"]').value,'无关抄录保留');assert.equal(writes,1);assert.equal([...states.values()].some(s=>s.dirty),true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
