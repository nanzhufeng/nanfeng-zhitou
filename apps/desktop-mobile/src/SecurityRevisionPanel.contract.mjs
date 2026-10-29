import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const panel=readFileSync(new URL("./SecurityRevisionPanel.tsx",import.meta.url),"utf8");
const ledger=readFileSync(new URL("./Ledger.tsx",import.meta.url),"utf8");
for(const text of ["证券代码 / 交易所变更","不生成成交、现金、数量或成本变化","security_revision_prepare","security_revision_finish","确认发布身份版本","恢复工作区仅供读取"]){
  assert.ok(panel.includes(text),`missing security revision contract: ${text}`);
}
assert.ok(panel.includes("expected_revision"),"preview must bind the UI-visible identity revision");
assert.ok(panel.includes("value.editable"),"selector must expose only user-owned editable identities");
assert.ok(panel.includes('publish,confirmed:publish&&confirmed'),"publish must require the explicit confirmation checkbox");
assert.ok(ledger.includes("<SecurityRevisionPanel"),"ledger must keep revision workflow in its existing identity workbench");
console.log("security revision panel contract: pass");
