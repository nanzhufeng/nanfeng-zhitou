import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {createServer} from 'vite';

test('source summary preserves backend counts, uncertainty and pending evidence',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {ResearchEvidenceSummary}=await server.ssrLoadModule('/src/ResearchEvidenceSummary.tsx');
  const row={publication_id:'original-version',evidence_links:3,independent_reports:1,support_links:1,counter_links:1,neutral_links:1};
  const before=JSON.stringify(row);
  const html=renderToStaticMarkup(createElement(ResearchEvidenceSummary,{sets:[row],pending:['new-evidence']}));
  assert.match(html,/证据引用 3 条 · 登记原报告来源 1 组/);
  assert.match(html,/支持 1 条 · 反证 1 条 · 中性 1 条/);
  assert.match(html,/original-version/);
  assert.match(html,/new-evidence/);
  assert.match(html,/不会自动改写原判断/);
  assert.match(html,/不代表来源已经外部核实/);
  assert.equal(JSON.stringify(row),before);
 }finally{await server.close();}
});

test('unpublished and no-pending states do not claim a complete evidence search',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {ResearchEvidenceSummary}=await server.ssrLoadModule('/src/ResearchEvidenceSummary.tsx');
  const html=renderToStaticMarkup(createElement(ResearchEvidenceSummary,{sets:[],pending:[]}));
  assert.match(html,/尚无正式发布版本的证据统计/);
  assert.match(html,/候选未作为正式判断计入/);
  assert.match(html,/不代表不存在外部新资料/);
 }finally{await server.close();}
});
