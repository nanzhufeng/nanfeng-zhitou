import assert from "node:assert/strict";
import { test } from "node:test";
import { sensitivityAxes } from "./valuationCalculationPresentation.ts";

test("PE axes preserve normalized EPS and independent multiple columns", () => {
  const axes = sensitivityAxes({model:"price_earnings",currency:"USD",
    per_share_scenarios:[{value:"4",multiple:"8"},{value:"6",multiple:"10"},{value:"8",multiple:"12"}]});
  assert.equal(axes.rowTitle,"每股盈利（USD／股）");
  assert.equal(axes.columnTitle,"P/E 倍数");
  assert.deepEqual(axes.rows,["Bear · 4","Base · 6","Bull · 8"]);
  assert.deepEqual(axes.columns,["Bear · 8","Base · 10","Bull · 12"]);
  assert.match(axes.note,/对角线/);
});

test("equity FCF and enterprise FCFF never share misleading units", () => {
  const direct = sensitivityAxes({model:"equity_free_cash_flow_multiple",currency:"EUR",
    per_share_scenarios:[{value:"1",multiple:"5"},{value:"2",multiple:"6"},{value:"3",multiple:"7"}]});
  assert.equal(direct.rowTitle,"股权自由现金流（EUR／股）");
  assert.equal(direct.columnTitle,"P/FCF 倍数");
  const enterprise = sensitivityAxes({model:"fcff_forward_multiple",currency:"USD",monetary_unit:"millions",
    scenarios:[{fcff:"100",multiple:"8"},{fcff:"150",multiple:"10"},{fcff:"200",multiple:"12"}]});
  assert.equal(enterprise.rowTitle,"FCFF（百万 USD）");
  assert.equal(enterprise.columnTitle,"EV/FCFF 倍数");
  assert.deepEqual(enterprise.rows,["Bear · 100","Base · 150","Bull · 200"]);
});

test("DCF uses scenario paths by WACC columns, never the multiple-model diagonal", () => {
  const candidate = {model:"fcff_dcf",currency:"USD",monetary_unit:"millions",dcf:{discount_rate:"0.123456789",
    scenarios:[{annual_fcff:["100","120"],terminal_growth:"0.01"},{annual_fcff:["150","170"],terminal_growth:"0.02"},{annual_fcff:["200","250"],terminal_growth:"0.03"}]}};
  const original = JSON.stringify(candidate);
  const axes=sensitivityAxes(candidate);
  assert.equal(axes.rowTitle,"FCFF 路径（百万 USD）");
  assert.deepEqual(axes.rows,["Bear · 100 → 120；永续增长率 0.01","Base · 150 → 170；永续增长率 0.02","Bull · 200 → 250；永续增长率 0.03"]);
  assert.deepEqual(axes.columns,["WACC − 1 个百分点","WACC 原值 0.123456789","WACC ＋ 1 个百分点"]);
  assert.match(axes.note,/中间列/);
  assert.equal(JSON.stringify(candidate),original);
});

test("missing inputs never invent axis values", () => {
  assert.equal(sensitivityAxes(undefined),null);
  assert.equal(sensitivityAxes({model:"price_earnings",currency:"USD"}),null);
  assert.equal(sensitivityAxes({model:"fcff_forward_multiple",currency:"USD",monetary_unit:null}),null);
  assert.equal(sensitivityAxes({model:"fcff_dcf",currency:"USD",monetary_unit:"millions",dcf:null}),null);
});
