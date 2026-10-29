import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const scope={owner:"owner-1",catalog:"catalog-1",entity:"entity-1"};
const anchor={evidence_id:"evidence-price-1",fingerprint:"frozen-evidence-fingerprint"};
const original={id:"original-price-1",scope,canonical_source:{archive:"market-price-root"},published_ms:0,collected_ms:1,document:[228,187,183],document_sha256:"root-sha"};
const evidence={id:"evidence-price-1",scope,original_report_id:"original-price-1",title:"本地归档价格资料",kind:"public_fact",source:{archive:"market-price-source"},applicable_from_ms:0,applicable_to_ms:null,document:[228,187,183],document_sha256:"document-sha",locator:{label:"报价",byte_start:0,byte_end:3}};
const opportunity={request:{scope,observation_id:"observation-1"},valuation:{id:"valuation-1",fingerprint:"valuation-fingerprint"},observation:{id:"observation-1",scope,valuation:{id:"valuation-1",fingerprint:"valuation-fingerprint"},price_evidence:anchor,observed_ms:1}};
const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {OpportunityPriceEvidence}=await server.ssrLoadModule("/src/OpportunityPriceEvidence.tsx");
  const linked=renderToStaticMarkup(createElement(OpportunityPriceEvidence,{opportunity,research:[{kind:"original",fact:original},{kind:"evidence",fact:evidence}]}));
  assert.match(linked,/冻结价格证据 ID：evidence-price-1/);
  assert.match(linked,/本地归档价格资料/);
  assert.match(linked,/本地档案：market-price-source/);
  assert.match(linked,/原报告根 original-price-1/);
  assert.match(linked,/正文与字节定位/);
  const absent=renderToStaticMarkup(createElement(OpportunityPriceEvidence,{opportunity:{...opportunity,request:{...opportunity.request,observation_id:"observation-2"}},research:[]}));
  assert.match(absent,/请求、范围或冻结估值锚点不一致/);
  const unanchored=renderToStaticMarkup(createElement(OpportunityPriceEvidence,{opportunity:{...opportunity,observation:{...opportunity.observation,price_evidence:null}},research:[]}));
  assert.match(unanchored,/未提供价格证据锚点/);
  const unavailable=renderToStaticMarkup(createElement(OpportunityPriceEvidence,{opportunity,research:[]}));
  assert.match(unavailable,/当前估值读取范围没有同 ID 的研究证据/);
  assert.match(unavailable,/不会改用相近资料、当前行情或其他机会观察/);
  const missingRoot=renderToStaticMarkup(createElement(OpportunityPriceEvidence,{opportunity,research:[{kind:"evidence",fact:evidence}]}));
  assert.match(missingRoot,/原报告根缺失、错属或与机会范围不一致/);
} finally {
  await server.close();
}

console.log("opportunity price evidence contract passed");
