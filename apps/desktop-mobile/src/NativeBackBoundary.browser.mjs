import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const {chromium}=createRequire(process.env.PLAYWRIGHT_PACKAGE??'/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const dispatch=readFileSync(new URL('../src-tauri/gen/android/app/src/main/java/com/nanzhufeng/zhitou/poc/WebViewBackNavigation.kt',import.meta.url),'utf8').match(/const val DISPATCH = "([^"]+)"/)[1];
// This real-browser case replaces the old asset-graph happy-dom case: inert focus
// restoration must run under actual browser focus/visibility semantics.
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{AssetOverview}from'/src/AssetOverview';createRoot(document.getElementById('root')).render(<PreviewShell page="portfolio"><AssetOverview assets={null} netAssets={null} liabilities={null} sourceStatus="合成未知来源"/></PreviewShell>);`;
const plugin={name:'native-back-boundary',resolveId:id=>id==='/@native-back.tsx'?id:null,load:id=>id==='/@native-back.tsx'?entry:null,configureServer(server){server.middlewares.use(async(req,res,next)=>{if(req.url!=='/native-back')return next();res.setHeader('Content-Type','text/html');res.end(await server.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@native-back.tsx"></script>'))})}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});
for(const width of [413,814]){const page=await browser.newPage({viewport:{width,height:900}});page.setDefaultTimeout(5000);const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/native-back`);
await page.getByRole('button',{name:'更多',exact:true}).click();await page.getByRole('button',{name:'配置分析',exact:true}).click();await page.getByRole('dialog',{name:'资产分析'}).waitFor();assert.equal(await page.evaluate(dispatch),true);await page.getByRole('dialog',{name:'资产分析'}).waitFor({state:'detached'});assert.equal(await page.getByRole('heading',{name:'更多',exact:true}).isVisible(),true);assert.equal(await page.evaluate(dispatch),true);await page.getByRole('heading',{name:'更多',exact:true}).waitFor({state:'hidden'});assert.equal(await page.evaluate(dispatch),false,'only root passes Back to Android');assert.deepEqual(errors,[]);await page.close();}
console.log('PASS native dispatch: asset analysis → more → asset root, two widths, one layer per Back');}finally{await browser?.close();await server.close()}
