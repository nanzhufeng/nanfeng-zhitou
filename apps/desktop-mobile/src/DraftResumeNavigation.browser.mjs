import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const plugin={name:'draft-resume-lifecycle',enforce:'pre',transform(code,id){if(!id.replaceAll('\\','/').endsWith('/design/layout-regression.tsx'))return;const marker='onSaveSample={noop}';if(!code.includes(marker))throw Error('Actual root fixture changed');return code.replace(marker,`onSaveSample={noop} windowLifecycle={{onCloseRequested:async callback=>{window.requestDraftClose=()=>{let prevented=false;callback({preventDefault(){prevented=true}});return prevented};return ()=>{delete window.requestDraftClose}},destroy:async()=>{window.destroyCalls=(window.destroyCalls??0)+1}}}`)}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[],out='../../.runtime/ui-implementation-20261014/';
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const context=await browser.newContext({viewport:{width,height},hasTouch:true}),page=await context.newPage(),errors=[];page.setDefaultTimeout(8000);page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  const nav=label=>page.locator(`.mobile-bottom-nav [aria-label="${label}"]`),selected=()=>page.locator('.mobile-bottom-nav [aria-current="page"]').getAttribute('aria-label');
  await nav('自选').tap();await page.locator('.watchlist-toolbar-actions > button:first-child').tap();const input=page.locator('input[aria-label="自选证券名称"]');await input.fill('保留本次未保存的证券名称');await input.evaluate(e=>e.dataset.originalDraftNode='yes');
  const stored=await page.evaluate(()=>localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest'));
  await nav('首页').tap();const back=()=>page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}))),dialog=page.getByRole('dialog',{name:'退出南枫智投',exact:true});
  assert.equal(await back(),false);await dialog.waitFor();assert.ok((await dialog.textContent()).includes('自选添加输入'));
  assert.equal(await back(),false);await dialog.waitFor({state:'hidden'});assert.equal(await selected(),'首页');assert.equal(await input.inputValue(),'保留本次未保存的证券名称');
  assert.equal(await back(),false);await dialog.waitFor();await dialog.getByRole('button',{name:'继续编辑',exact:true}).tap();assert.equal(await selected(),'自选','Continue editing must restore the actual dirty workspace, not leave the user at Home');
  assert.equal(await input.inputValue(),'保留本次未保存的证券名称');assert.equal(await input.getAttribute('data-original-draft-node'),'yes');
  await nav('首页').tap();assert.equal(await page.evaluate(()=>window.requestDraftClose()),true);await dialog.waitFor();assert.equal(await dialog.locator('.workspace-confirm-content > p').first().evaluate(e=>getComputedStyle(e).color),'rgb(115, 115, 115)');
  if(screen!=='narrow')await page.screenshot({path:out+`draft-resume-confirm-${screen}.png`});
  await dialog.getByRole('button',{name:'继续编辑',exact:true}).tap();assert.equal(await selected(),'自选');assert.equal(await input.inputValue(),'保留本次未保存的证券名称');assert.equal(await input.getAttribute('data-original-draft-node'),'yes');
  await input.scrollIntoViewIfNeeded();if(screen!=='narrow')await page.screenshot({path:out+`draft-resume-restored-${screen}.png`});
  await nav('首页').tap();await page.locator('.mobile-avatar').tap();await page.locator('.personal-center-page').getByRole('button',{name:'设置',exact:true}).tap();await page.locator('[data-settings-entry="data"]').tap();
  await page.getByRole('button',{name:'处理未提交内容',exact:true}).tap();assert.equal(await selected(),'自选');assert.equal(await input.inputValue(),'保留本次未保存的证券名称');assert.equal(await input.getAttribute('data-original-draft-node'),'yes');
  assert.equal(await page.evaluate(()=>window.destroyCalls??0),0);assert.equal(await page.evaluate(()=>localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest')),stored,'No unsaved input may silently become a saved security');assert.deepEqual(errors,[]);assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  receipts.push({screen,backCancelRetainsInput:true,androidBackResume:'watchlist',windowCloseResume:'watchlist',sameInputNode:true,backupResume:'watchlist',formalWatchlistUnchanged:true,windowDestroyed:false});await context.close();
 }
 writeFileSync(out+'draft-resume-navigation-browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,closePaths:2,resumeEntries:3,viewports:3,writes:0}));
}finally{await browser?.close();await server.close()}
