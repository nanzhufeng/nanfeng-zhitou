# V01 价格观察基础验证

日期：2026-09-03。此增量仅实现本地核心与 SQLCipher 价格观察，不含供应商、HTTP、API、真实行情、GUI 或设备。

`PriceObservation` 固定引用 Instrument/Listing 的既有稳定身份与 Listing revision，保存 ISO 货币、受控 Decimal 原始未复权价格、tick/1m/daily 区间、业务 effective 时间与系统 recorded 时间、来源和语义版本、可选复权因子版本。官方实时/延迟、估算、最后已知、陈旧、缺失、休市与停牌均为显式状态；缺失/休市/停牌不得写零价，陈旧必须保留正的最后价格。

Schema 8 为 append-only SQLCipher 记录，读取按 effective、recorded、ID 排序；相同 ID 与内容幂等，冲突观察独立保留，不自动选择最新值。JSON 与 SHA-256 在读取和 audit v8 中复核，恢复旧 v2–v7 合同保持兼容。

定向合同覆盖零价拒绝、停牌无价、Listing/币种引用、不可改写、冲突保留与确定性排序。完整 workspace all-targets 回归已通过；无真实数据或网络证据。
