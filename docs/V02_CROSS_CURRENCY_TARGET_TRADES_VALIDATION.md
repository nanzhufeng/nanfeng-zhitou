# V02 跨币继受目标币成交与比例动作重放验证（2026-09-13）

## 已关闭的最小边界

已交付的跨币继受证券现在可在其冻结的目标 Listing 币种内重放后续真实成交；由 v10 单继受或 v14 多继受纯换股、直接冻结 FX 证明形成的目标仓位还已验证一项经 Human 确认的目标比例动作及其后的严格成交时间线。目标成交的币种必须精确等于冻结目标成本币种。

黄金链：USD 母仓成本 10,010 经直接 USD→EUR 0.9 交付为 150 股／EUR 成本 9,009。EUR 卖出 150 股 @80 后，目标仓位为 0／成本 0／已实现 EUR 收益 2,991。该重放只读取已保存成交，不创建或修改 USD 账户现金、外汇、成交、收益或合成买入事实。

比例动作黄金链：同一已交付 EUR 目标的 2:1 分拆须由 Human 绑定精确交付指纹及已保存的目标 Listing 观察；重放为 300 股／EUR 成本 9,009／平均成本 EUR 30.03／收益 EUR 0。它不创建现金、外汇、成交或新 FX 证明，SQLCipher 关闭重开与现金审计一致。

严格混合时间线黄金链：同一分拆生效后，已保存的 EUR 卖出 60 股 @80 可重放为 240 股／EUR 成本 7,207.2／平均成本 EUR 30.03／已实现 EUR 收益 2,998.2。成交必须严格晚于全部交付与比例动作，且其未结算区间不得跨越比例动作；该读取仍不创建现金、外汇、收益或合成买入事实。

多继受跨币黄金链：v14 第一目标 150 股／EUR 成本 7,207.2 经同样 2:1 分拆后出售 60 股 @80，重放为 240 股／EUR 成本 5,765.76／平均成本 EUR 24.024／已实现 EUR 收益 3,358.56；第二目标仍为 50 股／EUR 成本 1,801.8／收益 0。两目标、现金、外汇和报告币收益均不串扰。

## 门禁

- 只允许已交付、目标币种与成交币种完全相等的 v10/v14 跨币继受目标。
- 未交付、错 Listing/版本/账户/目录、USD 或其他错币成交、反向或多跳 FX、现金/应收/税费/CIL 混入均拒绝。
- 已验证的 v10/v14 目标比例动作只允许已交付目标、正整数且非 1:1 的 Split／ReverseSplit／StockDividend／ADR ratio，且须 Human 绑定精确交付指纹。混合时间线的每个成交和动作时点必须唯一，成交严格晚于全部交付，且未结算成交不得跨越动作时点。
- 本增量不推导报告币收益、账户现金或 FX 分录。
- 同币种继受目标继续使用既有 v2／v4 重放版本；跨币的仅成交路径使用 v5 `successor-delivery-position-v5-cross-currency-target-trades`，跨币混合时间线使用独立 v6 `successor-delivery-position-v6-cross-currency-target-trades-effects` 输入指纹，避免混淆口径。

## 验证证据

- Core 红灯：新增“EUR 目标 2:1 分拆后卖出 60 股”在旧硬编码 USD 时间线门禁下返回 `Invalid`。
- Core 定向绿灯及全量：`cargo test -p nanfeng-core --test action_application_contract --offline`，44/44 通过。
- Core 比例动作红灯：已交付跨币 EUR 目标的 2:1 分拆在旧 `effects` 总拒绝门禁下返回 `Invalid`；定点转绿后 Core 全量 43/43 通过。
- SQLCipher 定向及全量：v10 与 v14 已交付 EUR 目标的分拆后 EUR 卖出、关闭重开与审计通过；Storage 32/32 通过。SQLCipher 的 `VirtualLock` 内存锁警告未改变测试结论。
- 受影响 Core 与 Storage Clippy 均退出 0；仅保留仓库既有 core 9 项、storage 41 项警告。

日志：`.runtime/validation/v02-cross-currency-successor-effects-core-{red,green,full}-20260913.log`、`...effects-storage-{target,full}-20260913.log`、`.runtime/validation/v02-cross-currency-successor-mixed-timeline-core-{red,green,full}-20260913.log`、`...mixed-timeline-storage-{target,full}-20260913.log` 与 `.runtime/validation/v02-multi-successor-cross-currency-mixed-timeline-storage-{target,full}-20260913.log`。未执行桌面构建或启动 EXE。本增量不放行报告币收益、账户现金、外汇、真实成交资料或 GUI；V02 整体仍未放行。
