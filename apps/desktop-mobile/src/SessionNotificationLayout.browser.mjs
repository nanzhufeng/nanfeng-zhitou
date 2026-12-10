import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url),{chromium}=require('playwright');
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {Identity} from '/src/Identity.tsx';import '/src/styles.css';import '/src/compact-navigation.css';const guest=new URLSearchParams(location.search).has('guest');const owner='1'.repeat(32),profile={authority:'fixture',user_id:owner,username:'连接布局核对',email:'broker@local.invalid',device_id:'broker-fixture',verified_ms:1000,expires_ms:Date.now()+60000};let references=[],revision=0,watchEnabled=true;window.calls=[];window.financeOps=[];const finance={unlocked:true,readonly:false,location:'fixture-only-vault',accounts:[],securities:[],files:[],receipt:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[]};const result=()=>({mode:guest?'guest':'online',profile:guest?null:profile,profiles:[],preferences:guest?null:{revision:4,feature_review:{funds:'adjust_entry'},hide_financial_data:false,report_currency:null,ai_execution_enabled:false},devices:[],access_id:guest?'':'broker-grant',finance:null,sample:null,message:'',error:null});const bridge={isAvailable:()=>true,invoke:async(command,args)=>{if(command==='build_capabilities')return {identity:true,foundationProbe:false};if(command==='identity_service_status')return 'ready';if(command==='identity_broker_credentials'){if(guest||args.key!=='fixture-'+owner||args.accessId!=='broker-grant')throw Error('credential scope mismatch');const c=args.command;window.calls.push({action:c.action,reference:c.reference,hasSecret:typeof c.secret==='string'});if(c.action==='set'){if(c.secret!=='SYNTHETIC_UI_TOKEN_NOT_REAL'||c.confirmed!==true)throw Error('synthetic payload mismatch');references=[{reference:c.reference,state:'stored'}];revision++;}if(c.action==='delete'){if(c.confirmed!==true||references[0]?.reference.id!==c.reference.id)throw Error('delete scope mismatch');references=[{reference:c.reference,state:'deleted'}];revision++;}return {revision,references:structuredClone(references),configured:c.reference?references.find(r=>r.reference.id===c.reference.id)?.state==='stored':null};}if(command==='identity_action'){const r=args.request;if(r.action==='boot')return result();if(r.action==='configuration_backup')return result();if(r.action==='finance'){const action=r.operation.action;window.financeOps.push(action);if(action==='watch_scheduler_stop_all')watchEnabled=false;const foreign=window.foreignNext===true&&action==='watch_scheduler_state';if(foreign)window.foreignNext=false;const watch_scheduler={owner:foreign?'foreign-owner':owner,session_only:true,poll_ms:5000,maximum_jobs:32,last_poll_ms:Date.now(),jobs:{['a'.repeat(32)]:{enabled:watchEnabled,authorized_ms:Date.now()-60000,checked_ms:Date.now(),error:null},['b'.repeat(32)]:{enabled:false,authorized_ms:Date.now()-60000,checked_ms:Date.now(),error:'source unavailable'}},notifications:{enabled:false,session_only:true,authorized_ms:0,permission:'allowed',error:null,deliveries:[],maximum_deliveries:32,content:'generic_only'}};return {...result(),finance:{...finance,watch_scheduler}};}throw Error('unexpected action '+r.action);}throw Error('unexpected command '+command);}};createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));`;
const plugin={name:'session-notification-layout',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/session-notification-layout'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@broker-connection-layout.js"></script>'));});},resolveId(id){if(id==='/@broker-connection-layout.js')return '\0broker-connection-layout.js'},load(id){if(id==='\0broker-connection-layout.js')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME});
 for(const [screen,width,height,guest,skin] of [['outer',413,947,false,'classic'],['inner',814,898,false,'dark'],['narrow',320,760,true,'classic']]){
  const page=await browser.newPage({viewport:{width,height},reducedMotion:'reduce'}),errors=[];
  page.setDefaultTimeout(9000);page.on('pageerror',e=>errors.push(e.message));
  if(skin==='dark')await page.addInitScript(()=>localStorage.setItem('nanfeng.display.v1',JSON.stringify({theme:'orange',density:'comfortable',up:'red',skin:'dark'})));
  await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/session-notification-layout${guest?'?guest':''}`);
  await page.getByRole('button',{name:'资产',exact:true}).click();
  await page.getByRole('button',{name:'打开个人中心',exact:true}).click();
  await page.getByRole('button',{name:'设置',exact:true}).click();
  const visit=()=>page.getByRole('button',{name:'通知与后台',exact:true}).click();
  const back=()=>page.getByRole('button',{name:'返回设置',exact:true}).click();
  await visit();
  const root=page.locator('.settings-notification-page');
  await root.waitFor();
  if(guest){
   assert.match(await root.innerText(),/登录后可管理/);
   assert.equal(await root.getByRole('button').count(),0);
   assert.equal(await page.evaluate(()=>window.financeOps.length),0);
  }else{
   const notify=root.getByRole('region',{name:'本次会话Windows通知',exact:true});
   const scheduler=root.locator('.session-scheduler-settings');
   const permit=notify.locator('.notification-permission-row dd');
   await notify.waitFor();
   assert.equal(await root.locator('.settings-notification-fallback').isVisible(),false);
   assert.equal(await root.evaluate(element=>getComputedStyle(element).borderTopWidth),'0px');
   assert.equal(await permit.textContent(),'尚未读取');
   assert.equal(await scheduler.getAttribute('open'),null);
   assert.equal(await notify.getByRole('checkbox').count(),0);
   assert.equal(await page.evaluate(()=>window.financeOps.some(action=>action.startsWith('watch_scheduler'))),false);
   if(screen==='outer'&&process.env.NANFENG_SETTINGS_EVIDENCE)await page.screenshot({path:process.env.NANFENG_SETTINGS_EVIDENCE+'/notifications.png'});

   await notify.getByRole('button',{name:'读取通知状态',exact:true}).click();
   await page.waitForFunction(()=>document.querySelector('.notification-permission-row dd')?.textContent==='已允许');
   const topic=notify.getByRole('checkbox',{name:'包含会议到期待办通知',exact:true});
   await topic.check();await topic.evaluate(element=>{element.dataset.originalNode='same'});
   await back();await visit();
   assert.equal(await topic.isChecked(),true);
   assert.equal(await topic.getAttribute('data-original-node'),'same');
   assert.equal(await scheduler.getAttribute('open'),null);

   await scheduler.locator(':scope > summary').click();
   await scheduler.getByRole('button',{name:'读取观察状态',exact:true}).click();
   await scheduler.getByRole('status').filter({hasText:'已授权自动跟踪 1 项'}).waitFor();
   await scheduler.getByRole('button',{name:'停止全部跟踪',exact:true}).click();
   await scheduler.getByRole('status').filter({hasText:'已授权自动跟踪 0 项'}).waitFor();
   assert.equal(await permit.textContent(),'尚未读取');
   await page.evaluate(()=>window.foreignNext=true);
   await notify.getByRole('button',{name:'读取通知状态',exact:true}).click();
   await notify.getByRole('alert').filter({hasText:'本机通知回执身份或字段无法核实'}).waitFor();
   assert.equal(await permit.textContent(),'尚未读取');
   assert.equal(await notify.getByRole('button',{name:'启用本次会话Windows通知'}).count(),0);
   assert.equal(await page.evaluate(()=>window.financeOps.filter(action=>action==='watch_scheduler_stop_all').length),1);
   assert.equal(await page.evaluate(()=>window.financeOps.includes('watch_notification_control')),false);
  }
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  assert.deepEqual(errors,[]);receipts.push({screen,width,height,guest,skin});await page.close();
 }
 if(process.env.NANFENG_SETTINGS_EVIDENCE)writeFileSync(process.env.NANFENG_SETTINGS_EVIDENCE+'/notifications-browser.json',JSON.stringify(receipts,null,2));
 console.log('PASS notification cards, no automatic reads, retained consent, stop and foreign receipt rejection');
}finally{await browser?.close();await server.close();}
