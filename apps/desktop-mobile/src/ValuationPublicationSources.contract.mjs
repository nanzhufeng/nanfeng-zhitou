import assert from 'node:assert/strict';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
try{
 const {ValuationPublicationSources}=await server.ssrLoadModule('/src/ValuationPublicationSources.tsx');
 const id=n=>String(n).padStart(32,'0'),scope={owner:id(1),catalog:id(2),entity:id(3)},hash='a'.repeat(64),eh='b'.repeat(64);
 const original={kind:'original',fact:{id:id(10),scope,canonical_source:{archive:'frozen-original'},document_sha256:'c'.repeat(64)}};
 const e={kind:'evidence',fact:{id:id(11),scope,kind:'public_fact',original_report_id:id(10),source:{archive:'frozen-fact'},locator:{label:'frozen location'}}};
 const a={evidence_id:e.fact.id,fingerprint:eh};
 const thesis={kind:'publication',fact:{id:id(20),version:1,confirmed_ms:100,reason:'frozen reason',frozen_candidate:{scope,thesis_id:id(21),branch:'main',title:'frozen title',body:'Frozen thesis readable body',evidence:[{anchor:a,stance:'support'},{anchor:{evidence_id:id(12),fingerprint:'d'.repeat(64)},stance:'counter'}]}}};
 const p={id:id(30),frozen_candidate:{scope,thesis:{id:thesis.fact.id,fingerprint:hash},financial_evidence:[a]}};
 const props={publication:p,research:[original,e,thesis,{kind:'evidence',fact:{...e.fact,id:id(12)}}],thesisFingerprints:{[id(20)]:hash},evidenceFingerprints:{[id(11)]:eh,[id(12)]:'d'.repeat(64)}};
 const render=override=>renderToStaticMarkup(createElement(ValuationPublicationSources,{...props,...override}));
 const green=render({});assert.match(green,/Frozen thesis readable body|精确原报告/);assert.match(green,/Frozen thesis readable body/);assert.match(green,/精确原报告/);assert.doesNotMatch(green,new RegExp(id(12)));
 for(const override of [{thesisFingerprints:{}},{thesisFingerprints:{[id(20)]:'9'.repeat(64)}},{research:[original,e,{...thesis,fact:{...thesis.fact,frozen_candidate:{...thesis.fact.frozen_candidate,scope:{...scope,owner:id(99)}}}}]}]){const text=render(override);assert.match(text,/来源正文不可用/);assert.doesNotMatch(text,/Frozen thesis readable body|精确原报告/)}
 for(const override of [{evidenceFingerprints:{}},{research:[original,thesis,{...e,fact:{...e.fact,kind:'author_opinion'}}]},{research:[original,thesis,{...e,fact:{...e.fact,scope:{...scope,entity:id(99)}}}]},{publication:{...p,frozen_candidate:{...p.frozen_candidate,financial_evidence:[{...a,fingerprint:'9'.repeat(64)}]}}}]){const text=render(override);assert.match(text,/来源正文不可用/);assert.doesNotMatch(text,/精确原报告/)}
 console.log('Valuation frozen sources: exact subset, readable thesis, missing/mismatched/foreign/opinion refusals passed');
}finally{await server.close()}
