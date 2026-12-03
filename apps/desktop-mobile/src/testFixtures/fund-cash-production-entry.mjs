import React from 'react';
import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';
import {sameFundDraft} from '/src/fundDraftReceipt.ts';
import {cashDraft as d,cashPreview,cashOriginal,cashItem,cashFundView} from '/src/testFixtures/fund-cash-local.mjs';
import {sourceAccount,sourceProfile,sourceFundView,sourceItem,sourceOriginal} from '/src/testFixtures/fund-source-local.mjs';
import {orderCandidate,terminationPreview,localOrdersView,orderFundView,orderConfirmationFile,orderConfirmationPreview} from '/src/testFixtures/fund-order-local.mjs';
import frozen from '/@cash-frozen';
import '/src/styles.css';import '/src/compact-navigation.css';
// Actual production Identity -> Ledger -> FundPanel -> FundAccountCash.
// Identity, account configuration and all cash DTOs are local synthetic examples.
// Only the unchanged portfolio summary is Native61 replay. No native/remote writes.
const owner=frozen.summary.fund_portfolio.scope.owner;
const sources=new URLSearchParams(location.search).get('sources')==='1';
const orders=new URLSearchParams(location.search).get('orders')==='1';
const profile={authority:'fixture',user_id:owner,username:'基金现金局部浏览器',email:'cash@local.invalid',device_id:'cash-local',verified_ms:1000,expires_ms:Date.now()+600000};
const accounts=[...frozen.accounts.map((id,i)=>({id,label:'冻结基金账户'+i,currency:'CNY',opening:'0',opening_ms:0,evidence:'Native61 identity replay'})),{id:d.cash_account,label:'本地现金账户',currency:d.currency,opening:'0',opening_ms:0,evidence:'local synthetic'}];
const result=()=>({mode:'online',profile,profiles:[],preferences:{revision:1,feature_review:{},hide_financial_data:false,report_currency:'CNY',ai_execution_enabled:false},devices:[],access_id:'cash-local-grant',finance:null,sample:null,message:'',error:null});
const finance=extra=>({unlocked:true,readonly:false,location:'cash-local-only',accounts,securities:[],files:[],receipt:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[],fund_display_bootstrap:[],...extra});
window.cashOps=[];window.cashRejected=[];window.cashScenario='normal';window.cashLookup='missing';window.cashFault='none';window.sourceFault='none';
window.orderCancelFault='none';let cancelledPreview=null;
function ordersView(){const facts=[{kind:'file',file:orderConfirmationFile}];if(cancelledPreview){const p=cancelledPreview,target=p.kind==='candidate'?p.value.draft.statement_id:p.kind==='confirmation'?p.value.file.order_id:p.value.termination.order_id,fact={kind:'cancelled',id:p.value.id,preview_kind:p.kind,target_id:window.orderCancelFault==='foreign'?'foreign-target':target,recorded_ms:1767657600001};if(window.orderCancelFault==='missing-time')delete fact.recorded_ms;facts.push(fact);if(window.orderCancelFault==='duplicate')facts.push(structuredClone(fact))}return localOrdersView(facts)}
const first=cashItem('local-cash-first'),older=cashItem('local-cash-older');
const read=async o=>{window.cashOps.push(o);let extra={};
 const kind=o.action.startsWith('fund_pending_redemption_source')?'redemption':o.action.startsWith('fund_pending_source')?'pending':o.action.startsWith('fund_settlement_source')?'actual':null;
 if(kind){
  const first=Array.from({length:30},(_,i)=>sourceItem(kind,i+1)),older=sourceItem(kind,31);
  if(o.account!==sourceAccount)throw Error('Local source account mismatch');
  if(o.action.endsWith('_page'))extra={[o.action]:o.before?{rows:window.sourceFault==='overlap'?[first[0],older]:[older],next_before:null}:{rows:first,next_before:first.at(-1).receipt.id}};
  else if(o.action.endsWith('_profiles'))extra={[o.action]:{rows:[{profile_id:sourceProfile,account:sourceAccount,configured_ms:'1767571200000',last_reviewed_ms:'1767657600000',review_count:31}],next_before:null}};
  else if(o.action.endsWith('_original'))extra={fund_account_original:sourceOriginal};
  else if(o.action.endsWith('_by_id')){const item=[...first,older].find(i=>i.receipt.id===o.id)??null;if(item&&window.sourceFault==='unknown')item.current.comparison={status:'unknown',reason:kind==='actual'?'actual_settlement_source_amount_missing':kind==='redemption'?'pending_redemption_requested_shares_missing':'pending_evidence_incomplete'};extra={[o.action.replace('_by_id','_lookup')]:{complete:true,item}};}
  else throw Error('No source write capability in local read-only history fixture');
 }
 else if(o.action==='open'||o.action==='read'||o.action==='fund_cancel')extra={};
 else if(o.action==='fund_orders_view')extra={fund_orders_view:orders?ordersView():{at_ms:frozen.summary.query.at_ms,holdings:[],rows:[],facts:[]}};
 else if(o.action==='fund_view')extra={fund_view:orders?orderFundView:sources?sourceFundView:cashFundView};
 else if(orders&&o.action==='fund_termination_prepare'){cancelledPreview=null;extra={fund_order_preview:terminationPreview}}
 else if(orders&&o.action==='fund_confirmation_prepare'){cancelledPreview=null;extra={fund_order_preview:orderConfirmationPreview}}
 else if(orders&&o.action==='fund_order_prepare'){cancelledPreview=null;extra={fund_order_preview:{kind:'candidate',value:orderCandidate}}}
 else if(orders&&o.action==='fund_order_finish'){if(o.publish!==false||o.confirmed!==false)throw Error('Local order fixture only permits cancelling previews');cancelledPreview=[terminationPreview,orderConfirmationPreview,{kind:'candidate',value:orderCandidate}].find(p=>p.value.id===o.token);if(!cancelledPreview)throw Error('Local cancellation token mismatch');extra={fund_orders_view:ordersView()}}
 else if(o.action==='summary_scope_view')extra={summary_scope_inventory:{cash:accounts,groups:frozen.summary.fund_portfolio.scope.groups.map(group=>({group,sources:[group.anchor]})),scopes:[frozen.summary.fund_portfolio.scope]}}
 else if(o.action==='summary_read')extra={summary:frozen.summary};
 else if(o.action==='summary_history')extra={summary_history:[]};
 else if(o.action==='accounts')extra={accounts};
 else if(o.action==='fund_originals')extra={fund_originals:{rows:[{id:cashOriginal.id,sha256:cashOriginal.document_sha256,label:'本地现金原件'}],next_offset:null}}
 else if(o.action==='fund_original_candidate')extra={fund_account_original:cashOriginal};
 else if(o.action==='fund_account_cash_prepare'){if(!sameFundDraft(o.draft,d))throw Error('本地现金草稿不一致');extra={fund_account_cash_preview:cashPreview}}
 else if(o.action==='fund_account_cash_confirm'){if(!sameFundDraft(o.preview,cashPreview)||o.confirmed!==true)throw Error('未明确确认精确本地草稿');if(window.cashScenario==='lost')throw Error('本地模拟回包丢失');extra={fund_account_cash_receipt:cashItem().receipt}}
 else if(o.action==='fund_account_cash_by_id'){if(o.id!==cashPreview.id||o.account!==d.cash_account)throw Error('精确核对身份不符');let item=cashItem();if(window.cashLookup==='invalid')delete item.current;extra={fund_account_cash_lookup:window.cashLookup==='missing'?{complete:true}:window.cashLookup==='absent'?{complete:true,item:null}:{complete:true,item}}}
 else if(o.action==='fund_account_cash_page')extra={fund_account_cash_page:o.before?{rows:window.cashFault==='duplicate'?[older,older]:[older],next_before:null}:{rows:[first],next_before:first.receipt.id}}
 else {window.cashRejected.push(o.action);throw Error('本地现金入口未实现 '+o.action)}
 return {...result(),finance:finance(extra)};
};
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
 if(command==='build_capabilities')return {identity:true,foundationProbe:false};
 if(command==='identity_service_status')return 'ready';
 if(command!=='identity_action')throw Error('Unexpected command '+command);
 const r=args.request;if(r.action==='boot')return result();
 if(r.action==='configuration_backup')return {...result(),configuration:{current_pending_bindings:[]}};
 if(r.action==='private_task_draft'&&r.operation.action==='read_economic_pending')return {...result(),private_economic_pending:{owner,revision:0,pending:null}};
 if(r.action==='finance')return read(r.operation);
 throw Error('Unexpected identity action '+r.action);
}};
createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));
