import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const out='../../.runtime/google-avatar/';mkdirSync(out,{recursive:true});
const entry=`import React,{useState}from'react';import{createRoot}from'react-dom/client';import{WorkspaceTopbar}from'/src/WorkspaceTopbar';import{PersonalMenu}from'/src/PersonalMenu';import'/src/InvestmentWorkspace';function photo(color){const c=document.createElement('canvas');c.width=c.height=96;const x=c.getContext('2d');x.fillStyle=color;x.fillRect(0,0,96,96);return c.toDataURL('image/png')}window.photos=[photo('#4084c1'),photo('#35966d')];window.clicks=0;function App(){const [account,set]=useState({name:'测试甲',owner:'one',source:window.photos[0]});window.setAccount=set;return <main className="investment-workspace workspace-product" data-page="portfolio"><div className="investment-main"><WorkspaceTopbar label="资产" assetPage accountName={account.name} accountOwner={account.owner} accountAvatar={account.source} onPersonal={()=>window.clicks++}/><PersonalMenu page="personal" username={account.name} guest={!account.name} avatar={account.source} owner={account.owner} onPage={()=>{}} onClose={()=>{}} onNavigate={()=>window.clicks++}/></div></main>}createRoot(document.getElementById('root')).render(<App/>);`;
const plugin={name:'avatar-check',configureServer(s){s.middlewares.use('/google-avatar-check',(q,r)=>{r.setHeader('Content-Type','text/html');r.end('<meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/src/__avatar_check.tsx"></script>')})},resolveId(id){if(id==='/src/__avatar_check.tsx')return id},load(id){if(id==='/src/__avatar_check.tsx')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const[screen,width,height]of[['outer',413,896],['inner',814,898]]){
  const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true});const errors=[],external=[];
  page.on('pageerror',e=>errors.push(e.message));page.on('request',r=>{if(!r.url().startsWith('http://127.0.0.1:')&&!r.url().startsWith('data:'))external.push(r.url())});
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/google-avatar-check`);
  const image=page.locator('.mobile-avatar img');await image.waitFor();await image.evaluate(i=>i.decode());
  assert.equal(await image.getAttribute('src'),await page.evaluate(()=>window.photos[0]));
  const box=await image.boundingBox();assert.ok(Math.abs(box.width-36)<0.01);assert.ok(Math.abs(box.height-36)<0.01);
  const personal=page.locator('.personal-identity-card');await personal.locator('img').evaluate(i=>i.decode());assert.equal(await personal.locator('img').getAttribute('src'),await page.evaluate(()=>window.photos[0]));assert.equal(await personal.locator('strong').textContent(),'测试甲');await page.screenshot({path:out+screen+'-avatar.png'});
  await personal.click();assert.equal(await page.evaluate(()=>window.clicks),1);
  await page.evaluate(()=>window.setAccount({name:'测试乙',owner:'two',source:window.photos[1]}));await page.waitForFunction(()=>document.querySelector('.mobile-avatar img')?.getAttribute('src')===window.photos[1]);await image.evaluate(i=>i.decode());assert.equal(await image.getAttribute('src'),await page.evaluate(()=>window.photos[1]));
  assert.equal(await personal.locator('img').getAttribute('src'),await page.evaluate(()=>window.photos[1]));assert.equal(await personal.locator('strong').textContent(),'测试乙');await page.evaluate(()=>window.setAccount({name:'失败账号',owner:'three',source:'data:image/png;base64,YQ=='}));await page.locator('.mobile-avatar .account-avatar-fallback').waitFor();assert.equal(await image.count(),0);
  await page.evaluate(()=>window.setAccount({name:'测试甲',owner:'one',source:window.photos[0]}));await image.waitFor();await image.evaluate(i=>i.decode());
  await page.evaluate(()=>window.setAccount({name:'',owner:'guest',source:null}));await page.locator('.mobile-avatar .account-avatar-fallback').waitFor();assert.equal(await personal.locator('img').count(),0);assert.equal(await personal.locator('strong').textContent(),'未登录');assert.equal(await image.count(),0);
  await page.evaluate(()=>window.setAccount({name:'外链',owner:'four',source:'https://untrusted.invalid/avatar.png'}));await page.waitForFunction(()=>document.querySelector('.mobile-avatar')?.textContent==='外');assert.equal(await image.count(),0);
  assert.equal(await page.locator('img[src="/design/avatar.png"]').count(),0);assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
  receipts.push({screen,width,height,imageSize:box.width,accountChange:true,failureFallback:true,recovery:true,guestCleared:true,externalRequests:external});await page.close();
 }
 writeFileSync(out+'browser-verification.json',JSON.stringify({passed:2,failed:0,scope:'shared topbar rendered with synthetic avatar bytes; not live Google or device',receipts},null,2));console.log(JSON.stringify({passed:2,failed:0}));
}finally{await browser?.close();await server.close()}
