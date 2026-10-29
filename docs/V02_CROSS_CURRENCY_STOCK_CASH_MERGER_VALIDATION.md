# V02 跨币股票加现金并购验证（非 GUI）

日期：2026-09-13。对应 MC-02、MC-03、MC-04、MC-12、MC-13 与 ADR-119。

## 已关闭的最小边界

单一继受、股票加现金的跨币并购使用 `corporate-action-application-v15-cross-currency-successor-cash-merger`。母仓 USD 100 股／成本 USD 10,010 按 3:2、每股 USD 1 现金以及 4/5 继受成本比例，冻结为 EUR 继受 150 股／目标成本 EUR 7,207.2（源成本 USD 8,008）和 USD 应收 100／成本 USD 2,002。FX 必须是 Human 确认的、已保存的、唯一直接 USD→EUR Official/Trading 证明，汇率为 0.9。

应收确认和 EUR 继受交付仍是两条独立 Human 追加事实；二者都不会创建、修改或冲正现金、成交、外汇、报告币收益或合成买入。SQLCipher 关闭重开后，应收和目标 Listing 仓位仍分别为 USD 100／成本 USD 2,002 与 EUR 150／成本 EUR 7,207.2，审计通过。

## 验证证据

- 定向 Core 红灯与转绿：`.runtime/validation/v02-cross-currency-stock-cash-core-{red,green}-20260913.log`。
- 定向 SQLCipher Storage：`.runtime/validation/v02-cross-currency-stock-cash-storage-target-20260913.log`，1/1 通过。
- 完整公司行为合同：Core 45/45、Storage 33/33，见 `.runtime/validation/v02-cross-currency-stock-cash-{core,storage}-full-20260913.log`。

## 明确不放行

多继受现金混合、碎股现金替代、预扣税、逆向或多跳 FX、自动现金／外汇写入、真实公司行动资料、GUI、真实账户、行情/API、设备与发布均不在本增量内。V02 仍为部分完成，不能整体放行。
