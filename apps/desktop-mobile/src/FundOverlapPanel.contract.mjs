import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {FundOverlapPanel}=await server.ssrLoadModule("/src/FundOverlapPanel.tsx");
  const html=renderToStaticMarkup(createElement(FundOverlapPanel,{readonly:true,accounts:[],securities:[],request:async()=>({})}));
  assert.match(html,/读取披露、直接持仓与历史报告/);
  const source=await (await import("node:fs/promises")).readFile(new URL("./FundOverlapPanel.tsx",import.meta.url),"utf8");
  for(const text of ["缺少基金披露","缺失金额不按零处理","action:\"fund_overlap_view\"","action:\"fund_overlap_value\""]) assert.ok(source.includes(text),`missing overlap presentation contract: ${text}`);
  assert.ok(!source.includes("限制：{issue.kind}"),"raw overlap issue code must not be rendered");
} finally {
  await server.close();
}

console.log("fund overlap panel contract passed");
