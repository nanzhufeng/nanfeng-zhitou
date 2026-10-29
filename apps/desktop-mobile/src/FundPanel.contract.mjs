import assert from "node:assert/strict";
import {createServer} from "vite";

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {outcome}=await server.ssrLoadModule("/src/FundPanel.tsx");
  assert.equal(outcome({result:"matched"}),"份额、净值及净值日期已匹配；成本、现金与在途须独立核对");
  const unknown=outcome({result:{unknown:{reason:"estimated_snapshot"}}});
  assert.match(unknown,/来源声明为估算值/);
  assert.match(unknown,/不按零处理/);
  assert.doesNotMatch(unknown,/estimated_snapshot/);
  assert.match(outcome({result:{difference:{shares:true,nav:false,nav_date:true}}}),/份额、净值日期/);
} finally {
  await server.close();
}

console.log("fund panel contract passed");
