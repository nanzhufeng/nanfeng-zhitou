import React from 'react';
import {createRoot} from 'react-dom/client';
import {AssetOverview} from '/src/AssetOverview.tsx';
import '/src/workspace-product.css';
import '/src/mobile-investment.css';
import '/src/confirmed-layout.css';
const h=React.createElement,now=Date.UTC(2026,9,7),id=n=>n.toString(16).padStart(32,'0'),fp=n=>n.toString(16).padStart(64,'0');
let owner='reading-browser-owner',generation=0,root,changedSource=false,delay=0;
const report=()=>({query:{currency:'USD',at_ms:now+generation,known_ms:now+generation,valuation_policy:'trade_date_v2',market_offset:0,market_max_age:300000,fx_max_age:300000},fingerprint:fp(100+generation),total:'123.45',status:'complete_estimate',rows:[{account:id(999),label:'ISOLATED SYNTHETIC QA',currency:'USD',cash:'123.45',holdings:null,issues:['missing_quote'],converted_cash:null,converted_holdings:null}]});
const frozen=Array.from({length:20},(_,n)=>{const value=report();value.query={...value.query,at_ms:now-(20-n)*86400000,known_ms:now-(20-n)*86400000};value.fingerprint=fp(n+1);return{id:id(n+1),created_ms:value.query.at_ms,report:value};});
window.fixture={ids:frozen.map(f=>f.id),frozenBefore:JSON.stringify(frozen),frozenNow:()=>JSON.stringify(frozen),calls:[],delayedResolve:null};
async function request(op){window.fixture.calls.push(op.action);if(op.action==='summary_history'){if(delay)await new Promise(resolve=>window.fixture.delayedResolve=resolve);return{summary_history:frozen.map((f,i)=>changedSource&&i===12?{...f,report:{...f.report,fingerprint:fp(900)}}:f)};}if(op.action==='portfolio_return_history_page')return{portfolio_return_history:[]};if(op.action==='read')return{snapshot:{account:{id:id(999),currency:'USD'},as_of_ms:now,securities:[],view:{cash:'123.45',cash_fact_balance:'123.45',positions:[]}}};return{};}
function mount(){root=createRoot(document.querySelector('#app'));const current=report();root.render(h('div',{className:'investment-workspace workspace-product'},h('main',{className:'investment-main',style:{height:'100dvh',overflow:'auto'}},h('div',{style:{paddingBottom:'800px'}},h(AssetOverview,{owner,revision:1,current,currency:'USD',assets:current.total,netAssets:null,liabilities:null,sourceStatus:'SYNTHETIC',request})))));}
function rebuild(kind){root.unmount();generation++;if(kind==='owner')owner='other-owner';if(kind==='source')changedSource=true;if(kind==='delay')delay=1;mount();}
for(const [kind,label] of [['same','重建同一来源'],['owner','切换资料主人'],['source','改变冻结来源'],['delay','延后来源返回']]){const b=document.createElement('button');b.textContent=label;b.dataset.fixtureAction=kind;b.addEventListener('click',()=>rebuild(kind));document.querySelector('#fixture-controls').append(b);}
mount();
