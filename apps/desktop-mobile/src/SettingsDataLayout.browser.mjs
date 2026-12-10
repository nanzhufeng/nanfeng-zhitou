import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url),{chromium}=require('playwright');
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {Identity} from '/src/Identity.tsx';import '/src/styles.css';import '/src/compact-navigation.css';let preferences={revision:4,feature_review:{funds:'adjust_entry',research:'defer'},hide_financial_data:false,report_currency:null,ai_execution_enabled:false};const profile={authority:'fixture',user_id:'1'.repeat(32),username:'隔离设置',email:'settings@local.invalid',device_id:'settings-device',verified_ms:1000,expires_ms:Date.now()+60000};window.calls=[];window.preferences=preferences;const bridge={isAvailable:()=>true,invoke:async(command,args)=>{if(command==='build_capabilities')return {identity:true,foundationProbe:false};if(command==='identity_service_status')return 'ready';if(command!=='identity_action')throw Error('unexpected command '+command);const request=args.request;window.calls.push(request);let finance=null;if(request.action==='finance'){window.operations??=[];window.operations.push(request.operation);finance={unlocked:false,location:'',readonly:false,accounts:[],securities:[],files:[],recovery_workspaces:request.operation.action==='recovery_list'?[{id:'isolated-restored',location:'fixture-only/restored'}]:[],holding_reports:[],cash_reports:[]};}if(request.action==='configuration_backup')return {mode:'online',profile,profiles:[],preferences,devices:[],access_id:'preference-grant',finance:null,sample:null,message:'',error:null,configuration:{current:{version:1,authority:profile.authority,principal:profile.user_id,preferences,ai:{revision:0,services:[]}},current_pending_bindings:[],packages:[],unknown_exports:[],workspaces:[],active:null,pending:false,apply_pending:false}};if(request.action==='save_preferences'){if(request.expected_revision!==preferences.revision)throw Error('stale preference revision');preferences={revision:preferences.revision+1,feature_review:request.feature_review,report_currency:request.report_currency,ai_execution_enabled:request.ai_execution_enabled,hide_financial_data:request.hide_financial_data};window.preferences=preferences;}else if(!['boot','finance','configuration_backup'].includes(request.action))throw Error('unexpected identity action '+request.action);return {mode:'online',profile,profiles:[],preferences,devices:[],access_id:'preference-grant',finance,sample:null,message:'',error:null};}};createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));`;
const plugin={name:'settings-data-layout',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/settings-data-layout')return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@settings-data-layout.js"></script>'));});},resolveId(id){if(id==='/@settings-data-layout.js')return '\0settings-data-layout.js'},load(id){if(id==='\0settings-data-layout.js')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME});
 for(const [screen,width,height,skin] of [['outer',413,947,'classic'],['inner',814,898,'classic'],['narrow',320,760,'dark']]){
  const page=await browser.newPage({viewport:{width,height},reducedMotion:'reduce'}),errors=[];
  page.setDefaultTimeout(9000);page.on('pageerror',e=>errors.push(e.message));
  if(skin==='dark')await page.addInitScript(()=>localStorage.setItem('nanfeng.display.v1',JSON.stringify({theme:'orange',density:'comfortable',up:'red',skin:'dark'})));
  await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/settings-data-layout`);
  await page.getByRole('button',{name:'资产',exact:true}).click();
  await page.getByRole('button',{name:'打开个人中心',exact:true}).click();
  await page.getByRole('button',{name:'设置',exact:true}).click();
  const visit=()=>page.getByRole('button',{name:'数据与备份',exact:true}).click();
  const back=()=>page.getByRole('button',{name:'返回设置',exact:true}).click();
  await visit();
  const root=page.locator('#settings-data');
  const overview=root.locator('.settings-data-overview');
  const sources=overview.getByRole('region',{name:'来源与连接',exact:true});
  const backup=overview.getByRole('region',{name:'备份与恢复',exact:true});
  await backup.waitFor();
  const rows=backup.locator(':scope > details > summary');
  assert.deepEqual(await rows.locator('strong').allTextContents(),['普通资料','私人资产','应用配置']);
  assert.equal(await backup.locator(':scope > details[open]').count(),0);
  const heading=page.getByRole('heading',{name:'数据与备份',exact:true});
  const bar=page.locator('.workspace-page-heading:visible').first();
  const [titleBox,barBox]=await Promise.all([heading.boundingBox(),bar.boundingBox()]);
  assert.ok(Math.abs(titleBox.x+titleBox.width/2-(barBox.x+barBox.width/2))<=2);
  assert.equal(await sources.evaluate(element=>getComputedStyle(element).borderTopWidth),'0px');
  if(screen==='outer'&&process.env.NANFENG_SETTINGS_EVIDENCE){
   await page.mouse.move(1,1);await page.screenshot({path:process.env.NANFENG_SETTINGS_EVIDENCE+'/data.png'});
  }

  await rows.filter({hasText:'普通资料'}).click();
  await backup.getByRole('region',{name:'普通资料备份与恢复',exact:true}).waitFor();
  await rows.filter({hasText:'普通资料'}).click();
  await rows.filter({hasText:'应用配置'}).click();
  await backup.getByRole('region',{name:'偏好与 AI 配置备份恢复',exact:true}).waitFor();
  await rows.filter({hasText:'应用配置'}).click();
  await rows.filter({hasText:'私人资产'}).click();
  const recovery=root.getByRole('region',{name:'从已有备份恢复并审阅',exact:true});
  await recovery.waitFor();
  const code=recovery.getByRole('textbox',{name:'单独保管的恢复码',exact:true});
  await code.fill('fixture-draft-only');await code.evaluate(element=>{element.dataset.originalNode='same'});
  await back();await visit();
  assert.equal(await code.inputValue(),'fixture-draft-only');
  assert.equal(await code.getAttribute('data-original-node'),'same');
  await recovery.getByRole('button',{name:'列出已恢复工作区',exact:true}).click();
  await recovery.getByRole('button',{name:'打开恢复工作区 isolated',exact:true}).waitFor();
  assert.equal(await page.evaluate(()=>window.operations.some(o=>o.action==='recovery_list')),true);

  const broker=sources.getByRole('button',{name:'盈透连接',exact:true});
  await broker.click();
  await page.getByRole('heading',{name:'盈透连接',exact:true}).waitFor();
  await page.getByRole('button',{name:'返回数据与备份',exact:true}).click();
  assert.equal(await broker.evaluate(element=>document.activeElement===element),true);
  assert.equal(await code.inputValue(),'fixture-draft-only');

  const archive=sources.getByRole('button',{name:'已归档来源',exact:true});
  await archive.click();await root.locator('.settings-source-detail').waitFor();
  await page.getByRole('button',{name:'返回数据与备份',exact:true}).click();
  assert.equal(await archive.evaluate(element=>document.activeElement===element),true);
  assert.equal(await code.inputValue(),'fixture-draft-only');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  assert.deepEqual(errors,[]);receipts.push({screen,width,height,skin});await page.close();
 }
 if(process.env.NANFENG_SETTINGS_EVIDENCE)writeFileSync(process.env.NANFENG_SETTINGS_EVIDENCE+'/data-browser.json',JSON.stringify(receipts,null,2));
 console.log('PASS data grouping, centered title, original recovery draft and broker return');
}finally{await browser?.close();await server.close();}
