import assert from 'node:assert/strict';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {createServer} from 'vite';

const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
try{
 const {ResearchStudySources}=await server.ssrLoadModule('/src/ResearchStudySources.tsx');
 const id=n=>n.toString(16).padStart(32,'0');
 const scope={owner:id(50),catalog:id(51),entity:id(52)};
 const study={thesisId:id(1),branch:'main',title:'Revenue thesis',modifiedMs:200,sourceKeys:['archive:report-a'],evidenceIds:[id(11)]};
 const original=(number,name)=>({kind:'original',fact:{id:id(number),scope,canonical_source:{archive:name},document:[65],document_sha256:'a'.repeat(64),published_ms:100,collected_ms:110}});
 const evidence={kind:'evidence',fact:{id:id(11),scope,original_report_id:id(21),source:{archive:'report-a'},title:'Revenue line',document:[65],document_sha256:'a'.repeat(64),locator:{label:'page 1',byte_start:0,byte_end:1},published_ms:100,collected_ms:110}};
 const html=renderToStaticMarkup(createElement(ResearchStudySources,{study,scope,facts:[original(21,'report-a'),original(22,'unrelated-report'),evidence]}));
 assert.match(html,/已选研究引用来源/);
 assert.match(html,new RegExp(id(11)));
 assert.match(html,new RegExp(id(21)));
 assert.match(html,/report-a/);
 assert.doesNotMatch(html,/unrelated-report/);
 assert.doesNotMatch(html,new RegExp(id(22)));
 assert.match(html,/历史引用/);
 const unavailable=renderToStaticMarkup(createElement(ResearchStudySources,{study,scope,facts:[original(22,'unrelated-report'),evidence]}));
 assert.match(unavailable,/原报告未在当前证券事实中找到/);
 assert.doesNotMatch(unavailable,/unrelated-report/);
 for(const key of ['owner','catalog','entity']){
  const foreign=original(21,'foreign-secret-report');foreign.fact.scope={...scope,[key]:id(99)};
  const rendered=renderToStaticMarkup(createElement(ResearchStudySources,{study,scope,facts:[foreign,evidence]}));
  assert.doesNotMatch(rendered,/foreign-secret-report|精确原报告/,`foreign ${key} original must not be linked`);
  assert.match(rendered,/原报告未在当前证券事实中找到/);
 }
 const unscoped=original(21,'unscoped-report');delete unscoped.fact.scope;
 assert.doesNotMatch(renderToStaticMarkup(createElement(ResearchStudySources,{study,scope,facts:[unscoped,evidence]})),/unscoped-report|精确原报告/);
 for(const key of ['owner','catalog','entity']){
  const foreignEvidence={...evidence,fact:{...evidence.fact,scope:{...scope,[key]:id(99)},source:{archive:'foreign-evidence'}}};
  const foreignOriginal=original(21,'foreign-original');foreignOriginal.fact.scope=foreignEvidence.fact.scope;
  const rendered=renderToStaticMarkup(createElement(ResearchStudySources,{study,scope,facts:[foreignOriginal,foreignEvidence]}));
  assert.doesNotMatch(rendered,/foreign-evidence|foreign-original|精确原报告/,`current study must reject foreign ${key} evidence and original together`);
  assert.match(rendered,/来源未核对/);
 }
 console.log('Study source links: valid exact original retained; foreign owner/catalog/entity and unscoped original rejected');
}finally{await server.close();}
