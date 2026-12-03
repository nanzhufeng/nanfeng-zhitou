import React from 'react';
import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';
import '/src/styles.css';import '/src/compact-navigation.css';
import frozen from '/@fund97-frozen';
// Isolated browser transport. Native61 report/summary are frozen read replies;
// fund_view and Identity bootstrap are explicitly local synthetic DTOs, never Native proof.
const frozenBefore=JSON.stringify(frozen);window.frozenUnchanged=()=>JSON.stringify(frozen)===frozenBefore;
const owner=frozen.summary.fund_portfolio.scope.owner;
const profile={authority:'fixture',user_id:owner,username:'基金局部浏览器',email:'fund97@local.invalid',device_id:'fund97',verified_ms:1000,expires_ms:Date.now()+600000};
const accountLabels=['南方直销','建信直销','华安直销','景顺长城直销','广发直销'];
const fundAccounts=frozen.accounts.map((id,i)=>({account:{id,owner,platform:['southern','ccb','huaan','invesco_great_wall','gf'][i],label:accountLabels[i],created_ms:1},profile:{id:'profile-'+i,account_reference:id,enabled:true,recorded_ms:1,source_summary:'局部浏览器合成配置',capabilities:[]}}));
const account=fundAccounts[0],wire={fund_code:'LOCAL97',currency:'CNY',scope:'single_fund_position',shares:'9007199254740993.125',nav:'1.1000',book_cost:'9007199254740993.120',as_of_ms:1767657599999,nav_date_ms:1767657599999,disclosure_date_ms:1767657599999,status:'confirmed',source:'本地域合成资料，仅核对界面与回执保护',source_method:'local_file'};
const file={id:'local-fund-file97',profile_id:account.profile.id,name:'基金局部合成资料.json',raw:Array.from(new TextEncoder().encode(JSON.stringify(wire))),raw_sha256:'a'.repeat(64),received_ms:1767657599999,parsed:wire,issues:[]};
const report={result:'matched',input_fingerprint:'local97-only'},item={account_reference:account.account.id,account_label:account.account.label,account_legacy_unverified:false,file,receipt:{file_id:file.id,confirmed_ms:1767657599999,report},current:report,valuation:null,cost_comparison:{state:'compared',source_cost:wire.book_cost,local_cost:wire.book_cost,difference:'0',shares_match:true}};
const fundView={accounts:fundAccounts,platforms:fundAccounts.map(a=>({platform:a.account.platform,configured:true,enabled:true,connected:false,verified:false,profile:a.profile})),files:[item],next_cursor:null};
const cashId=frozen.summary.fund_portfolio.scope.cash_accounts[0];
const accounts=[...fundAccounts.map(a=>({id:a.account.id,label:a.account.label,currency:'CNY',opening:'0',opening_ms:0,evidence:'local97 synthetic account presentation'})),{id:cashId,label:'组合现金',currency:'CNY',opening:'0',opening_ms:0,evidence:'frozen61 cash identity'}];
const result=()=>({mode:'online',profile,profiles:[],preferences:{revision:1,feature_review:{},hide_financial_data:false,report_currency:'CNY',ai_execution_enabled:false},devices:[],access_id:'fund97-local-grant',finance:null,sample:null,message:'',error:null});
const finance=extra=>({unlocked:true,readonly:false,location:'fund97-local-synthetic',accounts,securities:[],files:[],receipt:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[],fund_display_bootstrap:[],...extra});
window.ops=[];window.rejected=[];
const read=async o=>{window.ops.push(o);let extra={};
 if(o.action==='fund_cancel')return {...result(),finance:finance({})};
 if(o.action==='open'||o.action==='read')extra={};
 else if(o.action==='fund_orders_view')extra={fund_orders_view:{at_ms:frozen.summary.query.at_ms,holdings:[]}};
 else if(o.action==='fund_view')extra={fund_view:fundView};
 else if(o.action==='summary_scope_view')extra={summary_scope_inventory:{cash:accounts,groups:frozen.summary.fund_portfolio.scope.groups.map(group=>({group,sources:[group.anchor]})),scopes:[frozen.summary.fund_portfolio.scope]}};
 else if(o.action==='summary_read')extra={summary:frozen.summary};
 else if(o.action==='summary_history')extra={summary_history:[]};
 else if(o.action==='fund_ledger_account_analysis'){
  const match=[frozen.current,...frozen.children].find(r=>JSON.stringify([...r.accounts].sort())===JSON.stringify([...o.accounts].sort()));
  if(!match||o.summary.fingerprint!==frozen.summary.fingerprint)throw Error('Frozen analysis scope mismatch');extra={fund_account_analysis:match};
 }
 else if(o.action==='fund_account_cash_page')extra={fund_account_cash_page:{items:[],next_cursor:null}};
 else {window.rejected.push(o.action);throw Error('Unavailable in local97 read-only transport: '+o.action)}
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
