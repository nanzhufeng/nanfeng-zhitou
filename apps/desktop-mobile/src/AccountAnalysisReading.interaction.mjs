import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundAccountAnalysis,BrokerAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});

// Already-computed UI data. This fixture does not implement financial calculations.
const performance={account:'synthetic',currency:'CNY',from_ms:Date.UTC(2026,0,1),points:[
 {at_ms:Date.UTC(2026,0,2),source:'first',net_assets:'110',profit:'10',twr:{status:'certified',interval:{lower:'0.1',upper:'0.1'}},mwr_period:{lower:'0.1',upper:'0.1'},mwr_annualized:{status:{status:'unique'}},external_flows:[],issues:[]},
 {at_ms:Date.UTC(2026,0,3),source:'last',net_assets:'105',profit:'5',twr:{status:'certified',interval:{lower:'0.05',upper:'0.05'}},mwr_period:{lower:'0.05',upper:'0.05'},mwr_annualized:{status:{status:'unique'}},external_flows:[],issues:[]}
]};
function fixture(kind){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();
 const request=async op=>op.action==='broker_account_analysis'?{broker_account_analysis:{version:'broker-account-analysis-v1',account:op.source,selected_raw_id:'raw',periods:[],rows:[],performance,from_date:'2026-01-01',to_date:'2026-01-03',issues:[]}}:{fund_account_analysis:{version:'fund-account-analysis-v2',accounts:op.accounts,rows:[],performance,from_date:'2026-01-01',to_date:'2026-01-03',issues:[]}};
 const render=(account='A',allowed=true)=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(kind==='fund'?FundAccountAnalysis:BrokerAccountAnalysis,{scope:'reading',account,rawId:'raw',source:account,accounts:[{id:'A',label:'甲渠道'},{id:'B',label:'乙渠道'}],initialTab:'收益情况',request:allowed?request:undefined,masked:false,onBack:()=>{},benchmarkRead:async()=>{throw Error('No network in reading test')}}))));
 const button=name=>[...node.querySelectorAll('button')].find(e=>e.getAttribute('aria-label')===name||e.textContent===name);
 const click=name=>act(async()=>{assert.ok(button(name),name);button(name).click()});
 const channel=id=>act(async()=>{const select=node.querySelector('[aria-label="基金渠道"]');select.value=id;select.dispatchEvent(new Event('change',{bubbles:true}))});
 const collapsed=()=>{assert.equal(!!node.querySelector('.analysis-return-chart'),false,'curve must remain collapsed');assert.equal(button('展开曲线')?.getAttribute('aria-expanded'),'false')};
 const expanded=()=>{assert.ok(node.querySelector('.analysis-return-chart'));assert.equal(button('收起曲线')?.getAttribute('aria-expanded'),'true')};
 return {node,root,render,click,channel,collapsed,expanded,close:async()=>{await act(async()=>root.unmount());node.remove()}};
}
test('curve collapse restores after tabs, workspace remount and account switches',async()=>{
 const f=fixture('broker');try{
  await f.render();f.expanded();await f.click('收起曲线');f.collapsed();
  await f.click('个股盈亏');await f.click('收益情况');f.collapsed();
  await act(async()=>f.root.render(null));await f.render();f.collapsed();
  await f.render('B');f.expanded();await f.render('A');f.collapsed();
  await f.click('展开曲线');f.expanded();await f.click('个股盈亏');await f.click('收益情况');f.expanded();
 }finally{await f.close()}
});
test('fund aggregate and each channel restore their own curve visibility without revealing it after access loss',async()=>{
 const f=fixture('fund');try{
  await f.render('A:B');await f.click('收起曲线');
  await f.channel('A');f.expanded();await f.click('收起曲线');
  await f.channel('B');f.expanded();await f.channel('A');f.collapsed();
  await f.channel('');f.collapsed();await act(async()=>f.root.render(null));await f.render('A:B');f.collapsed();
  await f.render('A:B',false);assert.equal(!!f.node.querySelector('.analysis-return-chart'),false);assert.match(f.node.textContent,/请先解锁/);
  await f.render('A:B');f.collapsed();await f.channel('B');f.expanded();
 }finally{await f.close()}
});
