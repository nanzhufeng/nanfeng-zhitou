import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync,readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
for(const [width,height] of [[413,896],[814,839]]){
 const page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
 await page.addInitScript(()=>localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify({version:1,revision:1,entries:[{id:'US:MSFT:USD:stock',symbol:'MSFT',name:'微软',venue:'US',currency:'USD',kind:'stock',changed_ms:1}]})));
 await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
 const nav=page.getByRole('navigation',{name:'常用功能导航'}),main=page.locator('.investment-main');
 const state=async visible=>{await page.waitForFunction(v=>document.querySelector('.investment-workspace')?.dataset.bottomNavigation===(v?'visible':'hidden'),visible);assert.equal(await nav.isVisible(),visible);if(!visible)assert.equal(await main.evaluate(e=>getComputedStyle(e).paddingBottom),'0px');};
 for(const name of ['首页','市场','自选','研究','资产']){await nav.getByRole('button',{name,exact:true}).click();await state(true);}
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
 assert.equal(await page.getByText('已加入本地自选。',{exact:true}).count(),0);assert.deepEqual(errors,[]);
 receipts.push({width,height,rootPages:5,stockDetail:true,management:true,search:true,returnRestoresNavigation:true,detailBottomPadding:0,bottomGap:height-box.y-box.height});await page.close();
}
mkdirSync('../../.runtime/bottom-navigation',{recursive:true});writeFileSync('../../.runtime/bottom-navigation/browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,receipts}));
}finally{await browser?.close();await server.close();}
