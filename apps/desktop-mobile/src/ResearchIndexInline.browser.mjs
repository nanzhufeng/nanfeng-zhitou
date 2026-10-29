import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const out='../../.runtime/research-inline/';mkdirSync(out,{recursive:true});
const entry=`import React from 'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{ResearchPageLayout}from'/src/ResearchPageLayout';import{ResearchIndexView}from'/src/ResearchIndexView';const noop=()=>{};window.opened=[];const records=[{id:'msft',name:'微软',symbol:'MSFT',title:'尚无已保存研究',subtitle:'0 项研究',evidence:null,status:'待资料',date:'—'},{id:'goog',name:'谷歌-C',symbol:'GOOG',title:'尚无已保存研究',subtitle:'0 项研究',evidence:null,status:'待资料',date:'—'},{id:'long',name:'长名称公司的研究目录核查',symbol:'LONG',title:'长期经营质量与现金回报变化的完整研究主题',subtitle:'3 项研究',evidence:12,status:'已发布',date:'10/23'}];createRoot(document.getElementById('root')).render(<PreviewShell page="research"><ResearchPageLayout onNavigate={noop}><ResearchIndexView filterOpen={false} onFilter={noop} query="" onQuery={noop} onNew={noop} onTasks={noop} loading={false} items={records.map(item=>({...item,onOpen:()=>window.opened.push(item.id)}))}/></ResearchPageLayout></PreviewShell>);`;
let browser;const receipts=[];
try{
 browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const stage of ['before','after']){
  const plugin={name:'research-inline-check',enforce:'pre',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/inline-check')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml('/inline-check','<!doctype html><html lang="zh-CN"><link rel="icon" href="data:,"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/__inline_check.tsx"></script></html>'));});},resolveId(id){if(id==='/__inline_check.tsx')return id;},load(id){if(id==='/__inline_check.tsx')return entry;if(stage==='before'&&/\/src\/(research-confirmed\.css|ResearchIndexView\.tsx|approved-pages\.css|confirmed-layout\.css)$/.test(id))return readFileSync(out+'backup/'+id.split('/').at(-1),'utf8');}};
  const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});
  try{
   await server.listen();
   for(const[screen,width,height]of[['outer',413,896],['inner',814,898],['narrow',360,800]]){
    const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true}),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/inline-check`);await page.locator('.research-index-row').first().waitFor();
    const geometry=await page.locator('.research-index-row').evaluateAll(rows=>rows.map(e=>{const rect=e=>{const r=e.getBoundingClientRect();return{x:r.x,y:r.y,right:r.right,bottom:r.bottom,height:r.height}};const info=e.querySelector('.research-index-information');return{style:info?{display:getComputedStyle(info).display,column:getComputedStyle(info).gridColumn,row:getComputedStyle(info).gridRow,position:getComputedStyle(info).position}:null,row:rect(e),company:rect(e.querySelector('.research-company-identity')),topic:rect(e.querySelector('.research-topic')),clipped:[...e.querySelectorAll('span')].some(n=>n.scrollWidth>n.clientWidth+1&&getComputedStyle(n).display!=='contents')}}));
    if(stage==='after'){
     if(process.argv.includes('--diagnose'))console.log(JSON.stringify(await page.locator('.research-index-information').first().evaluate(e=>{const out=[];function scan(rules){for(const r of rules){if(r.selectorText&&e.matches(r.selectorText)&&(r.style.display||r.style.gridColumn))out.push({selector:r.selectorText,display:r.style.display,column:r.style.gridColumn});if(r.cssRules&&(!r.conditionText||matchMedia(r.conditionText).matches))scan(r.cssRules);}}for(const s of document.styleSheets)try{scan(s.cssRules)}catch{}return out.slice(-12)})));
     assert.ok(geometry.every(r=>r.topic.x>=r.company.right-1),'research appears beside the company '+screen+' '+JSON.stringify(geometry));
     assert.ok(geometry.every(r=>Math.min(r.topic.bottom,r.company.bottom)>Math.max(r.topic.y,r.company.y)),'company and research overlap vertically in the same record row');
     if(width<=600)assert.ok(geometry.every(r=>Math.abs(r.company.y-r.topic.y)<1),'company name and research title start on the same line');
     assert.ok(geometry.slice(0,2).every(r=>r.row.height<=120),'empty research records remain compact');assert.ok(geometry.every(r=>!r.clipped),'research text and metadata are readable without clipping');
    }
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);await page.screenshot({path:out+stage+'-'+screen+'.png'});await page.getByRole('button',{name:'查看微软研究',exact:true}).click();assert.deepEqual(await page.evaluate(()=>window.opened),['msft']);assert.deepEqual(errors,[]);receipts.push({stage,screen,width,height,geometry,clickPreserved:true,errors});await page.close();
   }
  }finally{await server.close();}
 }
 writeFileSync(out+'browser-verification.json',JSON.stringify({passed:receipts.filter(r=>r.stage==='after').length,failed:0,scope:'actual shared research index view; empty and populated long-name isolated rows; inner/outer/narrow browser viewports; no native device',receipts},null,2));console.log(JSON.stringify({passed:3,failed:0}));
}finally{await browser?.close();}
