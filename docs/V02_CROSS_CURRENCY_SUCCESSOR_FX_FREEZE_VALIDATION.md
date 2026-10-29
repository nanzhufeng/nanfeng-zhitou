# V02 跨币继受 FX 冻结验证（非 GUI）

日期：2026-09-13。

单继受、纯换股并购的 USD 母仓可在候选阶段冻结直接 USD→EUR FX 证明。候选必须引用 SQLCipher 中已保存的 Official observation 与同一 Human 的 Trading context；方向、利率、唯一 observation/context、时点、知识截止和最大时效均精确一致。缺证据、伪造利率、逆向、目标 Listing 币种不符，或现金／应收／税费／碎股混入，均一律拒绝。

候选不可变保留原始 USD 成本 10,010、冻结直接汇率 0.9 和目标 EUR 成本 9,009；Human 以精确 entitlement 指纹确认交付后，目标 Listing 只读仓位为 150 股／EUR 9,009。SQLCipher 关闭重开和审计后的结果相同。

验证：Core action contract 37/37；SQLCipher action contract 26/26（含关闭重开与审计），跨币定向 1/1。日志：`.runtime/validation/v02-cross-currency-successor-cost-core-red-2.log`、`...projection-core-green-1.log`、`...boundary-core-green-3.log`、`...projection-storage-red-2.log`、`...projection-storage-reopen-green-2.log`、`...projection-core-full-1.log` 与 `...projection-storage-full-1.log`。

受影响 Core/Storage 合同的 Clippy 通过（仅既有仓库警告）；Windows debug 构建通过，未启动 EXE，日志为 `...core-clippy-2.log`、`...storage-clippy-1.log` 与 `...windows-build-2.log`。全包 Clippy 仍由未触碰的 `corporate_action_sources_contract` 缺少既有 `successors` 字段而阻断，见 `...clippy-1.log`；这不是本增量的回归。

本增量不写现金、成交、收益或外汇事实；真实券商公司行动、税务成本法、多继受跨币、现金混合、GUI 与真实 FX 数据仍未放行。

## 2026-09-13 当前工作树复核：交付后的 EUR 目标成交

交付不是合成买入，仍不会创建或改写任何现金、成交或 FX 事实；但在 owner 已显式启用 EUR 后，另行保存的真实 EUR 目标 Listing 成交可叠加到只读投影。黄金链为 150 股／EUR 9,009 的已交付目标，真实卖出 150 股 @ EUR 80 后重放为 0 股／EUR 0／已实现收益 EUR 2,991，且 `writes_trades_or_cash=false`。SQLCipher 关闭重开与现金审计保持一致。

先前全套 Storage 红灯是测试夹具未启用 EUR，`trade_executions::save` 正确拒绝了未注册的成交币种；没有放宽生产货币门禁。补齐夹具的 EUR 注册／启用后，定点 **1/1** 与完整 Storage action contract **30/30** 通过；Core action contract **43/43** 通过。日志：`.runtime/validation/v02-cross-currency-successor-trades-core-rerun-20260913.log`、`...storage-rerun-20260913.log`、`...storage-target-green-20260913.log` 与 `...storage-full-green-20260913.log`。
