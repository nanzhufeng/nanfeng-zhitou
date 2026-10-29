import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createServer} from 'vite';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
let ResearchCandidateForm;
try{({ResearchCandidateForm}=await server.ssrLoadModule('/src/ResearchCandidateForm.tsx'));}catch(error){await server.close();throw error;}
after(async()=>{await server.close();});
test('candidate rendering selects no evidence and exposes all required research sections without publishing',()=>{
 const html=renderToStaticMarkup(createElement(ResearchCandidateForm,{scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},thesisId:'5'.repeat(32),branch:'main',facts:[{kind:'evidence',fact:{id:'4'.repeat(32),title:'<script>source</script>'}}],disabled:false,onPrepared(){throw Error('render must not prepare');},onEdit(){throw Error('render must not edit');}}));
 for(const label of ['价值驱动','关键假设','风险','失效条件','催化剂','监控指标'])assert.match(html,new RegExp('aria-label="候选'+label+'"'));
 assert.match(html,/value="" selected="">不引用/);
 assert.match(html,/disabled="">生成研究候选待核对内容/);
  assert.match(html,/不自动选择证据或发布/);
  for(const company of ['Microsoft','NVIDIA','Alphabet','Amazon','TSMC','Apple','Tesla'])assert.match(html,new RegExp('>'+company+'<'));
  assert.match(html,/仅填监控指标/);
  assert.match(html,/不含数值、多空结论、估值或操作建议/);
 assert.doesNotMatch(html,/<script\b|<a\b/);
});

test('reassessment shows the exact current branch base version rather than another branch',()=>{
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},thesisId='5'.repeat(32);
 const facts=[{kind:'publication',fact:{id:'base-version',version:2,frozen_candidate:{scope,thesis_id:thesisId,branch:'main'}}},{kind:'publication',fact:{id:'other-branch',version:9,frozen_candidate:{scope,thesis_id:thesisId,branch:'bull'}}}];
 const html=renderToStaticMarkup(createElement(ResearchCandidateForm,{scope,thesisId,branch:'main',facts,disabled:false,onPrepared(){},onEdit(){}}));
 assert.match(html,/衔接正式版本 2 · base-version/);
 assert.doesNotMatch(html,/other-branch/);
});
