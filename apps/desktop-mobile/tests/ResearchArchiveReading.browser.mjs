import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
import {pdfFixture} from '../src/researchPdfFixture.mjs';
import {crc32} from '../src/researchDocx.ts';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const scan=JSON.parse(readFileSync('../../.runtime/g11-scan-archive-native-snapshots.json','utf8'))[0].original;
const png=[...readFileSync('../../.runtime/g11-synthetic-research.png')],pdf=[...pdfFixture()];
// Minimal, stored OPC package; no external source or application service.
function wordFixture(){
 const entries=[['[Content_Types].xml','<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>'],['_rels/.rels','<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>'],['word/document.xml','<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>合成归档报告</w:t></w:r></w:p><w:p><w:r><w:t>利润与风险，保留原文。</w:t></w:r></w:p></w:body></w:document>']];
 const parts=[],central=[];let offset=0;
 for(const [name,text] of entries){const data=Buffer.from(text),n=Buffer.from(name),crc=crc32(data),local=Buffer.alloc(30),dir=Buffer.alloc(46);local.writeUInt32LE(0x04034b50);local.writeUInt16LE(20,4);local.writeUInt32LE(crc,14);local.writeUInt32LE(data.length,18);local.writeUInt32LE(data.length,22);local.writeUInt16LE(n.length,26);parts.push(local,n,data);dir.writeUInt32LE(0x02014b50);dir.writeUInt16LE(20,6);dir.writeUInt32LE(crc,16);dir.writeUInt32LE(data.length,20);dir.writeUInt32LE(data.length,24);dir.writeUInt16LE(n.length,28);dir.writeUInt32LE(offset,42);central.push(dir,n);offset+=local.length+n.length+data.length;}
 const dir=Buffer.concat(central),end=Buffer.alloc(22);end.writeUInt32LE(0x06054b50);end.writeUInt16LE(entries.length,8);end.writeUInt16LE(entries.length,10);end.writeUInt32LE(dir.length,12);end.writeUInt32LE(offset,16);return [...Buffer.concat([...parts,dir,end])];
}
const docx=wordFixture();

const hash=bytes=>createHash('sha256').update(Buffer.from(bytes)).digest('hex');
const source=archive=>({archive}),common={id:'7'.repeat(32),published_ms:1,collected_ms:2,canonical_source:source('独立布局核对档案')};
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {ResearchReader} from '/src/ResearchReader.tsx';import {WorkspaceSectionTabs} from '/src/WorkspaceSectionTabs.tsx';import {extractPdf} from '/src/researchPdf.ts';import {extractDocx} from '/src/researchDocx.ts';import '/src/styles.css';import '/src/compact-navigation.css';import '/src/InvestmentWorkspace.tsx';
const common=${JSON.stringify(common)},scan=${JSON.stringify(scan)},png=${JSON.stringify(png)},pdf=${JSON.stringify(pdf)},docx=${JSON.stringify(docx)};
const text='合成原图',digest=async bytes=>[...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))].map(b=>b.toString(16).padStart(2,'0')).join('');
const image={...common,document:png,document_sha256:'${hash(png)}',archive_extraction:{format:'png',parser_version:'windows-media-ocr-png-v1',text,text_sha256:await digest(new TextEncoder().encode(text)),paragraphs:[{number:1,byte_start:0,byte_end:new TextEncoder().encode(text).length}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:true,words:[{line:1,text,bounds:[10,10,300,100]}]}}};
const originalPdf={...common,document:pdf,document_sha256:'${hash(pdf)}',archive_extraction:await extractPdf(Uint8Array.from(pdf))};
const word={...common,document:docx,document_sha256:'${hash(docx)}',archive_extraction:await extractDocx(Uint8Array.from(docx))};const facts={scan,image,pdf:originalPdf,docx:word};window.originalFacts=facts;
const choices=[['scan','扫描PDF'],['image','图片文字'],['pdf','PDF文字层'],['docx','文档正文']];function App(){const [kind,setKind]=React.useState('scan'),h=React.createElement;return h('div',{className:'investment-workspace workspace-product','data-page':'research'},h('main',{className:'investment-main',style:{height:'100dvh',overflow:'auto'}},h('section',{className:'confirmed-research-page'},h(WorkspaceSectionTabs,{label:'归档资料核对',items:choices.map(([,label])=>label),value:choices.find(([key])=>key===kind)[1],onChange:label=>setKind(choices.find(([,text])=>text===label)[0])}),h('div',{className:'ordinary-research-detail workspace-form-layout'},h(ResearchReader,{key:kind,view:{facts:[{kind:'original',fact:facts[kind]}],report:{publications:[],decisions:[]}},onEdit:()=>{}})))))};createRoot(document.getElementById('root')).render(React.createElement(App));`;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'archive-reading-check',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/archive-reading')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/@archive-reading.jsx"></script></body></html>'));});},resolveId(id){if(id==='/@archive-reading.jsx')return '\0archive-reading.jsx'},load(id){if(id==='\0archive-reading.jsx')return entry}}]});
let browser;const receipts=[],folder='../../.runtime/ui-implementation-20261014/';
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/archive-reading`);
  for(const kind of ['scan','image','pdf','docx']){
   await page.getByRole('navigation',{name:'归档资料核对'}).getByRole('button',{name:{scan:'扫描PDF',image:'图片文字',pdf:'PDF文字层',docx:'文档正文'}[kind],exact:true}).click();
   await page.getByRole('navigation',{name:'研究阅读章节'}).getByRole('button',{name:'原文',exact:true}).click();
   const metadata=page.locator('.research-archive-metadata');await metadata.waitFor();
   assert.equal(await metadata.evaluate(e=>e.open),false);
   const body=page.locator('.research-document-body');
   const before=await body.locator('pre').allTextContents();assert.ok(before.length,kind);
   await metadata.locator(':scope > summary').click();
   const fields=await metadata.locator('.workspace-record-fields').evaluate(e=>({columns:getComputedStyle(e).gridTemplateColumns.split(' ').length,rows:Object.fromEntries([...e.children].map(row=>[row.querySelector('dt').textContent,row.querySelector('dd').textContent])),overflow:e.scrollWidth>e.clientWidth+1}));
   assert.equal(fields.columns,width>600?2:1);assert.equal(fields.overflow,false);
   const archiveSurface=await metadata.locator('..').evaluate(e=>({border:getComputedStyle(e).borderTopWidth,padding:getComputedStyle(e).paddingLeft}));assert.deepEqual(archiveSurface,{border:'0px',padding:'0px'},'original reader context avoids nested archive cards');
   const expected=await page.evaluate(k=>window.originalFacts[k],kind);
   assert.equal(fields.rows[kind==='scan'?'原PDF校验值（SHA-256）':'原件校验值（SHA-256）'],expected.document_sha256);
   assert.equal(fields.rows['提取版本'],expected.archive_extraction.parser_version);
   assert.deepEqual(await body.locator('pre').allTextContents(),before,'metadata expansion never rewrites source text');
   await metadata.scrollIntoViewIfNeeded();await page.screenshot({path:folder+`archive-reading-${kind}-${screen}.png`});
   await metadata.locator(':scope > summary').click();assert.deepEqual(await body.locator('pre').allTextContents(),before);
   if(kind==='scan'){
    assert.doesNotMatch(await body.innerText(),/text_layer|ocr_text|ocr_complete_empty|orientation_pending/);
    const select=page.getByRole('combobox',{name:'扫描PDF核对页'});await select.selectOption('1');
    const pageRegion=page.getByRole('region',{name:'扫描PDF页 1',exact:true});await pageRegion.waitFor();
    await pageRegion.locator('img').first().waitFor();assert.equal(await pageRegion.locator('img').count()>0,true);
    await select.selectOption('0');assert.equal(await pageRegion.count(),0);
   }
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,`${screen}/${kind} page overflow`);
   assert.deepEqual(await page.evaluate(k=>window.originalFacts[k],kind),expected,'reading and page selection retain exact original extraction');
   receipts.push({screen,kind,columns:fields.columns,metadataExact:true,bodyPreserved:true});
  }
  assert.deepEqual(errors,[]);await page.close();
 }
 writeFileSync(folder+'archive-reading-browser.json',JSON.stringify({checks:receipts.length,receipts},null,2));console.log(JSON.stringify({checks:receipts.length,viewports:2,sourceBytesChanged:false,engineInvocations:0}));
}finally{await browser?.close();await server.close()}
