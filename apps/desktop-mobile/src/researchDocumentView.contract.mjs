import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {createServer} from 'vite';
test('document view marks exact bytes and never renders source markup as HTML',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {ResearchDocumentBody}=await server.ssrLoadModule('/src/ResearchDocumentPreview.tsx');
  const fact={id:'evidence-id',kind:'public_fact',source:{url:'https://example.invalid/source'},document:[...new TextEncoder().encode('甲乙<script>alert(1)</script>')],locator:{byte_start:3,byte_end:6,label:'原句'}};
  const html=renderToStaticMarkup(createElement(ResearchDocumentBody,{kind:'evidence',fact}));
  assert.match(html,/<mark>乙<\/mark>/);assert.match(html,/字节 \[3, 6\)/);
  assert.match(html,/&lt;script&gt;/);assert(!html.includes('<script>'));
  assert(!html.includes('href='));assert.match(html,/不访问外部网址/);
  const derived=renderToStaticMarkup(createElement(ResearchDocumentBody,{kind:'evidence',fact:{...fact,archive_text_reference:{original_sha256:'1'.repeat(64),parser_version:'pdfjs-6.3.289-text-layer-v1',format:'pdf',positions:[{number:2,byte_start:0,byte_end:31}]}}}));
  assert.match(derived,/aria-label="派生文字层来源"/);assert.match(derived,/PDF页 2 \[0, 31\)/);assert.match(derived,/不是原二进制偏移/);assert.match(derived,/<mark>乙<\/mark>/);
  const correction=renderToStaticMarkup(createElement(ResearchDocumentBody,{kind:'evidence',fact:{...fact,supersedes:'previous-evidence'}}));
  assert.match(correction,/纠错关联：previous-evidence/);
  assert.match(correction,/旧证据与旧研究引用保留/);
  const bad=renderToStaticMarkup(createElement(ResearchDocumentBody,{kind:'evidence',fact:{...fact,locator:{byte_start:1,byte_end:3,label:'split'}}}));
  assert.match(bad,/切断UTF-8字符/);assert(!bad.includes('<mark>'));
 }finally{await server.close();}
});
