import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const evidence={id:"evidence-decision-1",title:"冻结价格资料",kind:"public_fact",source:{archive:"decision-source"},published_ms:0,collected_ms:1,applicable_from_ms:0,applicable_to_ms:null,document:[228,187,183],document_sha256:"document-sha",locator:{label:"价格",byte_start:0,byte_end:3},author:"本人",extraction:"manual",model:null,supersedes:null};
const sources={research:[{kind:"evidence",fact:evidence}],valuations:[]};
const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {DecisionFrozenResearchSources}=await server.ssrLoadModule("/src/TypedDecisionPanel.tsx");
  const html=renderToStaticMarkup(createElement(DecisionFrozenResearchSources,{sources}));
  assert.match(html,/冻结研究与证据原文/);
  assert.match(html,/evidence-decision-1/);
  assert.match(html,/正文与字节定位/);
  assert.match(html,/后续研究、证据纠错和当前机会只可另行审阅/);
  const empty=renderToStaticMarkup(createElement(DecisionFrozenResearchSources,{sources:{research:[],valuations:[]}}));
  assert.match(empty,/未引用正式研究或原证据/);
} finally {
  await server.close();
}

console.log("decision frozen research sources contract passed");
