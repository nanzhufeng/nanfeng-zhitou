import React from 'react';
import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';
import {sameFundDraft} from '/src/fundDraftReceipt.ts';
import {settlementAccount,settlementPreview,settlementReceipt,localSettlementView} from '/src/testFixtures/fund-settlement-local.mjs';
import {terminationPreview,localCancellation,localOrdersView} from '/src/testFixtures/fund-order-local.mjs';
import frozen from '/@settlement-frozen';
import '/src/styles.css';import '/src/compact-navigation.css';
// ONLY the engineering summary is original Native61 replay. All identity, order,
// settlement and cash DTOs below are local synthetic examples. No native service.
const owner=frozen.summary.fund_portfolio.scope.owner;
const profile={authority:'fixture',user_id:owner,username:'基金结算局部浏览器',email:'settlement@local.invalid',device_id:'settlement-local',verified_ms:1000,expires_ms:Date.now()+600000};
const accounts=[...frozen.accounts.map((id,i)=>({id,label:'冻结基金账户'+i,currency:'CNY',opening:'0',opening_ms:0})),settlementAccount];
const result=()=>({mode:'online',profile,profiles:[],preferences:{revision:1,feature_review:{},hide_financial_data:false,report_currency:'CNY',ai_execution_enabled:false},devices:[],access_id:'settlement-local-grant',finance:null,sample:null,message:'',error:null});
const p=structuredClone(settlementPreview);p.owner=owner;p.context.owner=owner;p.file.owner=owner;
const initial=localSettlementView();initial.files[0].owner=owner;
window.settlementOps=[];window.settlementRejected=[];window.settlementFault='none';window.settlementLost=false;window.settlementStored=false;window.settlementCancelFault='none';
function history(){const view=structuredClone(initial);if(window.settlementStored){const row=structuredClone(settlementReceipt);row.receipt.preview=p;if(window.settlementFault==='wrong-receipt')row.receipt.preview={...p,draft:{...p.draft,reason:'异源理由'}};view.receipts=[row]}return view}
async function finance(o){window.settlementOps.push(o);let extra={};
 if(o.action==='open')extra={};
 else if(o.action==='read')extra={snapshot:{account:settlementAccount,securities:[],as_of_ms:1767657600001,trade_sources:{},view:{cash:'98.25',cash_fact_balance:'98.25',positions:[]},reversible_cash_ids:[],reversible_trade_ids:[],trades:[],cash_events:[{root:'9'.repeat(32),revision:0,event:{id:'9'.repeat(32),evidence:{raw:[]},action:{kind:'Record',fact:{amount:'98.25',effective_ms:'1767571200000',order:1}}}}]}};
 else if(o.action==='fund_orders_view')extra={fund_orders_view:localOrdersView(window.orderCancelled?[localCancellation()]:[])};
 else if(o.action==='fund_termination_prepare'){window.nativePending='orders';extra={fund_order_preview:terminationPreview}}
 else if(o.action==='fund_order_finish'){if(window.nativePending!=='orders')throw Error('Native语义：订单预览已被替换');window.orderCancelled=true;if(window.orderCancelLost)throw Error('局部订单取消回包丢失');extra={fund_orders_view:localOrdersView([localCancellation()])}}
 else if(o.action==='fund_view')extra={fund_view:{accounts:[],platforms:[],files:[]}};
 else if(o.action==='fund_settlement_view')extra={fund_settlement_view:history()};
 else if(o.action==='fund_settlement_prepare'){
  if(o.draft.file_id!==p.file.id||o.draft.cash_account!==settlementAccount.id||o.draft.reason!==p.draft.reason)throw Error('局部结算草稿不一致');
  if(window.delayPrepare)await new Promise(resolve=>{window.releasePrepare=resolve});window.nativePending='settlement';p.draft=structuredClone(o.draft);extra={fund_settlement_preview:structuredClone(p)};
 }
 else if(o.action==='fund_settlement_finish'){
  if(o.token!==p.id)throw Error('局部结算令牌不一致');
  if(!o.publish){
   if(window.settlementCancelFault==='lost-reply')throw Error('局部取消回包丢失');
   if(window.settlementCancelFault==='missing-view')return {...result(),finance:{unlocked:true,readonly:false,location:'settlement-local-only',accounts,securities:[],files:[],receipt:null,snapshot:null}};
   if(window.settlementCancelFault==='published-conflict'){const row=structuredClone(settlementReceipt);row.receipt.preview=structuredClone(p);extra={fund_settlement_view:{...history(),receipts:[row]}};return {...result(),finance:{unlocked:true,readonly:false,location:'settlement-local-only',accounts,securities:[],files:[],receipt:null,snapshot:null,...extra}}}
  }
  if(o.publish){if(!o.confirmed)throw Error('缺少明确确认');window.settlementStored=true;if(window.settlementLost)throw Error('局部合成写入回包丢失')}
  extra={fund_settlement_view:history()};
 }
 else if(o.action==='fund_settlement_archive'){window.nativePending=null;initial.files.push({...p.file,id:'local-archive',order_id:o.order_id,name:o.name,raw:o.raw,wire:null,issues:['局部合成归档示例']});extra={fund_settlement_view:history()}}
 else if(o.action==='summary_scope_prepare'){window.nativePending='scope';window.scopePreview={id:'scope-local-preview',draft:structuredClone(o.draft),groups:[],input_fingerprint:'a'.repeat(64)};extra={summary_scope_preview:window.scopePreview}}
 else if(o.action==='summary_scope_finish'){if(window.nativePending!=='scope')throw Error('Native语义：范围预览已失效');window.nativePending=null;if(window.scopeCancelLost)throw Error('局部合成范围取消丢回包');extra={summary_scope_inventory:{cash:accounts,groups:[],scopes:[]}}}
 else if(o.action==='summary_scope_view')extra={summary_scope_inventory:{cash:accounts,groups:frozen.summary.fund_portfolio.scope.groups.map(group=>({group,sources:[group.anchor]})),scopes:[frozen.summary.fund_portfolio.scope]}};
 else if(o.action==='summary_read')extra={summary:frozen.summary};
 else if(o.action==='summary_history')extra={summary_history:[]};
 else if(o.action==='accounts')extra={accounts};
 else{window.settlementRejected.push(o.action);throw Error('局部结算入口未实现 '+o.action)}
 return {...result(),finance:{unlocked:true,readonly:false,location:'settlement-local-only',accounts,securities:[],files:[],receipt:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[],fund_display_bootstrap:[],...extra}};
}
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
 if(command==='build_capabilities')return {identity:true,foundationProbe:false};if(command==='identity_service_status')return 'ready';if(command!=='identity_action')throw Error('Unexpected command '+command);
 const r=args.request;if(r.action==='boot')return result();if(r.action==='configuration_backup')return {...result(),configuration:{current_pending_bindings:[]}};
 if(r.action==='private_task_draft'&&r.operation.action==='read_economic_pending')return {...result(),private_economic_pending:{owner,revision:0,pending:null}};
 if(r.action==='finance')return finance(r.operation);throw Error('Unexpected identity action '+r.action);
}};
createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));
