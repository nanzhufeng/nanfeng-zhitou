import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const out='../../.runtime/post-install-review/';mkdirSync(out,{recursive:true});
const source=readFileSync('src/ResearchIndexInline.browser.mjs','utf8').replaceAll('\r\n','\n');
const entry=Function('return '+source.slice(source.indexOf('const entry=')+12,source.indexOf(';\nlet browser;')))();
const plugin={name:'research-readability',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/research-readability')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml('/research-readability','<!doctype html><html lang="zh-CN"><link rel="icon" href="data:,"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/__research_readability.tsx"></script></html>'));});},resolveId(id){if(id==='/__research_readability.tsx')return id;},load(id){if(id==='/__research_readability.tsx')return entry;}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const[screen,width,height]of[['outer',413,896],['inner',814,898]]){
  const page=await browser.newPage({viewport:{width,height}});await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/research-readability`);await page.getByRole('button',{name:'查看微软研究',exact:true}).waitFor();const cdp=await page.context().newCDPSession(page),ax=await cdp.send('Accessibility.getFullAXTree');const buttons=ax.nodes.filter(n=>n.role?.value==='button'&&/^查看.*研究$/.test(n.name?.value??'')).map(n=>({name:n.name.value,description:n.description?.value??''}));
  const msft=buttons.find(b=>b.name==='查看微软研究');assert.ok(msft?.description.includes('尚无已保存研究'),'company research action exposes the visible study summary to assistive technology: '+JSON.stringify(msft));assert.ok(msft.description.includes('0 项研究')&&msft.description.includes('未提供')&&msft.description.includes('待资料'));
  const saved=buttons.find(b=>b.name.includes('长名称'));for(const text of ['长期经营质量与现金回报变化的完整研究主题','3 项研究','12条','已发布','10/23'])assert.ok(saved?.description.includes(text),text);
  await page.getByRole('button',{name:'查看微软研究',exact:true}).focus();await page.keyboard.press('Enter');assert.deepEqual(await page.evaluate(()=>window.opened),['msft']);receipts.push({screen,width,height,buttons,keyboardOpen:true});await page.close();
 }
 writeFileSync(out+'research-readability.json',JSON.stringify({passed:receipts.length,failed:0,scope:'actual ResearchIndexView browser accessibility tree and keyboard action; not device TalkBack',receipts},null,2));console.log(JSON.stringify({passed:2,failed:0}));
}finally{await browser?.close();await server.close();}
