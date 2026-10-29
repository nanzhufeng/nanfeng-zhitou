# V02 ETF 基金分配严格应用与重放验证

2026-09-14。对应 MC-02/03/05/12/13 与 ADR-131。本增量只使用合成 ETF 身份、合成成交和临时 SQLCipher 库；没有启动 EXE/GUI、联网、读取真实基金/账户、调用 API、操作设备或发布。

## 用户闭环与唯一所有者

ETF Listing 的明确 `FundDistribution` 先经过 `action_application` 的候选、Human 审阅和一次性许可，再写入不可变应用事实并随历史仓位重放。`corporate_action_proposals::plan` 与其 SQLCipher 缓存只提供同一净额的只读提案，不能独自入账。

对权益日前持有 100 份的合成 ETF，每份分配 1、预扣税 10，冻结 gross 100、tax 10、net 90；随后原有卖出 40 份仍重放为 60 份、成本 6,006。应收已到支付日仍保持 `cash_booked=false`，没有合成现金、买卖、收益或外汇事实。

## 严格边界

- 只允许确认的 ETF、同一 Listing/币种/`listing_unit`、完整历史、已结算正整数份额、明确支付日和非负且不超过税前额的预扣税。
- 非 ETF/FundUnit、缺支付日或税、税额超过税前额、未结算、同毫秒成交或行为、来源冲突、身份/单位/币种不一致均保持拒绝。
- 实际现金到账、红利再投、开放式基金分配、NAV、真实平台资料和 GUI 不在本增量范围。

## 本轮验证

| 验证面 | 结果 |
|---|---|
| 首个核心红灯 | `FundDistribution` 在公开候选 seam 被 `unsupported_action_kind` 拒绝，新增合同失败 |
| 核心应用合同 | `cargo test -p nanfeng-core --test action_application_contract --offline`：**53 passed, 0 failed** |
| SQLCipher 存储合同 | 已生成的 `action_application_contract` 测试二进制完整回归：**48 passed, 0 failed**；覆盖 ETF 正向、非 ETF 拒绝、应用、缓存刷新、审计与关闭重开 |
| 只读提案缓存 | `cargo test -p nanfeng-core --lib corporate_action_proposals::tests::split_and_dividend_are_proposals_only --offline`：**1 passed, 0 failed** |

这是 V02/V05 交界的一项限定本地账本能力，不代表 V02、V05 或总控方案已完成。真实资料、产品页面、实际到账及完整基金生命周期仍待后续独立验证。
