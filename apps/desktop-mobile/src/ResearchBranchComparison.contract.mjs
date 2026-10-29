import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {createServer} from 'vite';

test('frozen branch comparison reports differences without presenting a merged or winning thesis',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {ResearchBranchComparison}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
  const comparison={as_of_ms:100,left:{version:1,frozen_candidate:{branch:'base',title:'Base'}},right:{version:1,frozen_candidate:{branch:'bull',title:'Bull'}},differences:{title_changed:true,body_changed:true,horizon_changed:false,evidence_set_changed:true,left_only_assumptions:['成本压力'],right_only_assumptions:['增长兑现'],left_only_evidence:[],right_only_evidence:[]}};
  const before=JSON.stringify(comparison);
  const html=renderToStaticMarkup(createElement(ResearchBranchComparison,{comparison}));
  assert.match(html,/base · v1 ↔ bull · v1/);
  assert.match(html,/标题不同 · 正文不同 · 期限相同 · 证据集不同/);
  assert.match(html,/仅左侧假设：成本压力/);
  assert.match(html,/仅右侧假设：增长兑现/);
  assert.match(html,/不会合并、发布、选择结论或改写历史/);
  assert.equal(JSON.stringify(comparison),before);
 }finally{await server.close();}
});

test('an equal frozen comparison remains explicit rather than implying no research risk',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {ResearchBranchComparison}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
  const html=renderToStaticMarkup(createElement(ResearchBranchComparison,{comparison:{as_of_ms:100,left:{version:2,frozen_candidate:{branch:'base',title:'Base'}},right:{version:3,frozen_candidate:{branch:'bear',title:'Bear'}},differences:{title_changed:false,body_changed:false,horizon_changed:false,evidence_set_changed:false,left_only_assumptions:[],right_only_assumptions:[],left_only_evidence:[],right_only_evidence:[]}}}));
  assert.match(html,/标题相同 · 正文相同 · 期限相同 · 证据集相同/);
  assert.match(html,/仅左侧假设：无/);
  assert.match(html,/仅右侧假设：无/);
  assert.match(html,/只读差异/);
 }finally{await server.close();}
});
