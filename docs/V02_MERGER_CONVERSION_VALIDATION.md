# V02 纯换股并购转换（非 GUI）

日期：2026-09-13

## 结论

已将 `MergerAcquisition` 从“一律不支持”收窄为可 Human 审阅、一次性许可、追加式保存和确定性重放的纯股票换股转换。它冻结继受证券 ID、整数换股数量和全部转入成本；生效时母证券数量与成本归零，继受证券 entitlement 保存原母证券全部账面成本。

本增量不生成继受证券成交、现金或已入账持仓。报告明确 `position_booked=false`，因此它是可审计的换股 entitlement，不冒充跨证券实际交付。现金收购、现金加股票、零股现金和税务口径仍需后续事实。

## 严格契约

- 仅接受明确继受证券 ID 和正数换股比例的纯股票并购；生效日前必须有正整数已结算母证券数量。
- 继受证券数量必须按比例无损换算为正整数；零股处理未知时阻断。
- 母证券在生效时终止：数量和账面成本均精确归零，原账面成本全部转入继受证券 entitlement，不形成实现盈亏。
- 当前不支持现金对价、现金加股票、付款日、预扣税、配股截止日或 Spin-off 成本分配字段；混合条款 fail closed。
- 并购生效后若仍出现母证券成交，重放失败并要求重新核实事实，不能在已终止身份上继续交易。
- 应用记录冻结来源、母证券行为前快照、继受证券输出和终止效果；来源或成交变化需要重新审阅。
- 新字段为空时不进入旧非并购 v1 JSON，保持既有冻结字节、指纹和缓存兼容。

## 独立黄金值

母证券生效日前 100 股、总成本 10,010。按 3:2 换股得到继受证券 150 股，继受证券 entitlement 成本仍为 10,010；母证券数量和成本均为 0，没有平均成本。没有合成成交、现金或已入账继受证券持仓。

## 验证证据

- 红灯：并购仍被统一阻断时正向合同失败，日志 `.runtime/validation/v02-merger-conversion-red.log`。
- 核心公司行为应用 17 passed：覆盖纯换股黄金值、混合现金、碎股、并购后母证券成交、旧 wire 字段省略及既有公司行为。日志 `.runtime/validation/v02-merger-conversion-core-contract.log`。
- Core 全量通过。日志 `.runtime/validation/v02-merger-conversion-core-full.log`。
- SQLCipher 应用合同 11 passed；关闭重开后母证券终止、继受证券数量/成本逐值一致，现金表仍为 0。日志 `.runtime/validation/v02-merger-conversion-storage-contract.log`。
- 全部 storage 测试目标编译成功，覆盖旧提案构造、审阅/授权与进程探针。日志 `.runtime/validation/v02-merger-conversion-storage-compile-all.log`。
- Core/Storage Clippy 均退出 0；输出仅含项目既有警告。日志 `.runtime/validation/v02-merger-conversion-core-clippy.log`、`.runtime/validation/v02-merger-conversion-storage-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,151,488 字节，SHA-256 `5D80F02AD6A75ED2811C8F74A0040F7C1BB0A7D0A88201E4661413C49F4BA687`。日志 `.runtime/validation/v02-merger-conversion-windows-build.log`；摘要 `.runtime/validation/v02-merger-conversion-build-artifact.json`。
- 构建后应用进程 0，1420/5173 端口 0；未启动软件或进行 GUI 点击。

## 未覆盖与下一步

- 继受证券尚未作为独立可交易持仓写入其自身 Listing 账本；报告明确未入账。
- 未覆盖现金收购、现金加股票、零股现金、跨币成本、税务选择或多个继受证券。
- 配股行权/放弃/出售与 Spin-off 实际交付仍未实现。
- 无真实公告、账户、API、网络、Android/设备测试、GUI 点击或发布。

下一步先建立跨证券公司行为交付的原子持仓入账边界，再在来源与税务语义充分时扩展现金或混合对价；不得复用普通交易伪造转换。
