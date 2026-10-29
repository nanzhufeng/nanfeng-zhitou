import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const output=resolve('../../.runtime/ui-implementation-20261014');await mkdir(output,{recursive:true});
const server=await createServer({logLevel:'error',server:{host:'127.0.0.1',port:0},plugins:[{name:'qa-favicon-only',configureServer(s){s.middlewares.use((req,res,next)=>{if(req.url==='/favicon.ico'){res.writeHead(204);res.end();return;}next();});}}]});
let browser;const errors=[],external=[];
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:842,height:915}});page.setDefaultTimeout(7000);
 page.on('pageerror',e=>errors.push(e.message));page.on('console',m=>{if(['error','warning'].includes(m.type()))errors.push(m.text())});
 await page.route('**/*',route=>{const url=new URL(route.request().url());if(!['127.0.0.1','localhost'].includes(url.hostname)&&!['data:','blob:'].includes(url.protocol)){external.push(url.origin);return route.abort();}return route.continue();});
 await page.goto(server.resolvedUrls.local[0]);await page.locator('.investment-workspace').waitFor();
 assert.match(await page.title(),/南枫智投/);assert.equal(await page.locator('vite-error-overlay').count(),0);
 await page.getByRole('navigation',{name:'常用功能导航'}).getByRole('button',{name:'研究',exact:true}).click();
 await page.getByRole('navigation',{name:'研究分类'}).getByRole('button',{name:'估值',exact:true}).click();
 await page.getByRole('region',{name:'普通本地估值',exact:true}).waitFor();
 await page.screenshot({path:resolve(output,'source-entry-842.png')});
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
 await writeFile(resolve(output,'source-entry-receipt.json'),JSON.stringify({ok:true,entry:'Actual index.html and main.tsx; no business fixtures',viewport:842,errors,external,native:false},null,2));
 console.log(JSON.stringify({ok:true,entry:'actual main.tsx',errors,external}));
}finally{await browser?.close();await server.close();}
