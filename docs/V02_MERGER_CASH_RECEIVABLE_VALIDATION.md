# V02 现金加股票并购：应收确认验证

日期：2026-09-13。范围仅为同币种、精确现金加纯股票对价的本地合成闭环；不启动软件、不接触真实数据、账户、交易、设备或发布。

## 已关闭的最小边界

- 新并购候选冻结股票换股比例、每原单位现金、付款日、继受 Listing 身份和精确继受成本比例；缺付款日、成本比例、继受身份、非整数股票数量、税费/预扣或跨币均拒绝。
- 100 股、账面成本 10,010 的母证券按 `3:2` 换为 150 股继受证券；`4/5` 成本即 8,008，现金应收为 100，剩余成本为 2,002。
- 现金只形成不可变应收 entitlement。Human 可按冻结指纹确认或追加式撤回；自动化、错指纹、重复活跃确认和失去来源均拒绝。
- 应收确认不等于现金入账：`cash_booked=false`，不创建成交、现金账本事实、已实现盈亏或跨币转换，`writes_trades_or_cash=false`。
- SQLCipher 关闭重开、相同确认幂等、撤回后缓存刷新和全库审计均覆盖。撤回后使用同一缓存槽刷新；旧游标缓存应失效，不能把它当作审计通过的有效缓存。

## 验证证据

| 门禁 | 结果 | 日志 |
|---|---|---|
| Core 公司行为合同 | 27/27 通过 | `.runtime/validation/v02-merger-cash-core-full-final.log` |
| SQLCipher 应用合同 | 16/16 通过 | `.runtime/validation/v02-merger-cash-storage-full-final.log` |
| 定向审计、关闭重开、幂等与撤回 | 1/1 通过 | `.runtime/validation/v02-merger-cash-storage-green-3.log` |
| Core/Storage Clippy | 退出 0；仅既有告警 | `.runtime/validation/v02-merger-cash-clippy-final.log` |
| Windows debug/no-bundle 构建 | 退出 0，只构建未启动 | `.runtime/validation/v02-merger-cash-windows-build-final.log` |

构建产物为 `target/debug/nanfeng-zhitou.exe`，57,154,560 字节，SHA-256 `30E8CAD9E0FCF178CD6D4594921401B11CB7324BB9630C6FFF13510E2FA6C6B2`。核对时应用、cargo、rustc 进程及 1420/5173 监听均为 0。

## 仍明确未支持

纯现金并购、零股/现金替代、跨币成本与税务、预扣税、多个继受证券、实际现金到账与既有唯一现金账本的安全映射、真实资料和 GUI 路径均未实现。本增量不放行 V02。
