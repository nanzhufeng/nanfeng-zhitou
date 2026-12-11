import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { writeFile, readFile } from 'node:fs/promises';

import {createServer} from 'vite';
const {chromium}=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url)('playwright');
const fixture=JSON.parse(await readFile(new URL('../tests/fixtures/journal-review-native92.json',import.meta.url),'utf8'));
const researchFixture=JSON.parse(await readFile(new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8'));
const valuationFixture=JSON.parse(await readFile(new URL('../tests/fixtures/private-frozen-valuation151.json',import.meta.url),'utf8')).valuation_view;
const fixtureCode = JSON.stringify(fixture).replaceAll('<', '\\u003c');
const entry = `
import '/src/styles.css';
import '/src/compact-navigation.css';
import React from 'react';
import { createRoot } from 'react-dom/client';
import { InvestmentWorkspace } from '/src/InvestmentWorkspace';
const fixture = ${fixtureCode};
const research = ${JSON.stringify(researchFixture)};
let valuationText=JSON.stringify(${JSON.stringify(valuationFixture)});
const researchScope=research.reopened.research_view.scope;
const emptyCompanies=[['CSIQ','阿特斯太阳能'],['QA-LONG','完整公司名称在窄屏显示空间不足时应该自动省略研究验收样本'],['CEG','Constellation Energy']].map(([symbol,name],index)=>{
 const declaration={id:'US:'+symbol+':USD:stock',symbol,name,venue:'US',currency:'USD',kind:'stock'};
 const security={...research.reopened.securities[0],symbol,name,instrument:'identity-layout-'+index};
 return {declaration,result:{securities:[security],research_view:{scope:{...researchScope,entity:security.instrument},facts:[]}}};
});
for(const record of fixture.typed.typed_decision_view.decisions){
 record.draft.catalog=researchScope.catalog;
 record.draft.instrument=researchScope.entity;
 record.sources.ordinary.scope={...researchScope,instrument:researchScope.entity};
}
const valuationScope=${JSON.stringify(valuationFixture.scope)};
for(const key of ['owner','catalog','entity'])valuationText=valuationText.replaceAll(valuationScope[key],research.reopened.research_view.scope[key]);
const valuation=JSON.parse(valuationText);
valuation.scope=research.reopened.research_view.scope;
const profile = {username:'journal-layout-qa',email:'qa@local.invalid',device_id:'layout-only',verified_ms:1};
const ledger = () => React.createElement('p', null, '隔离私人入口样本');
const noop = () => undefined;
const locked = location.search === '?locked';
window.isTauri = true;
localStorage.setItem('nanfeng.ordinary-watchlist.v1:account%3Ajournal-layout-qa',JSON.stringify({version:1,revision:1,entries:[research.security,emptyCompanies[0].declaration,emptyCompanies[2].declaration].map(entry=>({...entry,changed_ms:1}))}));
window.__TAURI_INTERNALS__ = {
  transformCallback: () => 1,
  invoke: async (command, args) => {
    const operation = args?.request?.operation;
    if (command === 'build_capabilities') return {platform:'android',assetAccess:true};
    if (command === 'asset_access_action') return {supported:true,deviceSecure:true,unlocked:!locked,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:'layout-fixture'};
    if (command === 'ordinary_backup_action') return {namespace:args.request.namespace,readonly:false,active:null,pending:false,workspaces:[]};
    const company=emptyCompanies.find(company=>company.declaration.symbol===args?.request?.security?.symbol);
    if (command === 'ordinary_security_overview')return company?.result??{...research.reopened,valuation_view:valuation};
    if (command === 'ordinary_research_action') {
      if (operation.action === 'accounts') return args.request.security?(company?.result??research.boot):{ordinary_securities:[research.security,...emptyCompanies.map(company=>company.declaration)]};
      if (operation.action === 'research_view') return research.reopened;
      if (operation.action === 'valuation_view')return {valuation_view:valuation};
      if (operation.action === 'watch_view') return {watch_view:{items:[]}};
      if (operation.action === 'typed_decision_view') return fixture.typed;
      if (operation.action === 'ordinary_review_view') return fixture.review;
      throw Error('Fixture rejected operation: '+operation.action);
    }
    return null;
  }
};
createRoot(document.getElementById('root')).render(React.createElement(InvestmentWorkspace, {profile,ledger,windowLifecycle:{onCloseRequested:async()=>noop,destroy:async()=>undefined},busy:false,devices:[],sample:'',sampleEnabled:false,onCheck:noop,onDevices:noop,onLogout:noop,onRevoke:noop,onSampleChange:noop,onSaveSample:noop}));
`;
const plugin = {
  name:'journal-peer-check',
  configureServer(server) {
    server.middlewares.use(async (req,res,next) => {
      if (!req.url?.startsWith('/journal-peer-check')) return next();
      res.setHeader('Content-Type','text/html; charset=utf-8');
      res.end(await server.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@journal-peer.js"></script></html>'));
    });
  },
  resolveId(id) { if (id === '/@journal-peer.js') return '\0journal-peer'; },
  load(id) { if (id === '\0journal-peer') return entry; }
};
const server = await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
const records = [];
let browser;
try {
  await server.listen();
  const url = 'http://127.0.0.1:' + server.httpServer.address().port + '/journal-peer-check';
  browser = await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME});

  for(const width of [320,413,814]){
    const page=await browser.newPage({viewport:{width,height:590},hasTouch:true,isMobile:true});
    page.setDefaultTimeout(6500);
    const errors=[];page.on('pageerror',error=>errors.push(error.message));
    await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
    await page.goto(url);
    const dock=page.getByRole('navigation',{name:'常用功能导航'});
    const nav=page.getByRole('navigation',{name:'研究分类'});
    const main=page.locator('.investment-main');
    const top=page.locator('.investment-topbar');
    const tab=label=>nav.getByRole('button',{name:label,exact:true});
    const headerGeometry=()=>top.evaluate(header=>{
     const rect=element=>{
      const {x,y,width,height}=element.getBoundingClientRect();
      return {x,y,width,height,cx:x+width/2,cy:y+height/2};
     };
     const box=rect(header);
     const title=rect(header.querySelector('.mobile-brand > :is(strong,button)'));
     const start=header.querySelector('.mobile-avatar,.research-topbar-more');
     const search=rect(header.querySelector('.mobile-search-toggle'));
     const alerts=rect(header.querySelector('.topbar-meta > button'));
     return {safeTop:box.y,height:box.height,centerX:box.cx,titleX:title.cx,titleY:title.cy,titleRight:title.x+title.width,searchLeft:search.x,searchX:search.cx,searchY:search.cy,alertsX:alerts.cx,alertsY:alerts.cy,start:start?rect(start):null};
    });
    await page.evaluate(()=>document.documentElement.style.setProperty('--native-header-top','28px'));
    const peers={};
    for(const label of ['首页','市场','自选','资产','研究']){
     await dock.getByRole('button',{name:label,exact:true}).click();
     await top.waitFor();
     peers[label]=await headerGeometry();
     if(label==='自选'&&!process.argv.includes('--topbar-only')){
      const row=page.getByRole('button',{name:/查看 CSIQ · 阿特斯太阳能/});
      await row.waitFor();
      const badge=row.getByRole('img',{name:'美股',exact:true});
      assert.equal(await badge.count(),1,'the watchlist uses the accessible US badge');
      assert.equal(await badge.textContent(),'US');
      assert.deepEqual(await badge.evaluate(e=>({color:getComputedStyle(e).backgroundColor,height:e.offsetHeight})),{color:'rgb(57, 143, 201)',height:13});
      assert.deepEqual(await row.locator('small').first().evaluate(e=>({display:getComputedStyle(e).display,gap:getComputedStyle(e).gap,text:e.textContent})),{display:'flex',gap:'4px',text:'USCSIQ'});
      assert.equal(await page.getByRole('button',{name:/查看 CEG · Constellation Energy/}).locator('.security-display-name').innerText(),width<=413?'星座能源':'Constellation Energy');
     }
     if(label==='资产'){
      const platform=top.getByRole('button',{name:'资产平台',exact:true});
      await platform.click();
      const menu=page.getByRole('dialog',{name:'资产平台选项',exact:true});
      await menu.getByRole('option',{name:'东方财富',exact:true}).click();
      await platform.getByText('东方财富',{exact:true}).waitFor();
      peers[label]=await headerGeometry();
      assert.ok(peers[label].titleRight<=peers[label].searchLeft,JSON.stringify({width,asset:peers[label]}));
     }
    }
    const shared=peers['首页'];
    for(const label of ['市场','自选','资产','研究']){
     const current=peers[label];
     for(const slot of ['safeTop','height','titleY','searchY','alertsX','alertsY']){
      assert.ok(Math.abs(current[slot]-shared[slot])<=1,JSON.stringify({width,label,slot,current,shared}));
     }
     assert.ok(Math.abs(current.titleX-current.centerX)<=1,JSON.stringify({width,label,current}));
     assert.ok(Math.abs(current.searchX-shared.searchX)<=1,JSON.stringify({width,label,current,shared}));
    }
    assert.ok(Math.abs(shared.safeTop-28)<=1,JSON.stringify({width,shared}));
    assert.deepEqual(peers['研究'].start,peers['资产'].start);
    records.push({width,label:'主导航顶部栏',peers});
    if(process.argv.includes('--topbar-only')){await page.close();continue;}
    const baseline=await top.boundingBox();
    const geometry=()=>page.evaluate(()=>{
     const rect=selector=>{
      const e=document.querySelector(selector),r=e.getBoundingClientRect();
      return [r.top,r.bottom,r.height,getComputedStyle(e).display];
     };
     return {top:rect('.investment-topbar'),tabs:rect('.research-workspace-tabs'),dock:rect('.mobile-bottom-nav'),depth:document.querySelector('.investment-workspace').dataset.workspaceDepth};
    });
    const check=async label=>{
      const state=await geometry();
      records.push({width,label,...state});
      assert.ok(state.top[2]>0&&state.tabs[2]>0&&state.dock[2]>0,JSON.stringify({label,state}));
      assert.equal(state.depth,'root',label);
      assert.ok(Math.abs(state.top[0]-baseline.y)<=1,JSON.stringify({label,state}));
      assert.ok(Math.abs(state.tabs[0]-state.top[1])<=4,JSON.stringify({label,state}));
      assert.equal(await nav.count(),1);
    };
    const more=page.getByRole('button',{name:'研究更多',exact:true});
    const tools=page.getByRole('dialog',{name:'研究更多',exact:true});
    for(const label of ['公司研究','估值','机会观察','日志与会议']){
     await tab(label).click();
     await check(label);
     const noOverflow=await main.evaluate(e=>e.scrollWidth<=e.clientWidth+1);
     assert.ok(noOverflow,label+'内容横向溢出');
     if(label==='公司研究'){
      const directory=page.getByRole('group',{name:'研究公司目录',exact:true});
      const company=directory.getByRole('button',{name:'查看阿特斯太阳能研究',exact:true});
      await company.waitFor();
      assert.deepEqual(await company.locator('.security-market-code').evaluate(e=>({display:getComputedStyle(e).display,gap:getComputedStyle(e).gap,text:e.textContent})),{display:'flex',gap:'4px',text:'USCSIQ'});
      const companyName=company.getByText('阿特斯太阳能',{exact:true});
      const longName=directory.locator('.research-company-identity strong').filter({hasText:/^完整公司名称/});
      const nameGeometry=name=>name.evaluate(e=>{const style=getComputedStyle(e);return {wrap:style.whiteSpace,overflow:style.textOverflow,clipped:e.scrollWidth>e.clientWidth+1,oneLine:e.clientHeight<=parseFloat(style.lineHeight)+1,title:e.title};});
      assert.deepEqual(await nameGeometry(companyName),{wrap:'nowrap',overflow:'ellipsis',clipped:false,oneLine:true,title:'阿特斯太阳能'});
      const long=await nameGeometry(longName);
      assert.equal(long.wrap,'nowrap');assert.equal(long.overflow,'ellipsis');assert.ok(long.oneLine);
      assert.equal(long.clipped,width<=413);
      const alias=directory.getByRole('button',{name:'查看Constellation Energy研究',exact:true}).locator('.security-display-name');
      assert.equal(await alias.innerText(),width<=413?'星座能源':'Constellation Energy');
      assert.equal(await alias.getAttribute('title'),'Constellation Energy');
      const empty=await company.getByText('尚无已保存研究',{exact:true}).evaluate(e=>{
       const summary=e.parentElement,arrow=summary.nextElementSibling;
       return {alignment:getComputedStyle(summary).textAlign,gap:arrow.getBoundingClientRect().left-summary.getBoundingClientRect().right};
      });
      assert.equal(empty.alignment,'end');assert.ok(empty.gap>=0&&empty.gap<=12);
      records.push({width,label:'证券名称与空研究状态',long,empty});
     }
     if(label==='估值'){
      await page.getByRole('button',{name:'选择估值公司',exact:true}).waitFor();
      assert.equal(await page.getByRole('region',{name:'正式估值摘要'}).count(),0);
      assert.equal(await page.getByText('安全边际',{exact:true}).filter({visible:true}).count(),0);
     }
    }
    const region=page.getByRole('region',{name:'日志与会议工作台'});
    assert.equal(await region.getByRole('button',{name:'读取记录',exact:true}).count(),0);
    await region.locator('.journal-index-row').first().waitFor();
    await more.click();
    await tools.getByRole('searchbox',{name:'筛选日志与会议'}).fill('不存在的记录');
    await tools.getByRole('button',{name:'完成',exact:true}).click();
    await region.getByText('没有匹配的记录。').waitFor();
    await region.getByRole('button',{name:'清除筛选'}).click();
    await more.click();
    await tools.getByRole('button',{name:'读取记录',exact:true}).click();
    await tools.waitFor({state:'hidden'});

    await more.click();
    const privateAction=tools.getByRole('button',{name:'私人日志与会议',exact:true});
    await privateAction.click();
    const privateEntry=page.locator('details.workspace-private-research-entry[open]');
    await privateEntry.getByText('隔离私人入口样本',{exact:true}).waitFor();
    await privateEntry.locator('summary').click();
    await privateEntry.waitFor({state:'hidden'});
    const row=region.locator('.journal-index-row').last();
    await row.waitFor();
    await row.scrollIntoViewIfNeeded();
    assert.ok(await main.evaluate(e=>e.scrollTop)>40);
    await check('日志长列表滚动后');
    if(width===320){
     const largerTitle=await page.addStyleTag({content:'.investment-topbar .mobile-brand strong {font-size:44px !important;}'});
     await page.waitForFunction(()=>document.querySelector('.investment-topbar').getBoundingClientRect().height>64);
     await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
     await check('放大标题后滚动');
     await largerTitle.evaluate(node=>node.remove());
     await page.waitForFunction(()=>document.querySelector('.investment-topbar').getBoundingClientRect().height<=57);
    }
    await row.focus();
    await page.keyboard.press('Enter');
    const back=page.getByRole('button',{name:'返回日志与会议',exact:true});
    await back.waitFor();
    await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
    await check('日志已存记录阅读');
    await back.click();
    await row.waitFor();
    assert.equal(await row.evaluate(e=>document.activeElement===e),true);
    const journalRecord=region.getByRole('button',{name:/查看合成流程/}).first();
    await journalRecord.click();
    const sourceButton=page.locator('.journal-original-workspace button').filter({hasText:'在公司研究打开此正式版本'}).first();
    await sourceButton.evaluate(button=>{
     let parent=button.closest('details');
     while(parent){parent.open=true;parent=parent.parentElement?.closest('details')??null;}
    });
    await sourceButton.click();
    const returnFrozen=page.getByRole('button',{name:'返回原日志或复盘',exact:true});
    await returnFrozen.waitFor();
    await check('日志引用正式研究');
    await returnFrozen.click();
    await sourceButton.waitFor();
    assert.equal(await sourceButton.evaluate(e=>document.activeElement===e),true);
    await back.click();
    await journalRecord.waitFor();
    for(const title of ['投资日志','复盘','会议']){
      const action=region.getByText('新建记录',{exact:true});
      await action.click();
      await region.getByRole('button',{name:title,exact:true}).click();
      await back.waitFor();
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      await check(title+'编辑');
      if(title==='会议'){
       await page.getByRole('heading',{name:'新建会议',exact:true}).waitFor();
       await page.getByRole('button',{name:'读取原决定',exact:true}).click();
       const pick=page.getByRole('button',{name:'公共复盘原决定',exact:true});
       await pick.click();
       await page.getByRole('option').filter({hasText:'第'}).first().click();
       await page.getByRole('button',{name:'引用原决定开始复盘',exact:true}).click();
       assert.ok(await page.getByRole('checkbox',{name:'归档为月季会议'}).isChecked());
      }

      await back.click();
      await action.waitFor();
      assert.equal(await action.evaluate(e=>document.activeElement===e),true);
    }
    await tab('公司研究').click();
    const company=page.locator('.research-directory-row').first();
    await company.click();
    await page.locator('.ordinary-research-detail:visible').waitFor();
    await check('公司研究详情');
    const researchDetail=page.locator('.ordinary-research-detail:visible');
    await researchDetail.getByRole('button',{name:'按需编辑',exact:true}).click();
    await researchDetail.getByRole('button',{name:'返回阅读',exact:true}).waitFor();
    await check('公司研究编辑');
    await researchDetail.getByRole('button',{name:'返回阅读',exact:true}).click();
    await researchDetail.getByRole('button',{name:'日志',exact:true}).click();
    const related=researchDetail.getByRole('button',{name:'查看关联日志',exact:true});
    await related.waitFor();
    await related.click();
    const backToResearch=page.getByRole('button',{name:'返回研究',exact:true});
    await backToResearch.waitFor();
    await check('公司研究进入关联日志');
    await backToResearch.click();
    await page.locator('.ordinary-research-detail:visible').waitFor();
    await check('关联日志返回公司研究');
    await dock.getByRole('button',{name:'自选',exact:true}).click();
    const stock=page.locator('.watchlist-quote-row').first();
    await stock.click();
    const stockDetail=page.getByRole('region',{name:'个股概览',exact:true});
    await stockDetail.waitFor();
    assert.equal(await dock.isVisible(),false,'独立个股详情沿用原导航');
    const categories=stockDetail.getByRole('navigation',{name:'证券分类'});
    await categories.getByRole('button',{name:'研究',exact:true}).click();
    await stockDetail.getByRole('button',{name:'进入同证券研究',exact:true}).click();
    await check('自选个股进入公司研究');
    await page.getByRole('button',{name:'返回个股详情',exact:true}).click();
    await stockDetail.waitFor();
    for(const [label,link] of [['估值','查看同证券估值'],['机会','查看同证券机会']]){
     await categories.getByRole('button',{name:label,exact:true}).click();
     await stockDetail.getByRole('button',{name:link,exact:true}).click();
     await page.getByRole('button',{name:'返回个股详情',exact:true}).waitFor();
     await check('自选个股进入'+label);
     const inherited=page.getByRole('button',{name:'选用此证券核对估值与机会',exact:true});
     if(await inherited.isVisible())await inherited.click();
     if(label==='估值'){
      await page.getByRole('button',{name:'选择估值公司',exact:true}).click();
      await page.getByRole('option',{name:new RegExp(researchFixture.security.symbol)}).click();
      await page.getByRole('button',{name:'编辑假设',exact:true}).click();
      await page.locator('[aria-label="估值假设编辑"]:visible').waitFor();
      await check('估值假设编辑');
      const hypothesis=page.getByRole('textbox',{name:'估值主要风险',exact:true});
      await hypothesis.fill('合成验收草稿');
      await tab('机会观察').click();
      await page.getByRole('region',{name:'机会观察工作台'}).waitFor();
      await tab('估值').click();
      await hypothesis.waitFor();
      assert.equal(await hypothesis.inputValue(),'合成验收草稿');
      await hypothesis.fill('');
      await page.locator('.valuation-workbench-heading button:visible').click();
     }else{
      await more.click();
      const reader=tools.getByRole('button',{name:'读取观察',exact:true});
      if(await reader.isEnabled())await reader.click();
      else await tools.getByRole('button',{name:'完成',exact:true}).click();
      const opportunity=page.locator('.opportunity-index-row:visible').first();
      await opportunity.click();
      const backOpportunity=page.getByRole('button',{name:'返回机会观察',exact:true});
      await backOpportunity.waitFor();
      await check('机会观察记录详情');
      await backOpportunity.click();
     }
     await page.getByRole('button',{name:'返回个股详情',exact:true}).click();
     await stockDetail.waitFor();
    }
    assert.deepEqual(errors,[]);
    await page.close();
  }
  if(process.env.NANFENG_RESEARCH_CHROME_REPORT){
   await writeFile(process.env.NANFENG_RESEARCH_CHROME_REPORT,JSON.stringify(records,null,2)+'\n');
  }
  console.log(JSON.stringify({scenes:records.length,viewports:[320,413,814]}));
}finally{
  await browser?.close();
  await server.close();
}
