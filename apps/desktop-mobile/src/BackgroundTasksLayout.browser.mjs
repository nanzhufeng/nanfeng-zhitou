import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
import {original} from './AiTaskRecord.fixture.mjs';

const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url);
const {chromium}=require('playwright');
const fixture=structuredClone(original);
fixture.tasks[0].task.privacy.allow_private=false;
const scope=fixture.tasks[0].task.scope;
const entry=`
import React from 'react';
import {createRoot} from 'react-dom/client';
import {InvestmentWorkspace} from '/src/InvestmentWorkspace.tsx';
import '/src/styles.css';
import '/src/compact-navigation.css';
const empty=new URLSearchParams(location.search).has('empty');
const ai=${JSON.stringify(fixture)},scope=${JSON.stringify(scope)};
const watch={reports:empty?[]:[{job:{id:'d'.repeat(32),task_key:'财报变化跟踪',scope},state:'waiting',next_due_ms:1700000000000,runs:[],notifications:[]}],facts:[],handling:[]};
const sources=['vix','vxn','csi300','sse','sp500','ndx'].map(id=>({id,name:id,checkedMs:0,fetchedMs:0,sourceTime:'',value:'',error:''}));
window.calls=[];
window.isTauri=true;
window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
 if(command==='build_capabilities')return {platform:'windows'};
 if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};
 if(command==='public_market_background'){
  window.calls.push(args.action);
  if(args.action!=='state')throw Error('fixture must not schedule platform work');
  return {platform:'android',enabled:false,scheduled:false,running:false,intervalMs:900000,sources};
 }
 if(command==='ordinary_research_action'){
  const {namespace,operation}=args.request;
  window.calls.push(operation.action);
  if(operation.action==='accounts')return {ordinary_securities:[]};
  if(operation.action==='watch_view')return {watch_view:watch};
  if(operation.action==='ai_view'){
   if(window.rejectRead)throw Error('本机读取失败');
   return {ordinary_ai_namespace:namespace,ordinary_ai_scopes:empty?[]:[scope],
    ai_view:empty?{tasks:[],facts:[]}:ai};
  }
 }
 return {};
}};
const noop=()=>{};
createRoot(document.getElementById('root')).render(React.createElement(InvestmentWorkspace,{
 guest:true,busy:false,devices:[],windowLifecycle:{onCloseRequested:async()=>noop,destroy:async()=>{}},profile:{username:'guest',email:'',device_id:'isolated'},
 onCheck:noop,onDevices:noop,onLogout:noop,onRevoke:noop
}));
`;
const plugin={
 name:'background-task-workspace-fixture',
 configureServer(server){server.middlewares.use(async(req,res,next)=>{
  if(!req.url?.startsWith('/background-workspace-check'))return next();
  res.setHeader('Content-Type','text/html;charset=utf-8');
  res.end(await server.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/background-task-entry.jsx"></script>'));
 });},
 resolveId(id){if(id==='/background-task-entry.jsx')return '\0background-task-entry.jsx';},
 load(id){if(id==='\0background-task-entry.jsx')return entry;},
};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
let browser;
const results=[];
try{
 await server.listen();
 browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME});
 for(const [width,empty] of [[320,true],[413,false],[814,false]]){
  const page=await browser.newPage({
   viewport:{width,height:840},isMobile:true,hasTouch:true,
   userAgent:'Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 Chrome/135.0.0.0 Mobile Safari/537.36',
  });
  page.setDefaultTimeout(8500);
  const errors=[];
  page.on('pageerror',error=>errors.push(error.message));
  await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
  await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/background-workspace-check'+(empty?'?empty':''));
  await page.locator('.investment-workspace').waitFor();
  const avatar=page.getByRole('button',{name:'打开个人中心',exact:true});
  if(!await avatar.isVisible())await page.getByRole('button',{name:'资产',exact:true}).click();
  await avatar.click();
  await page.getByRole('button',{name:'后台任务',exact:true}).click();
  await page.getByRole('heading',{name:'后台任务',exact:true}).waitFor();
  const tabs=page.getByRole('navigation',{name:'后台任务类型'});
  const taskArea=page.getByRole('region',{name:'公开资料本地跟踪'});
  const market=page.getByRole('region',{name:'公开行情后台更新'});
  const selectedTab=tabs.getByRole('button',{name:'跟踪任务'});
  assert.equal(await selectedTab.getAttribute('aria-pressed'),'true');
  const style=await selectedTab.evaluate(el=>{
   const view=getComputedStyle(el);
   return {background:view.backgroundColor,decoration:view.textDecorationLine,height:el.offsetHeight};
  });
  assert.notEqual(style.background,'rgba(0, 0, 0, 0)');
  assert.notEqual(await tabs.evaluate(el=>getComputedStyle(el).backgroundColor),style.background);
  assert.equal(style.decoration,'none');
  assert.ok(style.height>=44);

  await market.getByText('已关闭',{exact:true}).waitFor();
  const primary=await taskArea.boundingBox(),helper=await market.boundingBox();
  if(width<670)assert.ok(helper.y>=primary.y+primary.height,JSON.stringify({width,primary,helper}));
  else assert.ok(helper.x>=primary.x+primary.width,JSON.stringify({width,primary,helper}));
  assert.equal(await taskArea.getByRole('button',{name:'读取任务与提醒'}).count(),0);
  if(empty){
   await taskArea.getByText('暂无观察任务',{exact:true}).waitFor();
   if(process.env.NANFENG_TASK_QA_CAPTURE)await page.screenshot({path:process.env.NANFENG_TASK_QA_CAPTURE+'-tracking.png'});
   await taskArea.getByRole('button',{name:'新建任务',exact:true}).click();
   await taskArea.getByRole('heading',{name:'新建观察任务'}).waitFor();
   await taskArea.getByRole('button',{name:'收起表单',exact:true}).click();
  }else{
   const row=taskArea.getByRole('button',{name:/财报变化跟踪/});
   await row.click();
   await taskArea.getByRole('region',{name:'本地跟踪详情'}).waitFor();
   assert.equal(await market.isVisible(),false);
   await taskArea.getByRole('button',{name:'返回任务记录',exact:true}).click();
   assert.equal(await row.isVisible(),true);
  }
  await tabs.getByRole('button',{name:'AI任务记录',exact:true}).click();
  const records=page.getByRole('region',{name:'普通研究AI任务记录'});
  await records.getByRole('heading',{name:'任务历史'}).waitFor();
  assert.equal(await records.getByRole('button',{name:'读取任务记录',exact:true}).count(),0);
  if(empty){
   await records.getByText('暂无 AI 任务记录',{exact:true}).waitFor();
   if(process.env.NANFENG_TASK_QA_CAPTURE)await page.screenshot({path:process.env.NANFENG_TASK_QA_CAPTURE+'-ai.png'});
  }
  else{
   const row=records.getByRole('button',{name:/合成任务/});
   await row.click();
   await records.getByRole('region',{name:'普通研究AI任务详情'}).waitFor();
   assert.equal(await records.getByRole('heading',{name:'任务历史'}).isVisible(),false);
   await records.getByRole('button',{name:'返回历史任务'}).click();
   await page.evaluate(()=>window.rejectRead=true);
   await records.getByRole('button',{name:'刷新 AI 任务记录'}).click();
   await records.getByRole('alert').waitFor();
   assert.equal(await row.isVisible(),true);
  }
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  assert.deepEqual(errors,[]);
  assert.equal(await page.evaluate(()=>window.calls.some(action=>['enable','disable','watch_prepare','watch_confirm','ai_create'].includes(action))),false);
  results.push({width,empty,marketSecondary:true,automaticReads:true,noOverflow:true});
  await page.close();
 }
 const result=JSON.stringify(results,null,2)+'\n';
 if(process.env.NANFENG_TASK_REPORT)writeFileSync(process.env.NANFENG_TASK_REPORT,result);
 console.log(result);
}finally{await browser?.close();await server.close();}
