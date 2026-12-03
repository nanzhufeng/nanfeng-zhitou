import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire(process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const entry=`import{startSystemSurfaceSync}from'/src/systemSurface';window.colors=[];window.inset=24;window.insetReads=0;window.NanfengSystemSurface={setColor:c=>window.colors.push(c),topInsetCss:()=>{window.insetReads++;return window.inset}};window.stopSurface=startSystemSurfaceSync();`;
const plugin={name:'surface-fixture',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/surface-fixture')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml(req.url,'<!doctype html><style>body{margin:0;background:white}main{height:100vh;background:#f7f7f7}header{height:60px;background:transparent}</style><main><header>Page</header></main><script type="module" src="/@surface.ts"></script>'))})},resolveId(id){if(id==='/@surface.ts')return id},load(id){if(id==='/@surface.ts')return entry}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 const page=await browser.newPage({viewport:{width:413,height:900}});page.setDefaultTimeout(4000);
 await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/surface-fixture');
 await page.waitForFunction(()=>window.colors.at(-1)==='#f7f7f7');
 await page.evaluate(()=>document.querySelector('header').style.background='#ffffff');
 await page.waitForFunction(()=>window.colors.at(-1)==='#ffffff');
 await page.evaluate(()=>document.querySelector('header').style.background='rgba(0,0,0,0.2)');
 await page.waitForFunction(()=>window.colors.at(-1)==='#c6c6c6');
 await page.evaluate(()=>{const header=document.querySelector('header');header.className='investment-topbar';header.style.background='#29211c';const style=document.createElement('style');style.textContent='dialog::backdrop{background:rgba(0,0,0,.4)}';document.head.append(style);const d=document.createElement('dialog');d.textContent='Skin picker';document.body.append(d);d.showModal();});
 await page.waitForFunction(()=>window.colors.at(-1)==='#191411');
 await page.evaluate(()=>document.querySelector('dialog').remove());
 await page.waitForFunction(()=>window.colors.at(-1)==='#29211c');
 assert.equal(await page.evaluate(()=>window.insetReads),1,'ordinary page mutations must not synchronously query native insets again');
 await page.evaluate(()=>{window.inset=30;window.dispatchEvent(new Event('nanfeng-viewport-insets'))});await page.waitForFunction(()=>document.documentElement.style.getPropertyValue('--native-header-top')==='30px');assert.equal(await page.evaluate(()=>window.insetReads),2);
 const before=await page.evaluate(()=>window.colors.length);await page.setViewportSize({width:814,height:900});await page.waitForTimeout(50);assert.equal(await page.evaluate(()=>window.colors.length),before,'unchanged colors are not repeatedly sent');
 await page.evaluate(()=>{window.stopSurface();document.querySelector('header').style.background='red'});await page.waitForTimeout(50);assert.equal(await page.evaluate(()=>window.colors.length),before);
 console.log('PASS native surface handoff follows gray/white/transparent page backgrounds, coalesces updates and cleans up');
}finally{await browser?.close();await server.close()}
