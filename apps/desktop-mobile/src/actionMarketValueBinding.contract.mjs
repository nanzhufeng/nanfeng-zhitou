import assert from "node:assert/strict";
import { discloseActionMarketValueBindings } from "./actionMarketValueBinding.ts";

assert.deepEqual(discloseActionMarketValueBindings(), {
  bindings: [],
  unavailable: true,
  unavailable_message: "未提供冻结市值绑定，未计入报告币总额",
});

assert.deepEqual(discloseActionMarketValueBindings({
  status: "not_available",
  bindings: [{
    action_snapshot_id: "unavailable-action",
    market_snapshot_id: "unavailable-market",
    as_of_ms: 1,
    native_currency: "USD",
  }],
}), {
  bindings: [],
  unavailable: true,
  unavailable_message: "未提供冻结市值绑定，未计入报告币总额",
});

const disclosed = discloseActionMarketValueBindings({
  status: "available",
  bindings: [{
    action_snapshot_id: "action-snapshot-7",
    market_snapshot_id: "post-action-market-9",
    as_of_ms: 1_735_689_600_000,
    native_currency: "USD",
  }],
});
assert.equal(disclosed.unavailable, false);
assert.deepEqual(disclosed.bindings, [{
  action_snapshot_id: "action-snapshot-7",
  market_snapshot_id: "post-action-market-9",
  as_of_ms: 1_735_689_600_000,
  native_currency: "USD",
}]);
assert.equal(JSON.stringify(disclosed).includes("amount"), false);
assert.equal(JSON.stringify(disclosed).includes("price"), false);
assert.equal(JSON.stringify(disclosed).includes("cost"), false);
console.log("action market value binding disclosure contract: pass");
