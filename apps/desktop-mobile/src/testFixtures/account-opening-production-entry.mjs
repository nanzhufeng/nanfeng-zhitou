import React from 'react';
import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';
import {settlementAccount} from '/src/testFixtures/fund-settlement-local.mjs';
import frozen from '/@opening-frozen';
import '/src/styles.css';
import '/src/compact-navigation.css';

// Local synthetic DTOs at the native bridge seam; only the engineering summary
// is an unchanged Native61 replay. This fixture never connects to any device.
const owner=frozen.summary.fund_portfolio.scope.owner;
const profile={authority:'fixture',user_id:owner,username:'账户期初局部浏览器',email:'opening@local.invalid',device_id:'opening-local',verified_ms:1000,expires_ms:Date.now()+600000};
let accounts=[settlementAccount],pending=null,committed=null;
window.openingOps=[];window.openingFault=null;window.openingCommits=0;
const result=()=>({mode:'online',profile,profiles:[],preferences:{revision:1,feature_review:{},hide_financial_data:false,report_currency:'CNY',ai_execution_enabled:false},devices:[],access_id:'opening-local-grant',finance:null,sample:null,message:'',error:null});
const snapshot=account=>({account,view:{cash:account.opening,cash_fact_balance:account.opening,positions:[]},securities:[],as_of_ms:1767657600001,trade_sources:{},trades:[],cash_events:[],reversible_cash_ids:[],reversible_trade_ids:[]});
async function finance(o){
 window.openingOps.push(structuredClone(o));let extra={};
 if(o.action==='preview'){
  if(o.input.kind!=='account')throw Error('local opening fixture only');
  const account={id:'local-opening-token',label:o.input.label.trim(),currency:o.currency,opening:o.input.opening,opening_ms:o.input.opening_ms,evidence:o.input.evidence};
  pending={token:account.id,input:structuredClone(o.input),result:snapshot(account)};
  extra.preview=structuredClone(pending);
  if(window.openingFault==='currency')extra.preview.result.account.currency='USD';
  if(window.openingFault==='label')extra.preview.result.account.label='其他合成账户';
  if(window.openingFault==='opening')extra.preview.result.account.opening='925';
  if(window.openingFault==='time')extra.preview.result.account.opening_ms+=86400000;
  if(window.openingFault==='evidence')extra.preview.result.account.evidence='unrelated local statement';
  if(window.openingFault==='allocation')extra.preview.result.account.id='unrelated-opening-token';
  if(window.openingFault==='existing'){extra.preview.token=settlementAccount.id;extra.preview.result.account.id=settlementAccount.id;}
 }
 else if(o.action==='confirm'){
  if(o.token!==pending?.token)throw Error('original local opening token required');
  if(!committed){committed=structuredClone(pending);accounts.push(committed.result.account);window.openingCommits++;}
  if(window.openingConfirmLost)throw Error('local opening reply lost after commit');
  extra={snapshot:committed.result,receipt:{token:o.token,committed:true,result:committed.result}};
 }
 else if(o.action==='receipt')extra={snapshot:committed?.result??null,receipt:{token:pending.token,committed:!!committed,result:committed?.result??null}};
 else if(o.action==='cancel')pending=null;
 else if(o.action==='read'){const account=accounts.find(a=>a.id===o.account);if(!account)throw Error('unknown local account');extra.snapshot=snapshot(account);}
 else if(o.action==='summary_read')extra.summary=frozen.summary;
 else if(o.action==='summary_history')extra.summary_history=[];
 else if(!['open','accounts'].includes(o.action))throw Error('local opening fixture does not implement '+o.action);
 // ledger::execute attaches recent_receipt to every completed operation.
 return {...result(),finance:{unlocked:true,readonly:false,location:'opening-local-only',accounts:structuredClone(accounts),securities:[],files:[],receipt:committed?{token:committed.token,committed:true,result:committed.result}:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[],fund_display_bootstrap:[],...extra}};
}
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
 if(command==='build_capabilities')return {identity:true,foundationProbe:false};
 if(command==='identity_service_status')return 'ready';
 if(command!=='identity_action')throw Error('Unexpected command '+command);
 const r=args.request;
 if(r.action==='boot')return result();
 if(r.action==='configuration_backup')return {...result(),configuration:{current_pending_bindings:[]}};
 if(r.action==='private_task_draft'&&r.operation.action==='read_economic_pending')return {...result(),private_economic_pending:{owner,revision:0,pending:null}};
 if(r.action==='finance')return finance(r.operation);
 throw Error('Unexpected identity action '+r.action);
}};
createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));
