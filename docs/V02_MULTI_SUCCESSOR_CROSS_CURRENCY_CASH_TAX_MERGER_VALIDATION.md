# V02 多继受跨币股票加现金并购预扣税验证（非 GUI）

日期：2026-09-13。对应 MC-02、MC-03、MC-04、MC-12、MC-13 与 ADR-122。

v18 只覆盖无 CIL、同一目标币的多继受跨币股票加现金并购预扣税。USD 100 股／成本 10,010，经 3:2、1:2、每股 USD 1、成本比例 4/5 与 1/10、税 USD 7／US 和直接 USD→EUR 0.9，冻结 EUR 150／成本 7,207.2（源 USD 8,008）、EUR 50／成本 900.9（源 USD 1,001）及 USD 净额应收 93／成本 1,001。两项交付与应收确认独立，不写现金、成交、外汇或收益。

定向 SQLCipher 关闭重开、目标仓位读取与审计通过；完整公司行为合同 Core **47/47**、Storage **36/36**。受影响 Clippy 退出 0，仅既有 core 9、storage 41 条警告。证据：`.runtime/validation/v02-multi-successor-cross-currency-cash-tax-{core-green,storage-target,core-full,storage-full,core-clippy,storage-clippy}-20260913.log`。

跨币碎股、异目标币、逆向／多跳 FX、自动现金／外汇、真实资料、GUI、真实账户、设备与发布均仍拒绝，V02 不整体放行。
