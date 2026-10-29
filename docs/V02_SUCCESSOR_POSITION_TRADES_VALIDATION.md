# V02 继受证券目标 Listing 后续成交叠加（非 GUI）

日期：2026-09-13

## 结论

已确认交付的 Spin-off/纯换股并购继受证券，现可作为目标 Listing 的可追溯开仓来源，并按时间顺序叠加该 Listing 已确认的真实成交。交付本身仍不是成交：不合成买入、现金或成交记录。

若目标 Listing 的成交早于首个交付、与交付同毫秒，或未结算成交跨越交付时点，重放明确拒绝。这样不会把时间关系不确定的真实成交错误归入继受持仓。

## 严格契约

- 只读取与查询账户、目录、证券、Listing ID/版本和币种完全一致的确认成交；每一笔仍按既有有效成交链与移动平均成本规则重放。
- 交付数量与转入成本只在其冻结公司行为生效时点进入仓位；成交必须严格晚于首个交付，且不能与任一交付时点相同或以未结算状态跨越交付时点。
- 交付事实继续由公司行为报告、Human 确认和精确 entitlement 指纹证明；撤回后不把来源当作持仓，也不回填假零仓。
- 投影版本为 `successor-delivery-position-v2-target-trades`。它是只读确定性重放，不写入成交、现金、公司行为应用或证券目录。

## 独立黄金值

母证券 100 股、成本 10,010，经 3:2 纯换股并由 Human 确认交付后，目标 Listing 的开仓为 150 股、成本 10,010。其后真实确认卖出 150 股、单价 80、费税为零，重放结果为数量 0、成本 0、实现盈亏 1,990；系统没有生成任何合成买入。

## 验证证据

- 红灯：后续目标成交重放函数不存在时，核心合同编译失败；日志 `.runtime/validation/v02-successor-position-trades-red.log`。
- Core 定向合同原始 22 passed：覆盖交付开仓后全量卖出、0/0 终态、1,990 实现盈亏及无合成买入；日志 `.runtime/validation/v02-successor-position-trades-core-green-2.log`。
- 追加冲销与部分成交合同后，Core 公司行为合同 24 passed：目标卖出被追加式冲销后恢复 150/10,010/损益0；成本9,900的150股交割仓卖出60股（费税各1）后为90/5,940/均价66/损益838，且不生成合成交易；日志 `.runtime/validation/v02-successor-position-trade-reversal-core-full.log`、`.runtime/validation/v02-successor-position-partial-sale-core-full.log`。
- Core 全量通过；日志 `.runtime/validation/v02-successor-position-trades-core-full.log`。
- SQLCipher 应用合同 14 passed：关闭重开后读取目标 Listing 的真实卖出，仍得到 0/0/1,990；追加冲销后恢复150/10,010/损益0；部分卖出含费税在关闭重开后保持90/5,940/损益838；其后真实买入30股@69保持120/8,010/均价66.75/损益838；日志 `.runtime/validation/v02-successor-position-trades-storage-green-2.log`、`.runtime/validation/v02-successor-position-trade-reversal-storage-green-1.log`、`.runtime/validation/v02-successor-position-later-buy-storage-full.log`。
- 全部 storage 测试目标编译成功；日志 `.runtime/validation/v02-successor-position-trades-storage-compile-all.log`。
- Core/Storage Clippy 均退出 0；日志 `.runtime/validation/v02-successor-position-trades-core-clippy.log`、`.runtime/validation/v02-successor-position-trades-storage-clippy.log`。严格 `-D warnings` 额外揭出仓库既有 9 项非本增量警告，保留在 `.runtime/validation/v02-successor-position-trades-core-clippy-strict-baseline.log`；新增 `action_application` 路径未出现警告。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,151,488 字节，SHA-256 `58E45F9BC833BDAA03FFEA8E450D29B103DCFDB5BF04E05290E9EB1C3B4BB4C1`；日志 `.runtime/validation/v02-successor-position-trades-windows-build.log`，摘要 `.runtime/validation/v02-successor-position-trades-build-artifact.json`。
- 构建后应用、cargo、rustc 进程均为 0，1420/5173 监听端口为 0；软件未启动，未做 GUI 点击。

## 未覆盖与下一步

- 本轮黄金合同覆盖继受开仓后的全量卖出、其追加式成交冲销、部分卖出含费税及其后真实买入，并已在 SQLCipher 关闭重开后复核。后续公司行为、跨币成本与收益报告仍须各自补独立合同，不能由这一次通过推定完成。
- 现金/混合并购、零股现金、配股行权/放弃/出售、多继受证券、真实公告/账户/API、GUI 和发布仍未覆盖。

下一步从目标 Listing 成交冲销与部分成交的 fail-closed 时序边界开始，保持不将公司行为交付伪造成交易。
