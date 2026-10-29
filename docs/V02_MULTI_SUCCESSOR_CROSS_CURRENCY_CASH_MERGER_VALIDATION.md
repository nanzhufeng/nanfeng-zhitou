# V02 多继受跨币股票加现金并购验证（非 GUI）

日期：2026-09-13。对应 MC-02、MC-03、MC-04、MC-12、MC-13 与 ADR-120。

## 已关闭的最小边界

`corporate-action-application-v16-multi-successor-cross-currency-cash-merger` 只支持多继受、无碎股、无预扣税的股票加现金跨币并购。每项继受先按 Human 明示的精确成本比例在母仓原币切分，再使用同一条冻结的直接 Official／Human Trading FX 证明转换到同一目标 Listing 币种；每股现金的应收及其剩余成本则严格留在账户／母仓原币种。

黄金链：USD 100 股／成本 USD 10,010，3:2 与 1:2 两项继受、每股 USD 1 现金、成本比例 4/5 与 1/10，以及直接 USD→EUR 0.9，冻结为 EUR 150／成本 EUR 7,207.2（源 USD 8,008）、EUR 50／成本 EUR 900.9（源 USD 1,001）及 USD 应收 100／成本 USD 1,001。应收确认与两项 EUR 继受交付均需独立 Human 追加事实。

## 验证证据

- Core 先以缺少 v16 的红灯合同锁定候选边界，再转绿：`.runtime/validation/v02-multi-successor-cross-currency-cash-core-{red,green}-20260913.log`。
- SQLCipher 定向公开流程覆盖 FX 资料、候选、应用、应收确认、两项交付、目标 Listing 读取、审计和关闭重开：`.runtime/validation/v02-multi-successor-cross-currency-cash-storage-target-20260913.log`。
- 全量公司行为合同：Core **46/46**、SQLCipher Storage **34/34**，见 `.runtime/validation/v02-multi-successor-cross-currency-cash-{core,storage}-full-20260913.log`。
- 受影响 Clippy 正常退出；仅已有 core 9、storage 41 条库警告：`.runtime/validation/v02-multi-successor-cross-currency-cash-{core,storage}-clippy-20260913.log`。

## 明确不放行

跨币碎股现金替代、预扣税和辖区、不同目标币种、逆向或多跳 FX、自动现金／外汇写入、交易或报告币收益、真实公司行动资料、GUI、真实账户、行情/API、设备及发布均不在本增量内。V02 仍为部分完成，不能整体放行。
