import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {fileURLToPath} from 'node:url';
import {mkdirSync,writeFileSync} from 'node:fs';
const out=process.env.NF_WATCHLIST_QA_OUT;assert.ok(out,'NF_WATCHLIST_QA_OUT must name a fresh explicit QA output directory');mkdirSync(out,{recursive:true});
import {createServer} from 'vite';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??'/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json'),{chromium}=require('playwright');
const nameCases=[
 {id:'CEG',symbol:'CEG',venue:'US',name:'Constellation Energy',short:'星座能源'},
 {id:'QQQ',symbol:'QQQ',venue:'US',name:'纳斯达克100指数ETF',short:'纳指100ETF'},
 {id:'QQQM',symbol:'QQQM',venue:'US',name:'纳斯达克100指数ETF-Invesco',short:'纳指100ETF'},
 {id:'SPY',symbol:'SPY',venue:'US',name:'标普500 ETF-SPDR',short:'标普500ETF'},
 {id:'SGOV',symbol:'SGOV',venue:'US',name:'0-3月国库券债券ETF-iShares',short:'0–3月美债ETF'},
 {id:'BIL',symbol:'BIL',venue:'US',name:'美国国债1-3月ETF-SPDR',short:'1–3月美债ETF'},
 {id:'CUSTOM',symbol:'CEG',venue:'US',name:'我的自选备注',short:'我的自选备注'},
 {id:'LONG',symbol:'LONG',venue:'US',name:'名称特别长的测试证券完整名称需要保留'},
 {id:'UNBROKEN',symbol:'UNBROKEN',venue:'US',name:'SyntheticUnbrokenSecurityNameForExpandedWatchlistWrapping'},
];
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {PreviewShell} from '/design/PreviewShell.tsx';import {WatchlistPageView} from '/src/WatchlistPageView.tsx';import '/src/workspace-clear-controls.css';
const root=createRoot(document.getElementById('root'));
const nameRows=${JSON.stringify(nameCases)}.map(({id,symbol,name,venue})=>{
 const kind=['QQQ','QQQM','SPY','SGOV','BIL'].includes(symbol)?'etf':'stock';
 return {id,name,symbol,kind,subtitle:symbol+' · 美股',declaration:{id,symbol,name,venue,kind,currency:'USD'},onOpen:()=>{}};
});
window.show=(session,label,change,daily='-2.23%')=>root.render(React.createElement(PreviewShell,{page:'watchlist'},React.createElement(WatchlistPageView,{market:'全部',onMarket:()=>{},managing:false,onManage:()=>{},onAdd:()=>{},active:false,rows:[
 {id:'MSFT',name:'微软',symbol:'MSFT',subtitle:'MSFT · US',price:'521.08',change:daily,direction:'down',extended:session?{session,label,change}:undefined,onOpen:()=>{}},
 {id:'HK',name:'腾讯控股',symbol:'00700',subtitle:'00700 · HK',price:'600.00',change:'+1.50%',direction:'up',onOpen:()=>{}},
 ...(location.search?nameRows:[])
]})));
window.show('pre','盘前','-0.48%');`;
const plugin={name:'watchlist-session-check',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/watchlist-session-check'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@session-check.js"></script>'));});},resolveId(id){if(id==='/@session-check.js')return '\0session-check';},load(id){if(id==='\0session-check')return entry;}};
const server=await createServer({root:fileURLToPath(new URL('..',import.meta.url)),plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
const dailyFitOnly=process.argv.includes('--daily-change-fit');
const sizes=dailyFitOnly?[[320,740],[360,896],[413,896],[600,896],[601,896],[814,898],[1200,900]]:[[360,896],[413,896],[600,896],[814,839],[842,900]];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});
 for(const [width,height] of sizes){const page=await browser.newPage({viewport:{width,height},deviceScaleFactor:2});const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/watchlist-session-check${dailyFitOnly?'?daily-fit':''}`);
  await page.waitForFunction(()=>typeof window.show==='function');
  if(dailyFitOnly){
   const pill=page.locator('[data-security-id="MSFT"] .watchlist-change-pill');
   for(const daily of ['+3%','0.00%','-2.23%','+12.34%','-100.00%','+1250.51%']){
    await page.evaluate(daily=>window.show('post','盘后','+0.12%',daily),daily);
    await page.getByLabel('日涨跌幅 '+daily,{exact:true}).waitFor();
    const geometry=await pill.evaluate(el=>{
     const value=el.querySelector('.watchlist-change-value');
     const style=getComputedStyle(value),box=el.getBoundingClientRect();
     const range=document.createRange();range.selectNodeContents(value);
     const text=range.getBoundingClientRect();
     const canvas=document.createElement('canvas').getContext('2d');
     canvas.font=`${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
     const glyph=canvas.measureText('0123456789');
     const extended=el.parentElement.querySelector('.watchlist-extended-change');
     const extension=extended.getBoundingClientRect();
     return {height:box.height,inkRatio:(glyph.actualBoundingBoxAscent+glyph.actualBoundingBoxDescent)/box.height,
      textWidth:text.width,room:box.width,contained:text.left>=box.left&&text.right<=box.right,
      noOverflow:document.documentElement.scrollWidth<=innerWidth,
      extendedFont:getComputedStyle(extended).fontSize,extendedBelow:extension.top>=box.bottom};
    });
    results.push({width,daily,...geometry});
    assert.ok(geometry.contained&&geometry.noOverflow,JSON.stringify({width,daily,geometry}));
    assert.equal(geometry.extendedFont,'12px');
    assert.ok(geometry.extendedBelow);
    const expectedWidth=width<=600?68:Math.min(131,Math.max(84,width*.1003));
    const expectedHeight=width<=600?26.4:Math.min(17,Math.max(13,width*.01225))*1.2+Math.min(9,Math.max(6,width*.0069))*2;
    assert.ok(Math.abs(geometry.room-expectedWidth)<.12,JSON.stringify({width,expectedWidth,geometry}));
    assert.ok(Math.abs(geometry.height-expectedHeight)<.12,JSON.stringify({width,expectedHeight,geometry}));
    assert.ok(geometry.inkRatio<=.82,JSON.stringify({width,daily,geometry}));
    if(daily==='+3%'&&width>=814)assert.ok(geometry.inkRatio>=.7,JSON.stringify({width,daily,geometry}));
   }
   for(const {id,symbol,name,short} of nameCases){
    const row=page.locator(`[data-security-id="${id}"]`);
    const title=row.locator('.watchlist-company-copy strong');
    const compact=width<=600;
    assert.equal(await title.innerText(),compact?(short??name):name,`${id} at ${width}px`);
    assert.equal(await title.getAttribute('title'),name);
    assert.equal(await row.getAttribute('aria-label'),`查看 ${symbol} · ${name}`);
    assert.equal(await row.locator('small').innerText(),`${symbol} · 美股`);
    const layout=await title.evaluate(element=>{
     const style=getComputedStyle(element);
     return {overflow:style.textOverflow,wrap:style.whiteSpace,
      clipped:element.scrollWidth>element.clientWidth+1||element.scrollHeight>element.clientHeight+1,
      multiline:element.clientHeight>parseFloat(style.lineHeight)+1};
    });
    assert.equal(layout.overflow,compact?'ellipsis':'clip');
    assert.equal(layout.wrap,compact?'nowrap':'normal');
    if(!compact||short)assert.equal(layout.clipped,false,`${id} clips at ${width}px`);
    else if(width===413)assert.equal(layout.clipped,true);
    if(width===814&&id==='UNBROKEN')assert.ok(layout.multiline);
   }
   if(width===814){
    const title=page.locator('[data-security-id="QQQM"] .watchlist-company-copy strong');
    await page.setViewportSize({width:413,height:896});
    assert.equal(await title.innerText(),'纳指100ETF');
    await page.setViewportSize({width,height});
    assert.equal(await title.innerText(),'纳斯达克100指数ETF-Invesco');
   }
   assert.deepEqual(errors,[]);
   await page.close();
   continue;
  }
await page.evaluate(()=>window.show(null,'',''));await page.waitForFunction(()=>!document.querySelector('.watchlist-extended-change'));const regularMetrics=()=>page.locator('[data-security-id="MSFT"] .watchlist-change-pill').evaluate(el=>{const s=getComputedStyle(el);return{fontSize:s.fontSize,color:s.color,background:s.backgroundColor,padding:s.padding,borderRadius:s.borderRadius,width:s.width,text:el.textContent,icons:el.querySelectorAll('svg').length}});const originalRegular=await regularMetrics();const search=page.getByRole('button',{name:'打开证券搜索',exact:true});await search.focus();const focus=await search.evaluate(el=>{const s=getComputedStyle(el);return {focusVisible:el.matches(':focus-visible'),outline:s.outlineWidth,shadow:s.boxShadow,border:s.borderTopWidth,color:s.color,background:s.backgroundColor}});assert.ok(focus.focusVisible,'keyboard focus is actually active');assert.equal(focus.outline,'0px','search icon never gets a gray/black focus outline');assert.equal(focus.shadow,'none','search icon has no ring shadow');assert.equal(focus.border,'0px','search icon has no resting border');assert.notEqual(focus.background,'rgba(0, 0, 0, 0)','keyboard focus remains visible through soft fill');if(width===413)await page.screenshot({path:out+'/413-search-focus.png'});await search.evaluate(el=>el.blur());
  for(const args of [['pre','盘前','-0.48%'],['post','盘后','+0.12%'],['overnight','夜盘','—'],['post','盘后','+0.30%']]){await page.evaluate(args=>window.show(...args),args);await page.getByLabel(`${args[1]}涨跌幅 ${args[2]}`,{exact:true}).waitFor();assert.equal(await page.locator('.watchlist-extended-change').count(),1);const metrics=await page.locator('[data-security-id="MSFT"]').evaluate(row=>{const pill=row.querySelector('.watchlist-change-pill'),group=row.querySelector('.watchlist-extended-change'),icon=group.querySelector('.watchlist-session-badge'),a=pill.getBoundingClientRect(),b=group.getBoundingClientRect(),c=row.getBoundingClientRect(),i=icon.getBoundingClientRect(),range=document.createRange();range.selectNodeContents(group);const amount=[...group.childNodes].find(n=>n.nodeType===Node.TEXT_NODE&&n.textContent.trim());range.selectNode(amount);const x=range.getBoundingClientRect();const labelRange=document.createRange();labelRange.selectNodeContents(icon);const glyph=labelRange.getBoundingClientRect();const gap=i.left-x.right,centerDelta=Math.abs((a.left+a.right-b.left-b.right)/2);return {text:group.textContent.trim(),glyphInsets:{top:glyph.top-i.top,bottom:i.bottom-glyph.bottom,left:glyph.left-i.left,right:i.right-glyph.right},glyphCenterDelta:Math.abs((glyph.top+glyph.bottom-i.top-i.bottom)/2),gap,centerDelta,compact:gap>=2&&gap<=6,centered:centerDelta<=1,amountFont:parseFloat(getComputedStyle(group).fontSize),badgeFont:parseFloat(getComputedStyle(icon).fontSize),badgeRadius:parseFloat(getComputedStyle(icon).borderRadius),badgeWeight:getComputedStyle(icon).fontWeight,badgeBorder:getComputedStyle(icon).borderTopWidth,badgeShadow:getComputedStyle(icon).boxShadow,badgeBackground:getComputedStyle(icon).backgroundColor,badgeColor:getComputedStyle(icon).color,iconWidth:i.width,iconHeight:i.height,regularFont:parseFloat(getComputedStyle(pill).fontSize),badgeGraphic:!!pill.querySelector('svg'),sessionGraphic:!!icon,below:b.top>=a.bottom,right:b.right<=c.right+1,bottom:b.bottom<=c.bottom+1,overflow:document.documentElement.scrollWidth>innerWidth}});results.push({width,args,metrics});writeFileSync(out+'/text-geometry.json',JSON.stringify(results,null,2));assert.ok(Object.values(metrics.glyphInsets).every(v=>v>=0.75),'Chinese label must have clear internal breathing room on every edge: '+JSON.stringify(metrics));assert.ok(metrics.glyphCenterDelta<=0.5,'Chinese label vertically centered inside its own rounded box');assert.equal(metrics.text,args[2]+args[1],'retain the visible Chinese phase label beside its percentage');assert.ok(metrics.badgeFont===8&&metrics.badgeFont<metrics.amountFont,'the Chinese badge font must be smaller than the percentage');assert.equal(metrics.badgeRadius,3,'small tags keep proportionate rounded corners');assert.equal(metrics.badgeWeight,'400','small label has normal weight');assert.equal(metrics.badgeBorder,'0px','no browser-rounded hard border');assert.match(metrics.badgeShadow,/0\.5px/,'Chinese phase badge has a half-pixel inset hairline');assert.notEqual(metrics.badgeBackground,'rgba(0, 0, 0, 0)','phase badge has its own tinted background');assert.ok(metrics.compact,'the percentage and Chinese phase badge stay together: '+JSON.stringify(metrics));assert.ok(metrics.centered,'center the percentage and Chinese badge together below the regular badge');assert.ok(!metrics.badgeGraphic&&metrics.sessionGraphic,'only extended session has its own phase badge');assert.deepEqual(await regularMetrics(),originalRegular,'the normal daily information must keep its original size, solid color, geometry and value');assert.ok(metrics.below&&metrics.right&&metrics.bottom&&!metrics.overflow);}
  if(width===413){for(const args of [['pre','盘前','-0.48%'],['post','盘后','+0.30%'],['overnight','夜盘','+0.16%']]){await page.evaluate(args=>window.show(...args),args);await page.getByLabel(`${args[1]}涨跌幅 ${args[2]}`,{exact:true}).waitFor();await page.screenshot({path:`${out}/${width}-${args[0]}.png`});}}else{await page.evaluate(()=>window.show('post','盘后','+0.30%'));await page.getByLabel('盘后涨跌幅 +0.30%',{exact:true}).waitFor();await page.screenshot({path:`${out}/${width}.png`});}assert.deepEqual(errors,[]);await page.close();
 }if(dailyFitOnly){writeFileSync(out+'/daily-change-fit.json',JSON.stringify(results,null,2));console.log(`PASS ${results.length} daily-change measurements and ${sizes.length*nameCases.length} watchlist name checks, including live folding`);}
 else console.log('PASS: Chinese phase labels in smaller colored outlined badges, original regular badge unchanged, centered and contained at all five widths');
}finally{await browser?.close();await server.close();}
