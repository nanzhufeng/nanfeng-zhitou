import assert from 'node:assert/strict';
import { createServer } from 'vite';
import { createRequire } from 'node:module';
import { mkdir, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
const require = createRequire(import.meta.url);
const {chromium} = require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const root = resolve('apps/desktop-mobile').replaceAll('\\','/');
const output = resolve('.runtime/android-identity-qa/mobile-workbench-01a13419');
await mkdir(output, {recursive:true});
// Render the production guest workspace with no private identity grants or native mocks.
const entry = `import '/src/styles.css';import '/src/compact-navigation.css';import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace';
createRoot(document.getElementById('root')).render(<InvestmentWorkspace guest profile={{username:'guest',email:'guest@local.invalid',device_id:'guest'}} busy={false} devices={[]} sample='' sampleEnabled={false} onCheck={()=>{}} onDevices={()=>{}} onLogout={()=>{}} onRevoke={()=>{}} onSampleChange={()=>{}} onSaveSample={()=>{}}/>);`;
const server = await createServer({root,logLevel:'error',server:{host:'127.0.0.1',port:0},plugins:[{name:'production-guest-qa',configureServer(server){server.middlewares.use(async(req,res,next)=>{if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(await server.transformIndexHtml('/',`<html><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body,#root{margin:0;height:100%;}</style><div id="root"></div><script type="module" src="/qa-entry.tsx"></script></html>`));return;}next();});},resolveId(id){if(id==='/qa-entry.tsx')return root+'/__qa_entry.tsx';},load(id){if(id===root+'/__qa_entry.tsx')return entry;}}]});
let browser;
const errors=[],checks=[];
try {
 await server.listen();
 browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:412,height:915}});
 page.on('pageerror',e=>errors.push(e.message));
 await page.goto(server.resolvedUrls.local[0]);
 await page.locator('.mobile-home').waitFor();
 for(const width of [412,842]){
  await page.setViewportSize({width,height:915});
  const geometry=await page.evaluate(()=>({width:innerWidth,overflow:document.documentElement.scrollWidth>innerWidth,nav:[...document.querySelectorAll('.mobile-bottom-nav button')].map(e=>({name:e.textContent,height:e.getBoundingClientRect().height,width:e.getBoundingClientRect().width})),cards:[...document.querySelectorAll('.mobile-home-section')].map(e=>({x:e.getBoundingClientRect().x,width:e.getBoundingClientRect().width,background:getComputedStyle(e).backgroundColor})),text:document.querySelector('.mobile-home').textContent}));
  assert.equal(geometry.overflow,false);assert.deepEqual(geometry.nav.map(e=>e.name),['首页','市场','自选','研究','资产']);assert.ok(geometry.nav.every(e=>e.height>=48));assert.ok(geometry.cards.every(e=>e.width>150&&e.background==='rgb(255, 255, 255)'));assert.doesNotMatch(geometry.text,/总资产|净资产|1,286,540/);
  assert.equal(new Set(geometry.cards.map(e=>Math.round(e.x))).size,width===412?1:2);
  await page.screenshot({path:resolve(output,`home-${width}.png`)});checks.push({width,geometry});
 }
 await page.getByRole('button',{name:'打开个人菜单',exact:true}).click();
 await page.getByRole('button',{name:'全部功能',exact:false}).click();
 assert.equal(await page.locator('.all-functions-grid button').count(),11);
 await page.keyboard.press('Escape');
 assert.equal(await page.locator('.mobile-avatar').evaluate(e=>e===document.activeElement),true);
 await page.getByRole('button',{name:'打开个人菜单',exact:true}).click();
 await page.locator('.personal-menu-entries button').filter({hasText:'设置'}).click();
 const nav=page.getByRole('navigation',{name:'设置分组'});
 for(const label of ['账号与安全','数据与备份','功能审阅','隐私与显示','AI 服务']){
  await nav.getByRole('button',{name:label,exact:true}).click();
  assert.equal(await page.evaluate(()=>document.activeElement.id.startsWith('settings-')),true);
 }
 await nav.getByRole('button',{name:'关于',exact:true}).click();
 await page.getByRole('button',{name:'返回设置',exact:true}).click();
 await page.getByRole('navigation',{name:'常用功能导航'}).getByRole('button',{name:'首页',exact:true}).click();
 await page.locator('.mobile-home').waitFor();
 assert.deepEqual(errors,[]);
 await writeFile(resolve(output,'receipt.json'),JSON.stringify({ok:true,scope:'production guest UI browser; Browser plugin not available; no native/device/private-data verification',checks,menuEleven:true,focusReturn:true,settingsGroups:true,errors},null,2));
 console.log(JSON.stringify({ok:true,viewports:[412,842],menuEleven:true,focusReturn:true,settingsGroups:true,errors,receipt:resolve(output,'receipt.json')}));
}finally{await browser?.close();await server.close();}
