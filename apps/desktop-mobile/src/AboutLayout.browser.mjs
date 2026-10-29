import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await page.getByRole('button',{name:'关于南枫智投',exact:true}).click();const about=page.getByRole('region',{name:'关于南枫智投',exact:true});await about.waitFor();
  const heading=about.locator(':scope > .workspace-page-heading');assert.equal(await heading.count(),1,'About must share the secondary page heading');assert.equal(await page.getByRole('button',{name:'返回个人中心',exact:true}).count(),1,'one return control must own the route');assert.equal(await about.getByRole('button',{name:'返回设置',exact:true}).count(),0,'a personal entry must not claim it returns to settings');
  assert.equal(await page.locator('.mobile-bottom-nav').isVisible(),false);assert.equal(await page.locator('.investment-topbar').isVisible(),false);assert.equal(await page.locator('h1:visible').count(),1);const box=await heading.boundingBox();assert.equal(box.height,72);
  await about.getByText('诊断预览',{exact:true}).click();const text=about.getByRole('textbox',{name:'可复制的诊断文本',exact:true});await text.waitFor();assert.equal(await text.getAttribute('readonly'),'');assert.match(await text.inputValue(),/版本|app_version|App Version/);await about.getByText('诊断预览',{exact:true}).click();
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);await page.screenshot({path:`../../.runtime/ui-implementation-20261014/about-shared-${screen}.png`});await page.getByRole('button',{name:'返回个人中心',exact:true}).click();await page.getByRole('region',{name:'个人中心',exact:true}).waitFor();assert.deepEqual(errors,[]);receipts.push({screen,heading:box,returnTarget:'personal',diagnosticReadOnly:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/about-shared-browser.json',JSON.stringify(receipts,null,2));console.log('PASS two-screen About shared heading, private-data-free diagnostic disclosure and actual personal return');
}finally{await browser?.close();await server.close();}
