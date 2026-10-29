# V02 多继受目标时间线隔离验证（非 GUI）

日期：2026-09-13。

## 已验证行为

同一同币种多继受纯换股并购完成逐项 Human 交付后，每个目标 Listing 的后续事实只重放到自身：第一目标 150 股/成本 8,008 完整卖出 150@80 后为 0/0、已实现收益 3,992；第二目标 50 股/成本 2,002 的独立 2:1 比例动作后为 100/2,002、收益仍为 0。两条时间线不会互相注入成交、成本、收益、现金或合成买入。

SQLCipher 合同在写入独立成交和经 Human 确认的第二目标比例动作后关闭重开，逐项读取和全库审计保持一致。

## 证据

- Core 定向：`v02-multi-successor-target-timelines-core-1.log`，1/1。
- SQLCipher 定向：`v02-multi-successor-target-timelines-storage-1.log`，1/1。
- 相邻全量：Core action application 36/36，Storage action application 25/25；日志分别为 `...-core-full-1.log` 与 `...-storage-full-1.log`。

## 未覆盖边界

跨币继受、现金/混合对价、碎股、税务和真实资料仍未实现。当前账户/目标 Listing 币种门禁保持 fail closed；跨币必须先以独立 ADR 明确冻结 FX 证明和目标仓位币种投影，不能直接放开该检查。
