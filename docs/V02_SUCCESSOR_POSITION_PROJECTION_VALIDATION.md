# V02 继受证券目标持仓初始重放（非 GUI）

日期：2026-09-13

## 结论

已把已确认交付的 v5 Spin-off/纯换股并购 entitlement 重放为目标 Listing 的只读初始持仓。投影读取 SQLCipher 中的不可变公司行为应用与交付确认，按精确数量、成本和既有 16 位平均成本规则合成目标 Listing 的已结算数量、账面成本和平均成本；不构造普通买入交易。

在交付撤回后，目标投影明确返回 `Unknown/successor_delivery_missing`，不以零持仓伪造确定状态。后续确认成交叠加已由 [后续成交验证](V02_SUCCESSOR_POSITION_TRADES_VALIDATION.md) 关闭；本记录只证明“交付后初始仓位”的可追溯重放。

## 严格契约

- 查询必须指定有效账户、目录、目标证券、精确 Listing ID/版本、业务时点与知识截止；SQLCipher 读取时验证 Listing 证券归属、有效代码区间、币种、记录时点和可支持资产种类。
- 仅选取已确认交付、目标证券/Listing/版本/币种完全匹配的 entitlement；数量必须为正整数，成本非负，同一公司行为应用不得重复计入。
- 所有来源公司行为报告在当前请求下重放并与其冻结输入严格相等；任一来源不 Ready 或不一致即拒绝，不接受伪造报告。
- 交付确认不存在或已撤回时返回 Unknown，不把缺事实折算为零数量或零成本。
- 投影的 `cost_basis_version` 固定为 `successor-delivery-position-v1`，输入指纹包含目标请求与全部实际交付 entitlement。
- 不生成交易、现金、实现盈亏、跨币换算或证券目录写入。

## 独立黄金值

母证券 100 股、成本 10,010，3:2 纯换股并经 Human 确认交付后，目标 Listing 重放为已结算 150 股、账面成本 10,010、平均成本 `66.7333333333333333`、实现盈亏 0。撤回交付后，该目标 Listing 不产生假零仓，而是明确 Unknown。

## 验证证据

- 红灯：目标 Listing 请求、只读视图和重放函数尚不存在时核心合同编译失败，日志 `.runtime/validation/v02-successor-position-projection-red.log`。
- 核心公司行为应用 21 passed：覆盖已交付目标持仓、精确平均成本、无合成交易，以及既有公司行为回归。日志 `.runtime/validation/v02-successor-position-projection-core-green-1.log`。
- Core 全量通过。日志 `.runtime/validation/v02-successor-position-projection-core-full.log`。
- SQLCipher 应用合同 13 passed：正确目标 Listing 在关闭重开后仍重放 150/10,010，撤回后明确 Unknown。日志 `.runtime/validation/v02-successor-position-projection-storage-green-1.log`。
- 全部 storage 测试目标编译成功。日志 `.runtime/validation/v02-successor-position-projection-storage-compile-all.log`。
- Core/Storage Clippy 均退出 0；输出仅含项目既有警告。日志 `.runtime/validation/v02-successor-position-projection-core-clippy.log`、`.runtime/validation/v02-successor-position-projection-storage-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,151,488 字节，SHA-256 `35A265B4DDD7F7A25FFB6C997142FC24A92883441DBB5858A8F89D10BA6022F9`。日志 `.runtime/validation/v02-successor-position-projection-windows-build.log`；摘要 `.runtime/validation/v02-successor-position-projection-build-artifact.json`。
- 构建后应用进程 0，1420/5173 端口 0；未启动软件或进行 GUI 点击。

## 未覆盖与下一步

- 当前只重放交付后的初始仓位；后续确认成交的全量卖出接缝见后续验证，费税、冲销、拆并股与收益尚未叠加到此投影。
- 未覆盖多继受证券、跨币成本、现金/混合并购、零股现金、税务选择或配股行权/放弃/出售。
- 无真实公告、账户、API、网络、Android/设备测试、GUI 点击或发布。

下一步应补目标 Listing 部分成交、费税与冲销的独立时序合同，并保持不把公司行为交付伪造成交易。
