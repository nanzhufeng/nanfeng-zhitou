import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdirSync, writeFileSync} from 'node:fs';
import {createServer} from 'vite';

const require = createRequire(process.env.PLAYWRIGHT_PACKAGE ?? '/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json');
const {chromium} = require('playwright');
const out = process.env.NF_ICON_QA_OUT;
if (out) mkdirSync(out, {recursive:true});
// Browser plugin not available. Exercise the actual component with the bundled Playwright.
const entry = `import React from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'react-dom';
import {WorkspaceIcon} from '/src/WorkspaceIcon.tsx';
import {workspaceMaterialIcons} from '/src/workspaceMaterialIcons.ts';
const names=Object.keys(workspaceMaterialIcons), root=createRoot(document.getElementById('root'));
window.iconNames=names;
window.renderIcons=(revision=0,first=names[0])=>flushSync(()=>root.render(
 React.createElement('main',{'data-revision':revision},names.map((name,index)=>
  React.createElement('button',{key:name,'aria-label':name},React.createElement(WorkspaceIcon,{name:index===0?first:name})))))
);
window.renderIcons();`;
const plugin = {name:'workspace-icon-regression',configureServer(server) {
  server.middlewares.use(async (req,res,next)=>{
    if (!req.url?.startsWith('/icon-regression')) return next();
    res.setHeader('Content-Type','text/html;charset=utf-8');
    res.end(await server.transformIndexHtml(req.url,'<!doctype html><title>Workspace icon regression</title><div id="root"></div><script type="module" src="/@icon-regression.js"></script>'));
  });
},resolveId(id) {if(id==='/@icon-regression.js') return '\0icon-regression';},load(id) {if(id==='\0icon-regression') return entry;}};
const server = await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});
  const page=await browser.newPage({viewport:{width:413,height:896}}),errors=[];
  page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/icon-regression`);
  await page.waitForFunction(()=>typeof window.renderIcons==='function');
  assert.equal(await page.title(),'Workspace icon regression');
  const result=await page.evaluate(async()=>{
    const icons=[...document.querySelectorAll('.workspace-icon')];
    const before=icons.map(icon=>({icon,child:icon.firstChild,html:icon.innerHTML}));
    const mutations=[];const observer=new MutationObserver(records=>mutations.push(...records));
    for(const icon of icons)observer.observe(icon,{childList:true,subtree:true});
    for(let i=1;i<=3;i++)window.renderIcons(i);
    await Promise.resolve();observer.disconnect();
    const retained=before.filter(({icon,child,html})=>icon.firstChild===child&&icon.innerHTML===html).length;
    const first=icons[0], prior=first.innerHTML;
    window.renderIcons(4,window.iconNames[1]);
    const changed=first.getAttribute('data-icon')===window.iconNames[1]&&first.innerHTML!==prior&&first.innerHTML===icons[1].innerHTML;
    window.renderIcons(5);
    return {icons:icons.length,revision:document.querySelector('main').dataset.revision,retained,childListMutations:mutations.length,changed,restored:first.innerHTML===prior,accessible:icons.every(icon=>icon.getAttribute('aria-hidden')==='true'&&icon.getAttribute('focusable')==='false'),nonempty:icons.every(icon=>icon.childElementCount>0)};
  });
  if(out)writeFileSync(out+'/verification.json',JSON.stringify({result,errors},null,2)+'\n');
  assert.ok(result.icons>30&&result.nonempty,'all bundled icons render their full paths');
  assert.equal(result.retained,result.icons,'unchanged icons retain their SVG children during unrelated updates');
  assert.equal(result.childListMutations,0,'unrelated updates must not reparse unchanged icon markup');
  assert.ok(result.changed&&result.restored,'changing the icon name still updates the graphic');
  assert.ok(result.accessible);assert.deepEqual(errors,[]);
  console.log('PASS WorkspaceIcon: '+result.icons+' complete icons; unchanged SVG children retained; changed names update; accessibility retained');
} finally {await browser?.close();await server.close();}
