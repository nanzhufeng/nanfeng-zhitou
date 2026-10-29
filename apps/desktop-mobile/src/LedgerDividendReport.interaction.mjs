import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://synthetic-dividend-ledger.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const owner='1'.repeat(32),account={id:'2'.repeat(32),currency:'USD',label:'Synthetic source account',opening:'1000',opening_ms:1,evidence:'isolated synthetic'};
const security={catalog:'3'.repeat(32),instrument:'4'.repeat(32),listing:'5'.repeat(32),revision:1,symbol:'SYN_DIV',venue:'XNAS',currency:'USD',name:'Synthetic only',evidence:'isolated fixture',kind:'stock',timezone:'UTC',from_ms:0};
const source='c'.repeat(64),raw={id:'a'.repeat(64),sha256:'b'.repeat(64),account:'U_SYN_M3_DIV',period:'2026-09',version:1,format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:false};
const dividend={stable_id:'d'.repeat(64),account:raw.account,source_type:'Dividends',date_time_text:'20260910;120000',money:{amount:'8.75',currency:'USD'},conid:'100700',symbol:'SYN_DIV',description:'ISOLATED SYNTHETIC reviewed net cash'};
const parsed={raw_id:raw.id,raw_sha256:raw.sha256,parser_version:'ibkr-flex-standard-source-v1|test',parsed_sha256:'e'.repeat(64),source:{broker:'ibkr',account:raw.account,period:raw.period,raw_sha256:raw.sha256,parser_version:'ibkr-flex-standard-source-v1',complete_numeric_schema_verified:false,trades:[],positions:[],cash_flows:[],dividends:[dividend],fees:[],interest:[],corporate_actions:[],nav_snapshots:[]}};
const business=1790812740000,ex=1788566400000,application='6'.repeat(32),cash='7'.repeat(32),token='8'.repeat(64),evidence='Human checked synthetic source, security, dates and exact amounts';
const requestScope={scope:{context:{owner,account:account.id,currency:'USD'},listing:security.listing},business_ms:business,known_ms:2000};
const originalReceipt={request:requestScope,application_id:application,cash_root:cash,entitlement_fingerprint:'a'.repeat(64),dividend_income_confirmed:true,recorded_ms:1000,evidence};
const entitlementView={account:account.id,business_ms:business,as_of_ms:2000,issues:[],choices:[{request:requestScope,entitlement:{application_id:application,currency:'USD',payable_ms:1789041600000,gross:'10',tax:'1.25',net:'8.75',due:true,cash_booked:false},cash:[{root:cash,amount:'8.75',currency:'USD',effective_ms:1789041600000,source:'independent existing cash fixture'}]}]};
const legacyFixture={owner,account,security,source,raw,dividend,parsed,business,ex,application,cash,token,evidence,requestScope,originalReceipt,entitlementView};
const nativePath=process.env.M3_DIVIDEND_UI_DTO;
const nativeDto=nativePath?JSON.parse(readFileSync(nativePath,'utf8')):null;
const nativeFixture=nativeDto?{dto:nativeDto,owner:nativeDto.preview.association.receipt.request.scope.context.owner,account:nativeDto.account,security:nativeDto.preview.draft.mapping.security,source:nativeDto.source,raw:{id:nativeDto.parsed.raw_id,sha256:nativeDto.parsed.raw_sha256,account:nativeDto.parsed.source.account,period:nativeDto.parsed.source.period,version:1,format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:false},dividend:nativeDto.parsed.source.dividends[0],parsed:nativeDto.parsed,business:nativeDto.preview.draft.business_ms,ex:nativeDto.preview.draft.ex_entitlement_ms,application:nativeDto.preview.draft.application_id,cash:nativeDto.preview.association.receipt.cash_root,token:nativeDto.preview.token,evidence:nativeDto.preview.draft.mapping.evidence,originalReceipt:nativeDto.preview.association.receipt,entitlementView:{account:nativeDto.account.id,business_ms:nativeDto.preview.draft.business_ms,as_of_ms:nativeDto.preview.association.receipt.request.known_ms,issues:[],choices:[{request:nativeDto.preview.association.receipt.request,entitlement:{application_id:nativeDto.preview.draft.application_id,currency:'USD',payable_ms:nativeDto.preview.provenance.effective_ms,gross:'10',tax:'1.25',net:'8.75',due:true,cash_booked:false},cash:[]}]}}:null;
async function click(c,label){const node=c.querySelector('button[aria-label="'+label+'"]')??[...c.querySelectorAll('button')].find(e=>e.textContent===label&&!e.closest('[hidden]'));assert.ok(node,'available button: '+label);assert.equal(node.disabled,false);await act(async()=>{node.click();await new Promise(r=>setTimeout(r,0))})}
async function input(c,label,value){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,'available field: '+label);const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;await act(async()=>{Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
async function check(c,label){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);await act(async()=>e.click())}
async function fill(c,first,context=legacyFixture){const {dividend,account,security,business,application,cash,ex,evidence}=context;for(const [label,value] of [['月档分红记录',dividend.stable_id],['月档分红账户',account.id],['月档分红证券',security.listing],['月档分红UTC偏移','0'],['月档分红截止UTC',new Date(business).toISOString().slice(0,23)]])await input(c,label,value);await click(c,'读取原已应用权益与现金');await input(c,'月档分红权益',application);if(first)await input(c,'月档分红现金模式','first_source_cash');else await input(c,'月档分红现金',cash);if(context.dto){await input(c,'月档分红来源拆分','explicit_legs');for(const leg of context.dto.preview.draft.cash_legs)await input(c,'月档分红现金腿 '+leg.stable_id,leg.role)}for(const [label,value] of [['月档分红除权UTC',new Date(ex).toISOString().slice(0,23)],['月档分红gross','10.00'],['月档分红tax','1.2500'],['月档分红net','8.750'],['月档分红依据',evidence]])await input(c,label,value);await check(c,'已核对券商分红输入');await click(c,'预览券商分红来源关联');await check(c,'确认券商分红关联')}
for(const first of [false,true,...(nativeFixture?['native_legs']:[])])for(const mode of ['known','lost','foreign'])test('Ledger monthly dividend '+(first==='native_legs'?'Native explicit legs ':first?'first source cash ':'')+'withdraws snapshots and invalidates reports'+(mode==='lost'?' across lost response, actual departure and settings return':mode==='foreign'?' and refuses foreign source and entitlement receipts before account read':''),{timeout:15000},async()=>{
 const multi=first==='native_legs',context=multi?nativeFixture:legacyFixture;const {owner,account,security,source,raw,dividend,parsed,business,ex,application,cash,token,evidence,originalReceipt,entitlementView}=context;
 const lost=mode!=='known';
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 let prepared,finishCommit,committed=false,closeHandler,receiptReads=0;
 const base={readonly:false,unlocked:true,location:'synthetic-dividend-vault',accounts:[account],securities:[security],files:[],receipt:null,snapshot:null};
 const snapshot=()=>({account,securities:[security],as_of_ms:committed?2000:1000,trade_sources:{},reversible_cash_ids:[],reversible_trade_ids:[],cash_events:[],trades:[],view:{cash:(multi?(committed?'807.75':'799'):'1008.75'),cash_fact_balance:(multi?(committed?'807.75':'799'):'1008.75'),positions:[]}});
 const association=multi?nativeDto.preview.association.receipt:{...originalReceipt,cash_root:first?'a'.repeat(32):cash};
 const exactReceipt=()=>multi?structuredClone(nativeDto.receipt):({token:prepared.token,draft:prepared.draft,provenance:prepared.provenance,association:{...association,recorded_ms:2000}});
 const transport=async op=>{
  calls.push(op);
  if(op.action==='read')return {...base,snapshot:snapshot()};
  if(op.action==='summary_scope_view')return {...base,summary_scope_inventory:{cash:[account],groups:[],scopes:[{id:'0'.repeat(32),owner,label:'Synthetic complete cash scope',cash_accounts:[account.id],groups:[],reason:'Isolated current owner scope',confirmed_ms:1}]}};
  if(op.action==='summary_read')return {...base,summary:{query:op.query,fingerprint:'before-dividend-association',total:(multi?(committed?'807.75':'799'):'1008.75'),status:'complete_estimate',rows:[{account:account.id,label:account.label,currency:'USD',cash:(multi?(committed?'807.75':'799'):'1008.75'),holdings:'0',converted_cash:null,converted_holdings:null,issues:[]}]}};
  if(op.action==='portfolio_return_sources'){const known=Date.now(),report=at=>({query:{...op.query.summary,at_ms:at,known_ms:known},fingerprint:'synthetic-return-boundary',total:(multi?(committed?'807.75':'799'):'1008.75'),status:'complete_estimate',rows:[]});return {...base,portfolio_return_sources:{opening:report(op.query.from_ms),closing:report(op.query.summary.at_ms),flows:[],issues:[],fingerprint:'before-source-dividend-recognition'}};}
  if(op.action==='broker_month_parsed_read')return {...base,broker_month_parsed:parsed};
  if(op.action==='dividend_receipt_view')return {...base,dividend_receipt_view:first?{...entitlementView,choices:entitlementView.choices.map(choice=>({...choice,cash:[]}))}:entitlementView};
  if(op.action==='broker_dividend_prepare'){if(multi){assert.deepEqual(op.draft,nativeDto.preview.draft);prepared=structuredClone(nativeDto.preview);return {...base,broker_dividend_preview:prepared};}assert.equal(op.draft.cash_root,first?'':cash);assert.equal(op.draft.cash_mode,first?'first_source_cash':undefined);prepared={token,draft:op.draft,provenance:{raw_id:raw.id,raw_sha256:raw.sha256,parser_version:parsed.parser_version,kind:'dividend',record:dividend,mapping:op.draft.mapping,effective_ms:1789041600000},association:{token:'9'.repeat(64),receipt:association,prefix:[1,2]},expires_ms:Date.now()+300000};return {...base,broker_dividend_preview:prepared};}
  if(op.action==='broker_dividend_confirm')return new Promise((resolve,reject)=>{finishCommit=()=>{committed=true;if(mode==='lost')reject(Error('synthetic response lost after commit'));else if(mode==='foreign')resolve({...base,broker_dividend_receipt:multi?{...exactReceipt(),cash_legs:exactReceipt().cash_legs.map((l,i)=>i===1?{...l,role:'gross_dividend'}:l)}:{...exactReceipt(),provenance:{...prepared.provenance,raw_sha256:'f'.repeat(64)}}});else resolve({...base,broker_dividend_receipt:exactReceipt(),snapshot:{...snapshot(),view:{...snapshot().view,cash:'999999'}}});};});
  if(op.action==='broker_dividend_receipt'){assert.equal(op.source,source);assert.equal(op.token,token);receiptReads++;const value=exactReceipt();return {...base,broker_dividend_receipt:mode==='foreign'&&receiptReads===1?{...value,association:{...value.association,application_id:'0'.repeat(32)}}:value};}
  return base;
 };
 const credentials={scope:'synthetic-dividend-broker',owner,request:async()=>({revision:0,references:[],configured:null}),month:async()=>({status:'read',view:{source,jobs:[],raw:[raw],has_more:false}})};
 const lifecycle={onCloseRequested:async callback=>{closeHandler=callback;return()=>{}},destroy:async()=>{throw Error('fixture must return to receipt, never destroy')}};
 const workspaceProps={profile:{username:'Synthetic dividend '+mode,email:'fixture@local.invalid',device_id:'fixture',verified_ms:1},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:true,windowLifecycle:lifecycle,ledger:(page,navigate,observe,renderHome)=>h(Ledger,{identity:'synthetic-dividend-identity',identityOwner:owner,page,transport,onNavigate:navigate,onDraftStateChange:observe,renderHome})};
 try{
  await act(async()=>{root.render(h(BrokerCredentialsContext.Provider,{value:credentials},h(InvestmentWorkspace,workspaceProps)));await new Promise(r=>setTimeout(r,0))});
  await input(c,'切换功能模块','holdings');assert.equal(c.querySelector('[aria-label="当前账本"]').closest('[hidden]'),null);
  await input(c,'切换功能模块','portfolio');await click(c,'读取跨币汇总');await click(c,'读取范围收益来源');
  assert.ok([...c.querySelectorAll('button')].some(b=>b.textContent==='预览范围收益'),'actual return sources have entered the existing return review model');
  await input(c,'切换功能模块','settings');await click(c,'读取连接配置');await click(c,'读取已保存解析');await fill(c,first,context);
  const readsBeforeConfirm=calls.filter(o=>o.action==='read').length;
  await click(c,'确认券商分红来源关联');assert.equal(typeof finishCommit,'function');
  assert.equal(c.querySelector('[aria-label="当前账本"]'),null,'possibly committed association withdraws old snapshot before response');
  assert.ok(c.textContent.includes('上次查询（已过期）'),'old total must no longer be current');
  assert.ok(![...c.querySelectorAll('button')].some(b=>b.textContent==='预览范围收益'),'old range return sources and freeze eligibility must be withdrawn before the response');
  await act(async()=>{finishCommit();await new Promise(r=>setTimeout(r,0))});
  if(lost){
   assert.equal(calls.filter(o=>o.action==='read').length,readsBeforeConfirm,'unknown response must not manufacture verified account read');
   await input(c,'切换功能模块','market');assert.equal(c.querySelector('.investment-workspace').dataset.page,'market','actually leave the settings page');
   let prevented=false;await act(async()=>closeHandler({preventDefault(){prevented=true}}));
   assert.equal(prevented,true,'uncertain source receipt must remain protected after leaving');
   await click(c,'返回核对回执');assert.equal(c.querySelector('.investment-workspace').dataset.page,'settings','actual close-return must use the original settings form');
   assert.ok(c.querySelector('[aria-label="券商分红来源关联预览"]'),'original pending source review survives navigation');
   await click(c,'核对同一分红回执');
   if(mode==='foreign'){assert.equal(calls.filter(o=>o.action==='read').length,readsBeforeConfirm,'foreign entitlement receipt cannot unlock the account read');assert.equal(c.querySelector('[aria-label="当前账本"]'),null);assert.ok(c.querySelector('[aria-label="券商分红来源关联预览"]'));await click(c,'核对同一分红回执');}
  }
  assert.equal(calls.filter(o=>o.action==='broker_dividend_confirm').length,1,'never resend the confirmation');
  assert.equal(calls.filter(o=>o.action==='read').length,readsBeforeConfirm+1,'only verified source and entitlement receipt trigger the original account read');
  assert.equal(calls.filter(o=>o.action==='read').at(-1).account,account.id);
  const current=c.querySelector('[aria-label="当前账本"]');assert.ok(current);assert.ok(current.textContent.includes((multi?(committed?'807.75':'799'):'1008.75')));assert.ok(!current.textContent.includes('999999'),'commit response snapshot must never replace the original account read');
  assert.ok(c.textContent.includes('上次查询（已过期）'),'association does not automatically refreeze old return report');
  assert.ok(![...c.querySelectorAll('button')].some(b=>b.textContent==='预览范围收益'),'verified association still requires freshly read range return sources');
 }finally{if(finishCommit&&!committed)await act(async()=>finishCommit());await act(async()=>root.unmount());c.remove()}
});
