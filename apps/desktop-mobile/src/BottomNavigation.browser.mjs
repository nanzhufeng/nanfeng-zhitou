import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync,readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??(process.platform==='darwin'?'/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json':'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')),{chromium}=require('playwright');
const archivedResearch=JSON.parse(readFileSync(new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8'));
const output=process.env.NANFENG_QA_OUTPUT??'../../.runtime/bottom-navigation';
mkdirSync(output,{recursive:true});
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser,lastPage;const receipts=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??(process.platform==='darwin'?'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome':'C:/Program Files/Google/Chrome/Application/chrome.exe')});
for(const [width,height] of [[413,896],[814,839]]){
 const page=await browser.newPage({viewport:{width,height}}),errors=[];lastPage=page;page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
 await page.addInitScript(security=>localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify({version:1,revision:1,entries:[{...security,changed_ms:1}]})),archivedResearch.security);
 await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
 const nav=page.getByRole('navigation',{name:'常用功能导航'}),main=page.locator('.investment-main');
 const state=async visible=>{await page.waitForFunction(v=>document.querySelector('.investment-workspace')?.dataset.bottomNavigation===(v?'visible':'hidden'),visible);assert.equal(await nav.isVisible(),visible);if(!visible)assert.equal(await main.evaluate(e=>getComputedStyle(e).paddingBottom),'0px');};
 const headings=[];
 const heading=async title=>{const h=page.getByRole('heading',{name:title,exact:true});await h.waitFor();const geometry=await h.evaluate(e=>{const r=e.getBoundingClientRect(),p=e.parentElement.getBoundingClientRect();return {title:e.textContent,offset:Math.abs(r.x+r.width/2-(p.x+p.width/2)),left:r.left,right:r.right}});assert.ok(geometry.offset<1,title+' centered in its header');assert.ok(geometry.left>=0&&geometry.right<=width,title+' fits viewport');assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);headings.push(geometry);};
 for(const [name,route] of [['首页','overview'],['市场','market'],['自选','watchlist'],['研究','research'],['资产','portfolio']]){
  await nav.getByRole('button',{name,exact:true}).click();await state(true);
  await page.getByRole('button',{name:'打开提醒中心',exact:true}).click();await state(false);await heading('提醒中心');
  await page.getByRole('button',{name:'返回来源页面',exact:true}).click();await state(true);
  assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),route,'reminder returns to its actual origin');
  assert.equal(await nav.getByRole('button',{name,exact:true}).getAttribute('aria-current'),'page');
 }
 await nav.getByRole('button',{name:'市场',exact:true}).click();
 await page.getByRole('navigation',{name:'市场分类',exact:true}).getByRole('button',{name:'事件',exact:true}).click();
 await nav.getByRole('button',{name:'首页',exact:true}).click();await nav.getByRole('button',{name:'市场',exact:true}).click();
 assert.equal(await page.getByRole('navigation',{name:'市场分类',exact:true}).getByRole('button',{name:'波动环境',exact:true}).getAttribute('aria-pressed'),'true');
 const box=await nav.boundingBox();assert.ok(Math.abs(height-box.y-box.height-4)<1,'navigation is four CSS pixels above the safe area');
 const safeAreaStyle=await page.addStyleTag({content:readFileSync('src/bottom-navigation-depth.css','utf8').replaceAll('env(safe-area-inset-bottom, 0px)','24px')});
 await page.waitForTimeout(100);
 const webBox=await nav.boundingBox();assert.ok(Math.abs(height-webBox.y-webBox.height-28)<1,'web reserves its system safe area');
 await page.locator('.investment-workspace').evaluate(e=>e.dataset.viewportInsets='native');
 const nativeBox=await nav.boundingBox();assert.ok(Math.abs(height-nativeBox.y-nativeBox.height-4)<1,'native viewport must not reserve system insets twice');
 await safeAreaStyle.evaluate(e=>e.remove());
 await page.locator('.investment-workspace').evaluate(e=>delete e.dataset.viewportInsets);
 await nav.getByRole('button',{name:'自选',exact:true}).click();await page.locator('.watchlist-quote-row').first().click();await page.locator('.security-overview').waitFor();await state(false);
 await page.getByRole('button',{name:'返回自选列表',exact:true}).click();await state(true);
 await page.getByRole('button',{name:'管理',exact:true}).click();await page.getByRole('region',{name:'自选管理',exact:true}).waitFor();await state(false);
 await page.getByRole('button',{name:'完成',exact:true}).click();await state(true);
 await page.locator('.mobile-search-toggle').click();await page.getByRole('searchbox',{name:'搜索证券名称或代码'}).waitFor();await state(false);
 await page.getByRole('button',{name:'返回自选',exact:true}).click();await state(true);
 await nav.getByRole('button',{name:'市场',exact:true}).click();await state(true);
 await nav.getByRole('button',{name:'研究',exact:true}).click();
 for(const [name,route] of [['估值','valuation'],['机会观察','opportunities'],['日志与会议','journal'],['公司研究','research']]){
  await page.getByRole('navigation',{name:'研究分类',exact:true}).getByRole('button',{name,exact:true}).click();await state(true);
  assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),route);
  assert.equal(await nav.getByRole('button',{name:'研究',exact:true}).getAttribute('aria-current'),'page');
 }
 const ordinary=page.getByRole('region',{name:'普通本地研究',exact:true});
 await ordinary.getByRole('button',{name:'重新读取研究目录',exact:true}).waitFor();
 await page.evaluate(async()=>{await document.fonts.ready;await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))});
 await page.screenshot({path:output+'/research-retry-'+width+'.png',animations:'disabled'});
 const retryStyle=await ordinary.getByRole('button',{name:'重新读取研究目录',exact:true}).evaluate(e=>{const s=getComputedStyle(e);return {text:e.textContent,color:s.color,background:s.backgroundColor,textFill:s.webkitTextFillColor,font:s.fontSize,border:s.border,opacity:s.opacity}});assert.notEqual(retryStyle.textFill,'rgb(255, 255, 255)','retry text remains readable on the default light surface');
 await page.evaluate(actual=>{window.isTauri=true;window.catalogRetryCalls=[];window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  const action=args?.request?.operation?.action;window.catalogRetryCalls.push({command,action});
  if(command==='ordinary_research_action'&&action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[actual.security]};
  if(command==='ordinary_security_overview')return actual.reopened;
  throw Error('Isolated navigation recovery does not provide '+command+':'+action);
 }};},archivedResearch);
 await ordinary.getByRole('button',{name:'重新读取研究目录',exact:true}).click();
 await ordinary.locator('.research-index-row').waitFor();
 assert.equal(await ordinary.getByRole('button',{name:'重新读取研究目录',exact:true}).count(),0);
 assert.equal(await page.getByRole('navigation',{name:'研究分类',exact:true}).count(),1);
 const retryCalls=await page.evaluate(()=>window.catalogRetryCalls);
 assert.ok(retryCalls.filter(call=>call.command==='ordinary_research_action').every(call=>call.action==='accounts'),'retry reads only the ordinary catalog');
 await page.evaluate(()=>{delete window.__TAURI_INTERNALS__;delete window.isTauri;});
 await nav.getByRole('button',{name:'资产',exact:true}).click();await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await state(false);await heading('个人中心');
 await page.getByRole('button',{name:'设置',exact:true}).click();await heading('设置');await state(false);
 const settings=['账号与安全','外观与显示','通知与后台','数据与备份','AI与服务','关于与功能审阅'];
 for(const label of settings){await page.getByRole('button',{name:label,exact:true}).click();await heading(label);await state(false);await page.getByRole('button',{name:'返回设置',exact:true}).click();await heading('设置');}
 await page.getByRole('button',{name:'返回个人中心',exact:true}).click();await heading('个人中心');
 await page.getByRole('button',{name:'后台任务',exact:true}).click();await heading('后台任务');await state(false);
 await page.getByRole('button',{name:'返回来源页面',exact:true}).click();await heading('个人中心');
 await page.getByRole('button',{name:'返回上一页',exact:true}).click();await state(true);
 assert.equal(await nav.getByRole('button',{name:'资产',exact:true}).getAttribute('aria-current'),'page');
 assert.equal(await page.getByText('已加入本地自选。',{exact:true}).count(),0);assert.deepEqual(errors,[]);
 receipts.push({width,height,rootPages:5,reminderOrigins:5,researchSubpages:4,settingsGroups:settings.length,ordinaryCatalogRetry:true,retryStyle,retryCalls,personalAndTasksReturn:true,headingGeometry:headings,stockDetail:true,management:true,search:true,returnRestoresNavigation:true,detailBottomPadding:0,bottomGap:height-box.y-box.height});await page.close();
}
mkdirSync(output,{recursive:true});writeFileSync(output+'/browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,receipts}));
}catch(error){mkdirSync(output,{recursive:true});writeFileSync(output+'/failure.json',JSON.stringify({error:String(error),receipts,body:await lastPage?.locator('body').innerText().catch(()=>''),buttons:await lastPage?.getByRole('button').allTextContents().catch(()=>[])},null,2));throw error;}finally{await browser?.close();await server.close();}
