# V02 继受证券实际交付确认（非 GUI）

日期：2026-09-13

## 结论

已在已审阅、已冻结精确 Listing 的 Spin-off/纯换股并购 entitlement 之后增加追加式的 Human 交付确认。确认引用原公司行为应用和完整 entitlement 指纹；只有两者仍一致、继受 Listing 身份完整且当前尚未确认时，报告才将该项标记为 `position_booked=true`。

这不是普通买入或合成成交：不会写入交易、现金或原始证券目录。交付确认可通过另一条追加式 Human 撤回记录取消，报告恢复 `position_booked=false`。目标 Listing 的独立持仓数量/成本及其后续确认成交叠加均由后续增量验证，不能把已确认交付夸成完整功能放行。

## 严格契约

- 仅 Human 且与账户所有者一致的操作人可确认或撤回交付；自动化操作拒绝。
- 确认必须引用当前活跃公司行为应用、精确 entitlement 指纹和 v5 完整 Listing 身份；旧 v3/v4 无 Listing 身份的历史 entitlement 只读可重放，但不能进入新交付路径。
- 交付确认的记录时点不得早于请求知识截止；确认后续查询必须在相应知识截止后才可见。
- 活跃交付在同一公司行为应用上最多一条；重复提交同一命令幂等，伪造或过期指纹拒绝。
- 撤回只能指向更早的交付确认，且同一确认只能撤回一次；主公司行为若被撤回，交付失去活跃来源时 fail closed。
- 交付确认、撤回、公司行为应用均保存在同一不可变 SQLCipher 事实链并参与缓存指纹；不生成成交、现金、已实现盈亏或跨币成本转换。

## 独立黄金值

母证券 100 股、成本 10,010，按 3:2 纯换股得到已冻结的继受 Listing 150 股 entitlement、成本 10,010。Human 提交匹配指纹的交付确认后，报告标为已入账；撤回后恢复待交付。母证券原成交仍为 1 条，现金为 0。

## 验证证据

- 红灯：交付命令、撤回命令及派生已入账状态尚不存在时核心合同编译失败，日志 `.runtime/validation/v02-successor-delivery-red.log`。
- 核心公司行为应用 20 passed：覆盖 Human 门禁、交付/撤回时序、精确指纹、防伪、无合成交易/现金，以及既有公司行为回归。日志 `.runtime/validation/v02-successor-delivery-core-contract.log`。
- Core 全量通过。日志 `.runtime/validation/v02-successor-delivery-core-full.log`。
- SQLCipher 应用合同 13 passed：确认命令幂等、关闭重开仍为已交付、撤回后恢复待交付，交易/现金计数不变。日志 `.runtime/validation/v02-successor-delivery-storage-green-1.log`。
- 全部 storage 测试目标编译成功。日志 `.runtime/validation/v02-successor-delivery-storage-compile-all.log`。
- Core/Storage Clippy 均退出 0；输出仅含项目既有警告。日志 `.runtime/validation/v02-successor-delivery-core-clippy.log`、`.runtime/validation/v02-successor-delivery-storage-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,151,488 字节，SHA-256 `14E6DBD28CA1213B34DB3274BB0B096FC6EC2299AC093826BA9FB1B128A354F5`。日志 `.runtime/validation/v02-successor-delivery-windows-build.log`；摘要 `.runtime/validation/v02-successor-delivery-build-artifact.json`。
- 构建后应用进程 0，1420/5173 端口 0；未启动软件或进行 GUI 点击。

## 未覆盖与下一步

- 确认交付之后的独立持仓投影及其后续确认成交全量卖出接缝由后续验证关闭；部分成交、费税、冲销和收益仍未在目标证券侧完整重放。
- 未覆盖多继受证券、跨币成本、现金/混合并购、零股现金、税务选择或配股行权/放弃/出售。
- 无真实公告、账户、API、网络、Android/设备测试、GUI 点击或发布。

下一步应以这条不可变交付事实继续补齐目标 Listing 的部分成交、费税与冲销；不得伪造普通交易。
