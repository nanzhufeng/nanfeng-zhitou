# V02 跨币股票加现金并购预扣税验证（非 GUI）

日期：2026-09-13。对应 MC-02、MC-03、MC-04、MC-12、MC-13 与 ADR-121。

v17 只覆盖单继受、无 CIL 的跨币股票加现金并购预扣税。USD 100 股／成本 USD 10,010 按 3:2、每股 USD 1、继受成本 4/5、税 USD 7／US 与冻结直接 USD→EUR 0.9，产生 EUR 继受 150／成本 EUR 7,207.2（源 USD 8,008）及 USD 净额应收 93／成本 USD 2,002。税额和辖区冻结在候选；应收报告只暴露净额和辖区，不把税伪造成现金、交易、外汇或收益。

缺辖区候选拒绝；应收确认、EUR 继受交付、SQLCipher 关闭重开和审计均通过。Core **47/47**、Storage **36/36**；受影响 Clippy 退出 0，仅保留既有 core 9、storage 41 条警告。证据：`.runtime/validation/v02-cross-currency-stock-cash-tax-{core-red,core-green,storage-target,core-full,storage-full,core-clippy,storage-clippy}-20260913.log`。

多继受税务、碎股替代、逆向／多跳 FX、自动现金／外汇写入、真实资料、GUI、真实账户、设备及发布仍不放行；V02 仍为部分完成。
