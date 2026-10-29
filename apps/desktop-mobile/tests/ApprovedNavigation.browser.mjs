import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';

const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const root=process.cwd().replaceAll('\\','/'), output=resolve('../../.runtime/ui-implementation-20261014');
await mkdir(output,{recursive:true});
const entry=`import '/src/styles.css';import '/src/compact-navigation.css';import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace';
createRoot(document.getElementById('root')).render(<InvestmentWorkspace guest profile={{username:'guest',email:'guest@local.invalid',device_id:'browser',verified_ms:0}} busy={false} devices={[]} sample='' sampleEnabled={false} onCheck={()=>{}} onDevices={()=>{}} onLogout={()=>{}} onRevoke={()=>{}} onSampleChange={()=>{}} onSaveSample={()=>{}}/>);`;
const server=await createServer({root,logLevel:'error',server:{host:'127.0.0.1',port:0},plugins:[{name:'approved-navigation',configureServer(server){server.middlewares.use(async(req,res,next)=>{
 if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(await server.transformIndexHtml('/',`<html><head><title>南枫智投界面检查</title><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/qa-entry.tsx"></script></body></html>`));return;}
 if(req.url==='/favicon.ico'){res.writeHead(204);res.end();return;}next();});},resolveId(id){if(id==='/qa-entry.tsx')return root+'/__qa_entry.tsx';},load(id){if(id===root+'/__qa_entry.tsx')return entry;}}]});
let browser;const errors=[],checks=[];
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 for(const width of [412,842]){
  const page=await browser.newPage({viewport:{width,height:915}});page.setDefaultTimeout(7000);
  page.on('pageerror',e=>errors.push(e.message));
  await page.goto(server.resolvedUrls.local[0]);await page.locator('.mobile-home').waitFor();
  const bottom=await page.locator('.mobile-bottom-nav').evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,right:r.right,bottom:r.bottom,radius:parseFloat(getComputedStyle(e).borderRadius)}});
  assert.ok(bottom.x>0&&bottom.right<width&&bottom.bottom<915&&bottom.radius>=32,'five-item navigation must float inside one rounded surface');
  const selectedNav=page.locator('.mobile-bottom-nav button[aria-current="page"]');
  assert.equal(await selectedNav.evaluate(e=>getComputedStyle(e).webkitTapHighlightColor),'rgba(0, 0, 0, 0)','WebView tap tint must not paint a rectangular overlay');
  const selectedBounds=await selectedNav.boundingBox();
  await page.mouse.move(selectedBounds.x+selectedBounds.width/2,selectedBounds.y+selectedBounds.height/2);
  await page.mouse.down();
  const pressed=await selectedNav.evaluate(e=>{const s=getComputedStyle(e);return {radius:s.borderRadius,shadow:s.boxShadow}});
  assert.equal(pressed.radius,'999px');assert.match(pressed.shadow,/inset/,'pressed feedback must follow the control border radius');
  await page.screenshot({path:resolve(output,`control-pressed-${width}.png`)});
  await page.mouse.up();
  await page.keyboard.press('Tab');await selectedNav.focus();
  const focus=await selectedNav.evaluate(e=>{const s=getComputedStyle(e);return {visible:e.matches(':focus-visible'),outline:s.outlineStyle,shadow:s.boxShadow,radius:s.borderRadius}});
  assert.equal(focus.visible,true);assert.equal(focus.outline,'none');assert.match(focus.shadow,/inset/);assert.equal(focus.radius,'999px');
  await page.locator('.mobile-avatar').click();
  await page.getByRole('heading',{name:'个人中心',exact:true}).waitFor();
  assert.equal(await page.locator('.personal-center-page').evaluate(e=>e.getBoundingClientRect().top),0);
  await page.getByRole('button',{name:'全部功能',exact:true}).click();
  const all=page.getByRole('region',{name:'全部功能',exact:true});
  assert.equal(await all.getByRole('button',{name:'组合',exact:true}).count(),0);
  assert.equal(await all.locator('.all-functions-grid button').count(),7);
  await page.screenshot({path:resolve(output,`functions-${width}.png`)});
  await page.getByRole('button',{name:'返回个人中心',exact:true}).click();
  await page.screenshot({path:resolve(output,`personal-${width}.png`)});
  await page.getByRole('button',{name:'返回上一页',exact:true}).click();
  await page.getByRole('navigation',{name:'常用功能导航'}).getByRole('button',{name:'研究',exact:true}).click();
  const tabs=page.getByRole('navigation',{name:'研究分类',exact:true});
  await tabs.getByRole('button',{name:'估值',exact:true}).click();
  await page.getByRole('region',{name:'普通本地估值',exact:true}).waitFor();
  assert.equal(await page.locator('.mobile-bottom-nav button[aria-current="page"]').textContent(),'研究');
  await page.screenshot({path:resolve(output,`valuation-${width}.png`)});
  await tabs.getByRole('button',{name:'机会观察',exact:true}).click();
  assert.equal(await page.locator('.mobile-bottom-nav button[aria-current="page"]').textContent(),'研究');
  await page.locator('.mobile-avatar').click();await page.getByRole('button',{name:'全部功能',exact:true}).click();
  await page.getByRole('region',{name:'全部功能',exact:true}).getByRole('button',{name:'基金中心',exact:true}).click();
  await page.getByRole('navigation',{name:'资产来源',exact:true}).getByRole('button',{name:'基金',exact:true}).waitFor();
  assert.equal(await page.locator('.mobile-bottom-nav button[aria-current="page"]').textContent(),'资产');
  await page.locator('.fund-asset-workspace').getByRole('button',{name:'资产变动',exact:true}).click();
  await page.getByRole('heading',{name:'登录与账号管理',exact:true,level:1}).waitFor();
  await page.getByRole('button',{name:'返回设置',exact:true}).click();
  await page.getByRole('button',{name:'返回资产',exact:true}).click();
  await page.locator('.fund-asset-workspace').waitFor();
  await page.getByRole('button',{name:'返回个人中心',exact:true}).click();
  await page.getByRole('heading',{name:'全部功能',exact:true}).waitFor();
  await page.getByRole('button',{name:'返回个人中心',exact:true}).click();
  for(const [name,heading] of [['后台任务','后台任务'],['功能审阅','功能审阅'],['关于南枫智投','关于']]){
   await page.getByRole('region',{name:'个人中心',exact:true}).getByRole('button',{name,exact:true}).click();
   await page.getByRole('heading',{name:heading,exact:true}).waitFor();
   await page.getByRole('button',{name:'返回个人中心',exact:true}).click();
  }
  await page.getByRole('region',{name:'个人中心',exact:true}).getByRole('button',{name:'设置',exact:true}).click();
  await page.getByRole('heading',{name:'设置',exact:true}).waitFor();
  assert.equal(await page.locator('.settings-index-group').filter({visible:true}).count(),3);
  assert.equal(await page.locator('.settings-index > section > button').count(),8);
  await page.screenshot({path:resolve(output,`settings-${width}.png`)});
  for(const name of ['账号与安全','外观与行情','通知设置','数据与同步','指标监测','数据与备份','AI服务与模型','隐私与授权']){
   await page.locator('.settings-index').getByRole('button',{name,exact:true}).click();
   await page.getByRole('heading',{name,exact:true,level:1}).waitFor();
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,`settings overflow: ${name}`);
   if(name==='账号与安全'){
    await page.screenshot({path:resolve(output,`account-security-${width}.png`)});
    await page.getByRole('button',{name:'登录设备',exact:true}).click();
    await page.getByText('访客模式没有账号会话。登录后可查看当前账号的设备并撤销会话。',{exact:true}).waitFor();
    await page.getByRole('button',{name:'返回设置',exact:true}).click();
    continue;
   }
   if(name==='外观与行情'){
    await page.getByRole('button',{name:'绿色',exact:true}).click();
    assert.equal(await page.locator('.investment-workspace').evaluate(e=>e.style.getPropertyValue('--ui-accent')),'#00786b');
    assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1')).theme),'green');
    await page.getByRole('button',{name:'恢复默认外观',exact:true}).click();
   }
   await page.getByRole('button',{name:'返回设置',exact:true}).click();
  }
  await page.getByRole('button',{name:'返回个人中心',exact:true}).click();
  await page.getByRole('button',{name:'返回上一页',exact:true}).click();
  await page.getByRole('navigation',{name:'常用功能导航'}).getByRole('button',{name:'资产',exact:true}).click();
  for(const [name,section] of [['收益分析','收益情况'],['配置分析','资产情况'],['风险分析','风险分析']]){
   await page.locator('.asset-more-actions > summary').click();
   await page.getByRole('navigation',{name:'资产更多',exact:true}).getByRole('button',{name,exact:true}).click();
   const categories=page.getByRole('navigation',{name:'资产分析分类'});
   assert.equal(await categories.getByRole('button',{name:section,exact:true}).getAttribute('aria-pressed'),'true');
   await page.getByRole('region',{name:section,exact:true}).waitFor();
   await page.getByRole('button',{name:'返回资产',exact:true}).click();
  }
  const overflow=await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth);
  assert.equal(overflow,false);checks.push({width,navigation:true,overflow});await page.close();
 }
 assert.deepEqual(errors,[]);
 await writeFile(resolve(output,'navigation-receipt.json'),JSON.stringify({ok:true,checks,errors,scope:'Production guest components; isolated browser storage; Browser plugin not available; no device or private finance verification'},null,2));
 console.log(JSON.stringify({ok:true,checks,errors}));
}finally{await browser?.close();await server.close();}
