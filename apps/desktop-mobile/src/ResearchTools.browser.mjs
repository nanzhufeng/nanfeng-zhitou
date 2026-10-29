import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const out='../../.runtime/research-tools';mkdirSync(out,{recursive:true});
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
for(const width of [360,393,430,700,814,1000,1183]){
 const height=width===1183?1306:width===430?932:896,page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
 await page.addInitScript(()=>{window.openedTools=[];window.open=(...args)=>{window.openedTools.push(args);return null;}});
 await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
 const cards=page.locator('.research-tool-card'),filters=page.getByRole('navigation',{name:'研究工具分类'}),nav=page.locator('.mobile-bottom-nav');await cards.last().waitFor();
 assert.equal(await cards.count(),6);assert.equal(await nav.isVisible(),true);assert.equal(await cards.first().evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(255, 255, 255)');assert.equal(await filters.locator('[aria-pressed=true]').evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(41, 66, 83)');
 const geometry=await page.evaluate(()=>{const grid=document.querySelector('.research-tool-grid'),rows=[...grid.children],body=document.querySelector('.investment-main');return {columns:getComputedStyle(grid).gridTemplateColumns.split(' ').length,overflow:document.documentElement.scrollWidth>innerWidth,background:getComputedStyle(body).backgroundColor,cards:rows.map(e=>({height:e.offsetHeight,width:e.offsetWidth,overflow:e.scrollWidth>e.clientWidth+1})),filterOverflow:document.querySelector('.research-tool-filters').scrollWidth>document.querySelector('.research-tool-filters').clientWidth+1}});
 assert.equal(await cards.evaluateAll(rows=>rows.every(e=>e.querySelectorAll('.research-tool-tags>span').length===2)),true);
 assert.equal(await page.locator('.research-tool-purpose').evaluateAll(rows=>rows.every(e=>e.scrollWidth<=e.clientWidth+1&&e.offsetHeight<=parseFloat(getComputedStyle(e).lineHeight)+1)),true,'all descriptions fit on one line');
 assert.equal(await page.locator('.home-market-values>div').evaluateAll(rows=>rows.every(e=>{const r=e.getBoundingClientRect();return r.x>=0&&r.right<=innerWidth})),true,'all market cards fully visible');
 assert.equal(await filters.locator('[aria-pressed=true]').evaluate(e=>getComputedStyle(e).borderRadius),'999px');
 assert.equal(geometry.columns,width>=800?3:width>=621?2:1);assert.equal(geometry.overflow,false);assert.equal(geometry.background,'rgb(250, 251, 252)');assert.equal(geometry.filterOverflow,false);assert.ok(geometry.cards.every(c=>!c.overflow));
 for(const [label,count] of [['市场与估值',2],['企业与机构',3],['策略回测',1],['全部',6]]){await filters.getByRole('button',{name:new RegExp('^'+label)}).click();assert.equal(await cards.count(),count);assert.equal(await filters.getByRole('button',{name:new RegExp('^'+label)}).getAttribute('aria-pressed'),'true');}
 for(let i=0;i<6;i++)await cards.nth(i).click();const opened=await page.evaluate(()=>window.openedTools);assert.equal(opened.length,6);assert.ok(opened.every(a=>a[1]==='_blank'&&a[2]==='noopener,noreferrer'));
 assert.deepEqual(opened.map(a=>a[0]),['https://multi-asset-comparison.pages.dev/','https://tech-analysis.pages.dev/','https://earnings-image.pages.dev/','https://dca-lab1.pages.dev/web/','https://us-valuation-monitor.pages.dev/apps/web/','https://13f-632.pages.dev/']);
 await filters.getByRole('button',{name:'企业与机构',exact:true}).click();await nav.getByRole('button',{name:'市场',exact:true}).click();await nav.getByRole('button',{name:'首页',exact:true}).click();assert.equal(await cards.count(),3);
 await page.setViewportSize({width:width<=620?814:430,height});assert.equal(await cards.count(),3);await page.setViewportSize({width,height});await filters.getByRole('button',{name:/^全部/}).click();
 await cards.first().focus();await page.keyboard.press('Enter');assert.equal(await cards.first().evaluate(e=>getComputedStyle(e).outlineWidth),'0px');assert.equal(await page.evaluate(()=>window.openedTools.length),7);
 if([430,814].includes(width)){await page.locator('[data-tool-kind=earnings]').scrollIntoViewIfNeeded();await page.mouse.move(0,0);await page.locator('[data-tool-kind=earnings]').screenshot({path:`${out}/sankey-card-${width}.png`});}
 await page.locator('.investment-main').evaluate(e=>e.scrollTop=e.scrollHeight);const last=await page.locator('.home-todo-reminders').boundingBox(),navRect=await nav.boundingBox();assert.ok(last.y+last.height<=navRect.y+1,JSON.stringify({width,last,navRect,scroll:await page.locator('.investment-main').evaluate(e=>({top:e.scrollTop,height:e.clientHeight,total:e.scrollHeight,padding:getComputedStyle(e).paddingBottom}))}));
 await page.locator('.home-market-overview h2').click();await page.locator('.investment-main').evaluate(e=>e.scrollTop=0);
 if([430,814,1183].includes(width))await page.screenshot({path:`${out}/home-${width}.png`});
 assert.equal(await page.getByText(/功能示意|看图识工具|UI 设计演示|参考原截图/).count(),0);assert.deepEqual(errors,[]);receipts.push({width,geometry,filters:true,registeredLinks:6,keyboard:true,rotationAndRouteState:true,bottomContentClear:true});await page.close();
}
writeFileSync(`${out}/browser.json`,JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,failed:0}));
}finally{await browser?.close();await server.close();}
