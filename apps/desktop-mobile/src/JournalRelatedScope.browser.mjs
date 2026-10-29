import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8'));
const entry=`import '/src/styles.css';import '/src/compact-navigation.css';import React from 'react';import {createRoot} from 'react-dom/client';import {PreviewShell} from '/design/PreviewShell.tsx';import {JournalPageWorkspace} from '/src/JournalPageWorkspace.tsx';import {ResearchPageHeading} from '/src/ResearchPageLayout.tsx';
const fixture=${JSON.stringify(actual)},original=JSON.stringify(fixture),securities=structuredClone(fixture.boot.securities);securities[0].name='需要完整保留名称的长期关注研究公司';securities[0].symbol='LONGSYMBOL';const view=structuredClone(fixture.reopened);view.typed_decision_view.decisions=Array.from({length:18},(_,i)=>({...structuredClone(fixture.reopened.typed_decision_view.decisions[0]),id:(i+1).toString(16).padStart(32,'0'),root:(i+1).toString(16).padStart(32,'0'),created_ms:1791100000000-i*86400000,draft:{...structuredClone(fixture.reopened.typed_decision_view.decisions[0].draft),body:{...structuredClone(fixture.reopened.typed_decision_view.decisions[0].draft.body),title:'关注理由：现金流与长期资本开支的变化需要继续核对 '+String(i).padStart(2,'0')}}}));window.originalUnchanged=()=>JSON.stringify(fixture)===original;window.calls=[];const request=async op=>{window.calls.push(op);if(op.action==='typed_decision_view')return structuredClone(view);if(op.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};throw Error('No writes allowed: '+op.action);};const relatedId=new URLSearchParams(location.search).get('related');const related=relatedId?{catalog:securities[0].catalog,instrument:relatedId==='same'?securities[0].instrument:'not-the-requested-security',name:securities[0].name}:undefined;const readonly=new URLSearchParams(location.search).get('readonly')==='true';createRoot(document.getElementById('root')).render(React.createElement(PreviewShell,{page:'journal'},React.createElement(JournalPageWorkspace,{active:true,readonly,securities,request,related,heading:React.createElement(ResearchPageHeading,{active:'journal',onNavigate(){}}),onStartReview(){},onChooseSecurity(){}})));`;
const plugin={name:'journal-list-layout',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/journal-list-check'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@journal-list.js"></script>'));});},resolveId(id){if(id==='/@journal-list.js')return '\0journal-list';},load(id){if(id==='\0journal-list')return entry;}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const readonly of [false,true])for(const related of ['same','other','']){
  const page=await browser.newPage({viewport:{width:412,height:732}});await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/journal-list-check?readonly=${readonly}&related=${related}`);
  await page.getByRole('button',{name:'读取记录',exact:true}).click();
  await page.waitForFunction(()=>window.calls.some(o=>o.action==='typed_decision_view')&&window.calls.some(o=>o.action==='ordinary_review_view'));
  await page.waitForFunction(()=>!document.querySelector('.journal-page-toolbar button')?.disabled);
  const expected=related==='other'?0:18;await page.waitForFunction(n=>document.querySelectorAll('.journal-index-row').length===n,expected);
  assert.equal(await page.locator('.journal-index-row').count(),expected);assert.equal(await page.evaluate(()=>window.originalUnchanged()),true);
  assert.equal(await page.getByRole('button',{name:'记录日志',exact:true}).isDisabled(),readonly);
  assert.equal(await page.evaluate(()=>window.calls.some(o=>!['typed_decision_view','ordinary_review_view'].includes(o.action))),false);
  results.push({readonly,related:related||'all',expected,noWrites:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/journal-related-scope-browser.json',JSON.stringify(results,null,2));console.log(JSON.stringify({passed:results.length,errors:0}));
}finally{await browser?.close();await server.close();}
