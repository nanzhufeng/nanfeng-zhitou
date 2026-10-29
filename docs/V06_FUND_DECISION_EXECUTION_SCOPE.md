# V06 基金执行与投资决定关联范围

日期：2026-09-14。对应 MC-04、MC-06、MC-12、MC-13。本文是当前未提交增量的范围记录，不把 V06、基金中心或总控方案称为完成。

## 已落地的核心边界

`core::research::decisions` 新增独立的基金执行校验与汇总：

- 只接受 `Subscribe` 对应 Buy/Add、`Redeem` 对应 Reduce/Sell 的**已确认**基金订单；订单与确认必须逐项通过既有不可变模型校验。
- owner、账户、目录、基金身份、币种、方向、确认 ID 与决定版本时点全部精确匹配。决定记录之前的确认须明确标记为事后关联；重复确认拒绝。
- 汇总结果是 `FundActual { shares, value }`，不含成交 `gross/fee/tax`，不把基金订单伪造成证券成交。
- `CashDividend` 与 `ReinvestDividend` 均不计作自主投资决定执行；后者是内部再投资，前者也不等同于现金到账。

核心合同 `typed_decision_contract` 当前 4/4 通过，覆盖申购、赎回、再投、现金分红、跨币、事后关联和重复确认边界。

## 本轮存储增量

- 新增独立 `investment_fund_execution_links` 与 `core::research::decisions::fund_links`；旧 `investment_execution_links` JSON、表与审计 v1 在没有基金关联时保持字节兼容。
- 预览、一次性确认、撤回和重开读取均冻结并复核 FundOrder、FundOrderConfirmation 和 termination 的三个前缀；终止后不会继续作为当前执行显示。
- 只读候选和执行视图仅返回精确 FundUnit + 已确认的订单/确认对，且汇总始终是 `FundActual { shares, value }`。
- 统一 `typed_decision_view` 以独立 `fund_links`、`fund_summaries` 和 `fund_coverage` 返回基金来源、份额与确认金额覆盖；证券成交的 `links`、`summaries`、`coverage` 与分批成交预算不混入基金字段。
- 基金关联可在人工预览时明确指定本决定版本中的一批；`staged_purchases.fund_execution` 按批只返回 `FundActual { shares, value }`、确认 ID 与超净值上限提示，绝不借用证券 `gross/fee/tax`。未指定批次的旧关联与新关联仍进入独立 `unassigned_fund_execution`，不自动猜测或分配。
- 已确认基金声明在同一确认事务中建立本地证据目录、`FundUnit` 和 `FUND` Listing；收据审计重放时缺其中任一身份即拒绝。显式基金账户可作为 FundUnit 决定的计划账户，但不伪造普通现金余额，也不开放股票/ETF 或普通成交路径。

## 后续必须接入的闭环

1. 基金关联及分批基金预算（未指定与显式第一批归属）已进入 v4 复盘快照，并以加密备份恢复、关闭重开和只读拒写完成 Native 验收。原生预览／一次性确认／撤回命令及折叠式界面交互已接入，但未做实际 GUI 启动验收。

基金订单的 `catalog + fund` 只能与已确认 FundUnit 身份精确匹配；不得依据基金名称、代码或平台资料猜测上市线。真实平台资料、账户、网络和 GUI 实机验收继续不在本增量范围。
