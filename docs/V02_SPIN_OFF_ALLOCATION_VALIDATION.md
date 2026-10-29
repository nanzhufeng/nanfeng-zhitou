# V02 Spin-off 子证券数量与成本分配（非 GUI）

日期：2026-09-13

## 结论

已将 `SpinOff` 从“一律不支持”收窄为可 Human 审阅、一次性许可、追加式保存和确定性重放的子证券数量/成本分配。它冻结子证券 ID、整数数量、分配成本和母证券剩余成本；母证券后续卖出按分配后的移动加权成本继续计算。

本增量不生成子证券成交、现金或已入账持仓。报告明确 `position_booked=false`，因此它是可审计的分配 entitlement，不冒充完整交付入账。真实交付、子证券独立账本、现金零股和跨币税务口径仍需后续事实。

## 严格契约

- 来源必须给出明确子证券 ID 和正数派发比例；权益日前必须为正整数已结算母证券数量。
- 子证券数量必须按比例无损换算为正整数；碎股政策未知时阻断。
- 成本分配必须明确给出正数“子证券成本 / 原总成本”分子、分母，且分子严格小于分母；缺失、非正、达到或超过 100% 均阻断。
- 子证券成本、母证券保留成本和二者之和必须精确等于行为前总成本，不允许舍入补差。
- 当前不支持 Spin-off 同时含现金、付款日、预扣税或配股截止日；混合条款 fail closed。
- 应用记录冻结来源、母证券行为前快照、子证券输出和成本比例；来源/成交变化需要重新审阅。
- 母证券投影引擎按行为时点先分配成本，再处理后续成交；不会把成本转出记为已实现损益。
- 新字段为 `None`/空列表时不进入非 Spin-off v1 JSON，保持旧冻结字节、指纹和缓存兼容。

## 独立黄金值

母证券权益日前 100 股、总成本 10,010。按 1:4 派发 25 股子证券，并明确将原成本的 1/5 分给子证券：子证券成本 2,002，母证券保留成本 8,008。随后卖出母证券 40 股，剩余 60 股成本为 4,804.8。没有合成成交、现金或已入账子证券持仓。

## 验证证据

- 红灯：字段、提案与报告尚不存在时编译失败，日志 `.runtime/validation/v02-spin-off-allocation-red.log`。
- 核心公司行为应用 15 passed：覆盖黄金值、缺成本比例、比例无效、数量不可无损、混入现金条款、旧 wire 字段省略及既有行为。日志 `.runtime/validation/v02-spin-off-allocation-core-contract-final-2.log`。
- Core 全量通过。日志 `.runtime/validation/v02-spin-off-allocation-core-full.log`。
- SQLCipher 应用合同 10 passed；关闭重开后子证券数量/成本和母证券后续成本逐值一致，现金表仍为 0。日志 `.runtime/validation/v02-spin-off-allocation-storage-contract-final.log`。
- 全部 storage 测试目标编译成功，覆盖旧提案构造、审阅/授权与进程探针。日志 `.runtime/validation/v02-spin-off-allocation-storage-compile-all.log`。
- Core/Storage Clippy 均退出 0；新增提案负载已使用 Box，未留下新的大枚举告警。日志 `.runtime/validation/v02-spin-off-allocation-core-clippy-final.log`、`.runtime/validation/v02-spin-off-allocation-storage-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,150,976 字节，SHA-256 `3333C9D16EBF71069294B50F32FF87EA95328FF3C644CFD8ED3F0FFFCDF34FF0`。日志 `.runtime/validation/v02-spin-off-allocation-windows-build.log`；摘要 `.runtime/validation/v02-spin-off-allocation-build-artifact.json`。
- 构建后应用进程 0，1420/5173 端口 0；未启动软件或进行 GUI 点击。

## 未覆盖与下一步

- 子证券尚未作为独立可交易持仓写入其自身 Listing 账本；报告明确未入账。
- 未覆盖零股现金、跨币成本、税务选择、多个子证券或真实券商交付对账。
- 并购/收购的母证券终止、换股与现金对价组合仍未实现。
- 无真实公告、账户、API、网络、Android/设备测试、GUI 点击或发布。

下一步继续并购/收购的明确换股与现金对价边界；不得复用普通交易伪造转换。
