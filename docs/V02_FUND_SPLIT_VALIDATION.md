# V02 ETF 基金拆分严格应用与重放验证

2026-09-14。对应 MC-02/03/05/12/13 与 ADR-130。本增量只使用合成 ETF 身份、合成成交和临时 SQLCipher 库；没有启动 EXE/GUI、联网、读取真实基金/账户、调用 API、操作设备或发布。

## 用户闭环与唯一所有者

ETF Listing 的明确 `FundSplit` 先经过 `action_application` 的候选、Human 审阅和一次性许可，再写入不可变应用事实并随历史仓位重放。`corporate_action_proposals::plan` 与其 SQLCipher 缓存只提供同一比例的只读提案，不能独自入账。

对 100 份、账面成本 10,010 的合成 ETF，2:1 拆分候选为 200 份、成本 10,010；随后原有卖出 40 份重放为 160 份、成本 8,008。全程没有合成买卖、现金、收益或外汇事实。

## 严格边界

- 只允许确认的 ETF、同一 Listing/币种/`listing_unit`、完整历史、已结算正整数份额与大于 1 的精确比例。
- 候选结果也必须为整数；反向比例、分数结果、未结算、同毫秒成交或行为、来源冲突、身份/单位/币种不一致均保持拒绝。
- FundUnit、开放式基金 NAV/份额拆分、基金分配、红利再投、真实平台资料、GUI 与自动入账不在本增量范围。

## 本轮验证

| 验证面 | 结果 |
|---|---|
| 首个核心红灯 | `FundSplit` 在公开候选 seam 被 `unsupported_action_kind` 拒绝，新增合同失败 |
| 核心应用合同 | `cargo test -p nanfeng-core --test action_application_contract --offline`：**52 passed, 0 failed** |
| SQLCipher 存储合同 | `cargo test -p nanfeng-storage --test action_application_contract --offline`：**45 passed, 0 failed**；覆盖 ETF 与非 ETF 门禁、应用、缓存刷新、审计与关闭重开 |
| 只读提案缓存 | `cargo test -p nanfeng-core --lib corporate_action_proposals::tests::split_and_dividend_are_proposals_only --offline`：**1 passed, 0 failed** |
| 格式检查 | 本次受影响文件 `git diff --check` 通过 |

这是 V02/V05 交界的一项限定本地账本能力，不代表 V02、V05 或总控方案已完成。真实资料、产品页面与完整基金生命周期仍待后续独立验证。
