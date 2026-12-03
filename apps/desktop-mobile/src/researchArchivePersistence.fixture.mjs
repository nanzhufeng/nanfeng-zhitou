// Freeze/recheck the production DOCX parser result used by the native process contract.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createServer} from 'vite';
import {Window} from 'happy-dom';
const root=new URL('../../../tests/fixtures/research-archive/',import.meta.url);
const server=await createServer({server:{middlewareMode:true},appType:'custom'});
const window=new Window();globalThis.DOMParser=window.DOMParser;
try{
 const {extractDocx,sha256}=await server.ssrLoadModule('/src/researchDocx.ts');
 const raw=readFileSync(new URL('reviewed-document.docx',root));
 const extraction=await extractDocx(raw);
 assert.equal(extraction.text,'合成研究原件：收入 120 USD。\n反证：成本增加；尚待核对。');
 assert.equal(extraction.paragraphs.length,2);
 const output=new URL('reviewed-document-extraction.json',root);
 if(process.argv.includes('--freeze'))writeFileSync(output,JSON.stringify(extraction,null,2)+'\n');
 else assert.deepEqual(extraction,JSON.parse(readFileSync(output,'utf8')));
 console.log(JSON.stringify({real_docx_parser:true,synthetic_document:true,raw_sha256:await sha256(raw),text_sha256:extraction.text_sha256,paragraphs:extraction.paragraphs}));
}finally{await server.close();await window.happyDOM.close()}
