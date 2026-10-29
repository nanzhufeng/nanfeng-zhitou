# V02 配股权利冻结与重放（非 GUI）

日期：2026-09-13

## 结论

已将 `Rights` 从“一律不支持”收窄为可人工审阅、许可、追加式保存和重放的配股权利 entitlement。该事实只回答“权益日持有人最多可按什么价格认购多少交付证券、需要多少现金以及何时截止”，不会把尚未发生的行权伪造成买入，也不会自动扣款或生成持仓。

本增量已完成核心与 SQLCipher 存储闭环、旧版 JSON 兼容、进程/审阅/授权回归、Clippy 和 Windows 无界面构建。配股实际行权、放弃/出售权利、现金扣款和交付证券入账仍未实现，因此不能把“权利已冻结”表述为“配股生命周期完成”，V02 继续未放行。

## 严格契约

- 配股来源必须同时给出正数认购比例、正数每单位认购价和明确交付证券 ID；缺任一项均不能形成候选。
- 比例表示“每份母证券可认购的交付证券数量”。只接受权益日前正整数、已结算母证券数量；换算结果必须无损且为正整数，碎股政策未知时阻断。
- 必须明确行权截止时点，且严格晚于权益时点。配股不能混用现金分红的付款日或预扣税字段。
- 冻结输出包括交付证券、可认购数量、每单位认购价、最大认购现金和截止时点，全部进入提案输出指纹、Human 审阅与一次性授权。
- 应用后母证券数量、账面成本和原始成交不受影响；报告显式标记 `exercise_booked=false`、`cash_booked=false`，不冒充已经行权。
- 来源或成交历史变化后，原提案必须重新审阅；应用记录、快照与缓存沿用现有追加式/自校验存储和撤回链。
- 非配股 v1 JSON 在新增字段为 `None`/空列表时不序列化这些字段，保持既有冻结字节和指纹兼容。

## 独立黄金值

合成账户权益日前持有 100 股、账面成本 10,010。配股条款为每 5 股可认购 1 股、认购价 2.5，因此冻结 20 股可认购权和最大现金需求 50。后续原有卖出 40 股照常重放，母证券仍为 60 股、账面成本 6,006；成交和现金事实数量均不增加。

## 验证证据

- 红灯：新增字段/提案/报告尚不存在时编译失败，日志 `.runtime/validation/v02-rights-entitlement-red.log`。
- 核心定向最终 13 passed：包括黄金值、缺交付证券、缺截止日、无法无损换算、混入分红字段、旧版 wire 字段省略及全部既有公司行为应用合同。日志 `.runtime/validation/v02-rights-entitlement-core-contract-final-2.log`。
- Core 全量通过；包含卖后总收益仍对未处置配股权利 fail closed。日志 `.runtime/validation/v02-rights-entitlement-core-full-final.log`、`.runtime/validation/v02-rights-entitlement-sell-regression.log`。
- SQLCipher 应用合同 9 passed：关闭重开后 entitlement 与母证券投影逐值相等，现金仍为 0。日志 `.runtime/validation/v02-rights-entitlement-storage-contract-final.log`。
- 公司行为来源/审阅/授权/应用及各自进程边界合计 18 passed。日志 `.runtime/validation/v02-rights-entitlement-storage-regression.log`。
- 全部 storage 测试目标编译成功，覆盖旧提案构造与进程探针。日志 `.runtime/validation/v02-rights-entitlement-storage-compile-all.log`。
- Core 与 Storage Clippy 均退出 0；仅保留仓库既有非阻断告警。日志 `.runtime/validation/v02-rights-entitlement-core-clippy.log`、`.runtime/validation/v02-rights-entitlement-storage-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,149,440 字节，SHA-256 `C2862E98ADAA7B37E0D19321B8F27DA6F11DA6C558203E4829F53A18C5FBAF7A`。日志 `.runtime/validation/v02-rights-entitlement-windows-build.log`；摘要 `.runtime/validation/v02-rights-entitlement-build-artifact.json`。
- 构建后应用进程 0，1420/5173 端口 0；没有启动软件或进行 GUI 点击。

## 未覆盖与下一步

- 尚无配股行权/放弃/出售权利事实；没有现金扣款、交付证券持仓生成、成本分配或真实券商对账。
- Spin-off 与并购仍需要多证券位置/成本分配模型，不能复用单证券比例逻辑硬套。
- 卖后总收益继续对未处置的配股权利明确不可用，避免漏算权利价值。
- 无真实公告、账户、API、网络、Android/设备测试、GUI 点击或发布。

下一步继续建立多证券公司行为的独立成本分配和重放边界。
