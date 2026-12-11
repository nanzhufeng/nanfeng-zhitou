import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';

const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url);
const {chromium}=require('playwright');
const entry=`
import React from 'react';
import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';
import '/src/styles.css';
import '/src/compact-navigation.css';
const platform=new URLSearchParams(location.search).get('platform');
const build={identity:true,foundationProbe:false,platform,
 appVersion:platform==='android'?'0.1.2':'0.2.1',buildNumber:1002,
 gitCommit:'a'.repeat(40),sourceState:'dirty',buildEpochSeconds:String(Date.UTC(2026,11,9,18,13)/1000)};
const guest={mode:'guest',profile:null,profiles:[],preferences:null,devices:[],access_id:'',
 finance:null,sample:null,message:'',error:null};
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
 if(command==='build_capabilities')return build;
 if(command==='identity_service_status')return 'offline';
 if(command==='identity_action'&&args.request.action==='boot')return guest;
 throw Error('unsupported fixture command '+command);
}};
createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));
`;
const urlPath='/verify-about';
const entryUrl='/verify-about.tsx';
const plugin={
 name:'about-browser-test',
 configureServer(server){server.middlewares.use(async(req,res,next)=>{
  if(!req.url.startsWith(urlPath+'?'))return next();
  res.setHeader('Content-Type','text/html; charset=utf-8');
  res.end(await server.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="'+entryUrl+'"></script>'));
 });},
 resolveId(id){if(id===entryUrl)return '\0about-browser-test.tsx'},
 load(id){if(id==='\0about-browser-test.tsx')return entry},
};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});
const receipts=[];
let browser;
try {
 await server.listen();
 const site='http://127.0.0.1:'+server.httpServer.address().port;
 browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME});
 for(const [width,height,platform] of [[320,720,'android'],[360,800,'android'],[413,947,'android'],[814,898,'android'],[814,898,'windows']]){
  const page=await browser.newPage({viewport:{width,height},timezoneId:'Asia/Shanghai'});
  const pageErrors=[];
  page.setDefaultTimeout(8000);
  page.on('pageerror',error=>pageErrors.push(error.message));
  await page.context().route('**/*',route=>route.request().url().startsWith(site+'/')?route.continue():route.abort());
  await page.goto(site+urlPath+'?platform='+platform);
  await page.getByRole('button',{name:'资产',exact:true}).click();
  await page.getByRole('button',{name:'打开个人中心',exact:true}).click();
  await page.getByRole('button',{name:'设置',exact:true}).last().click();
  assert.equal(await page.getByRole('button',{name:/功能审阅/}).count(),0);
  await page.getByRole('button',{name:'关于',exact:true}).click();
  assert.equal(await page.getByRole('button',{name:/功能审阅/}).count(),0);

  const about=page.getByRole('region',{name:'关于南枫智投',exact:true});
  assert.deepEqual(await about.getByRole('heading',{level:2}).allTextContents(),['南枫智投','版本信息','开发者信息']);
  const heading=about.getByRole('heading',{name:'关于',exact:true});
  const headingBounds=await heading.boundingBox(),pageBounds=await about.boundingBox();
  assert.ok(Math.abs((headingBounds.x+headingBounds.width/2)-(pageBounds.x+pageBounds.width/2))<2);
  assert.equal(await about.locator('details,textarea').count(),0);
  assert.equal(await about.getByRole('button').count(),1);
  const card=await about.locator('.workspace-about-card').evaluate(element=>{
   const groups=[...element.children];
   return {
    radius:parseFloat(getComputedStyle(element).borderRadius),
    surface:getComputedStyle(element).backgroundColor,
    backgrounds:groups.map(group=>getComputedStyle(group).backgroundColor),
    dividers:groups.map(group=>getComputedStyle(group).borderTopWidth),
    headingLeft:groups.map(group=>group.querySelector('h2').getBoundingClientRect().left),
    valueAlignment:[...element.querySelectorAll('dd')].map(value=>getComputedStyle(value).textAlign),
   };
  });
  assert.ok(card.radius>=20,'about uses one shared rounded card');
  assert.notEqual(card.surface,'rgba(0, 0, 0, 0)');
  assert.deepEqual(card.backgrounds,Array(3).fill('rgba(0, 0, 0, 0)'));
  assert.deepEqual(card.dividers,['0px','1px','1px']);
  assert.ok(card.headingLeft.every(left=>left===card.headingLeft[0]));
  assert.ok(card.valueAlignment.every(alignment=>alignment==='end'));

  const fields=await about.locator('dl > div').evaluateAll(items=>Object.fromEntries(items.map(row=>[
   row.querySelector('dt').textContent, row.querySelector('dd').textContent,
  ])));
  assert.equal(fields['平台'],undefined);
  assert.equal(fields['版本'],platform==='android'?'Android · 0.1.2':'Windows · 0.2.1');
  assert.equal(fields['构建号'],platform==='android'?'1002':undefined);
  assert.equal(fields['构建时间'],'2026-12-10 02:13');
  assert.equal(fields['构建基准'],'a'.repeat(40));
  assert.equal(fields['源码状态'],undefined);
  assert.equal(await about.getByText('南枫智投',{exact:true}).count(),1);
  assert.equal(fields['版权所有'],'© 2026 席瑞');
  const project=about.getByRole('link',{name:/GitHub/});
  assert.equal(await project.getAttribute('href'),'https://github.com/nanzhufeng/nanfeng-zhitou');
  assert.equal(await project.getAttribute('target'),'_blank');
  assert.equal(fields['源码与更新'],'GitHub · nanzhufeng/nanfeng-zhitou');
  const typography=await about.locator('dl > div').evaluateAll(rows=>Object.fromEntries(rows.map(row=>{
   const value=row.querySelector('dd');
   const text=value.querySelector('code,a,time')??value;
   const style=getComputedStyle(text),range=document.createRange();
   range.selectNodeContents(text);
   return [row.querySelector('dt').textContent,{
    lines:new Set([...range.getClientRects()].map(rect=>Math.round(rect.top))).size,size:parseFloat(style.fontSize),family:style.fontFamily,
    clipped:text.scrollWidth>text.clientWidth+1,
    lineWidth:range.getBoundingClientRect().width,availableWidth:text.clientWidth,
   }];
  })));
  for(const key of ['构建基准','源码与更新']){
   assert.equal(typography[key].lines,1,JSON.stringify({width,key,row:typography[key]}));
   if(width>=413||key==='源码与更新')assert.equal(typography[key].clipped,false,JSON.stringify({width,key,row:typography[key]}));
  }
  assert.ok(typography['构建基准'].size<typography['版本'].size);
  const repository=typography['源码与更新'];
  assert.ok(repository.size>typography['构建基准'].size&&repository.size>=(width>=413?14:11.5),JSON.stringify({width,repository}));
  for(const key of ['版本','构建时间'])assert.doesNotMatch(typography[key].family,/Nanfeng Numeric/);
  const cdp=await page.context().newCDPSession(page);
  await cdp.send('DOM.enable');await cdp.send('CSS.enable');await page.evaluate(()=>document.fonts.ready);
  const {root:{nodeId}}=await cdp.send('DOM.getDocument');
  const timeNode=await cdp.send('DOM.querySelector',{nodeId,selector:'.workspace-about time'});
  const {fonts}=await cdp.send('CSS.getPlatformFontsForNode',timeNode);
  assert.ok(fonts.length>0&&fonts.every(font=>!/DIN/i.test(font.familyName)),JSON.stringify(fonts));
  await cdp.detach();
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);

  assert.equal(await page.getByRole('button',{name:'本机诊断',exact:true}).count(),0);
  await about.getByRole('button',{name:'返回设置',exact:true}).click();
  const aboutEntry=page.getByRole('button',{name:'关于',exact:true});
  await aboutEntry.waitFor();
  assert.equal(await aboutEntry.evaluate(element=>element===document.activeElement),true);
  assert.deepEqual(pageErrors,[]);
  receipts.push({width,height,platform,aboutMetadata:true,repositoryLink:true,directAboutWithNoOtherEntries:true,typography,renderedDateFonts:fonts.map(font=>font.familyName)});
  await page.close();
 }
 const result=JSON.stringify(receipts,null,2)+'\n';
 if(process.env.NANFENG_ABOUT_REPORT)writeFileSync(process.env.NANFENG_ABOUT_REPORT,result);
 else process.stdout.write(result);
}finally{await browser?.close();await server.close()}
