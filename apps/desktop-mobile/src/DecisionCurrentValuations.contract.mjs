import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const sources={valuations:[{kind:"publication",value:{id:"valuation-decision-1",version:1,confirmed_ms:0,frozen_candidate:{valuation_id:"valuation-root-1",scope:{owner:"owner-1",catalog:"catalog-1",entity:"entity-1"}}}}]};
const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {DecisionCurrentValuations}=await server.ssrLoadModule("/src/TypedDecisionPanel.tsx");
  const html=renderToStaticMarkup(createElement(DecisionCurrentValuations,{sources,request:async()=>{throw new Error("SSR must not read")}}));
  assert.match(html,/冻结正式估值与当前机会/);
  assert.match(html,/valuation-decision-1/);
  assert.match(html,/读取当前估值与机会状态/);
  assert.match(html,/不回填收益、复盘结论、决定或历史机会/);
  const empty=renderToStaticMarkup(createElement(DecisionCurrentValuations,{sources:{valuations:[]},request:async()=>({})}));
  assert.match(empty,/未引用正式估值，估值变化未覆盖/);
} finally {
  await server.close();
}

console.log("decision current valuations contract passed");
