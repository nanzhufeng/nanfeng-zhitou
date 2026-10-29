import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {createServer} from 'vite';

const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
after(async()=>server.close());

test('saved research can be filtered by a source actually linked to its evidence',async()=>{
 const {buildResearchStudyIndex,filterResearchStudies}=await server.ssrLoadModule('/src/researchStudyIndex.ts');
 const id=n=>n.toString(16).padStart(32,'0');
 const candidate=(study,evidence,title,ms)=>({kind:'candidate',fact:{id:id(study+100),thesis_id:id(study),branch:'main',title,created_ms:ms,evidence:[{anchor:{evidence_id:id(evidence)},stance:'support'}]}});
 const facts=[
  {kind:'evidence',fact:{id:id(11),source:{url:'https://example.test/report-a'}}},
  {kind:'evidence',fact:{id:id(12),source:{archive:'local-report-b'}}},
  {kind:'original',fact:{id:id(13),canonical_source:{url:'https://example.test/unlinked'}}},
  candidate(1,11,'Revenue thesis',100),candidate(2,12,'Cost thesis',200),
 ];
 const index=buildResearchStudyIndex(facts);
 assert.deepEqual(index.sources.map(row=>row.key),['archive:local-report-b','url:https://example.test/report-a']);
 assert.deepEqual(filterResearchStudies(index.studies,'','url:https://example.test/report-a').map(row=>row.title),['Revenue thesis']);
 assert.deepEqual(filterResearchStudies(index.studies,'cost','').map(row=>row.title),['Cost thesis']);
 assert.deepEqual(filterResearchStudies(index.studies,'cost','url:https://example.test/report-a'),[]);
 assert.deepEqual(filterResearchStudies(index.studies,'','').map(row=>row.title),['Cost thesis','Revenue thesis']);
 assert.deepEqual(index.studies.find(row=>row.title==='Revenue thesis').evidenceIds,[id(11)],'the selected study retains its exact cited evidence ID');
 assert.deepEqual(index.studies.find(row=>row.title==='Cost thesis').evidenceIds,[id(12)],'a different study cannot inherit the first source');
});

test('historical frozen citation remains searchable without claiming current source verification',async()=>{
 const {buildResearchStudyIndex,filterResearchStudies}=await server.ssrLoadModule('/src/researchStudyIndex.ts');
 const id=n=>n.toString(16).padStart(32,'0');
 const facts=[
  {kind:'evidence',fact:{id:id(1),source:{url:'https://example.test/old'}}},
  {kind:'evidence',fact:{id:id(2),source:{url:'https://example.test/new'}}},
  {kind:'publication',fact:{id:id(3),version:1,confirmed_ms:100,frozen_candidate:{thesis_id:id(9),branch:'main',title:'Original thesis',evidence:[{anchor:{evidence_id:id(1)},stance:'support'}]}}},
  {kind:'publication',fact:{id:id(4),version:2,confirmed_ms:200,frozen_candidate:{thesis_id:id(9),branch:'main',title:'Revised thesis',evidence:[{anchor:{evidence_id:id(2)},stance:'support'}]}}},
 ];
 const index=buildResearchStudyIndex(facts);
 assert.equal(index.studies.length,1);
 assert.equal(index.studies[0].title,'Revised thesis');
 assert.deepEqual(index.studies[0].sourceKeys,['url:https://example.test/new','url:https://example.test/old']);
 assert.deepEqual(index.studies[0].evidenceIds,[id(1),id(2)],'historical citations remain explicit after a newer publication');
 assert.equal(filterResearchStudies(index.studies,'','url:https://example.test/old').length,1);
});
