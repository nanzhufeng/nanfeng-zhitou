# V02 继受证券 Listing 身份冻结（非 GUI）

日期：2026-09-13

## 结论

Spin-off 与纯换股并购的新应用现不再只保存继受证券 ID，而是同时冻结具体 Listing ID 和版本。SQLCipher 写入口会用本地证券目录验证该 Listing 确实属于指定继受证券、在公司行为生效日有效、记录时点不晚于知识截止，并与母证券成本币种一致。

本增量仍不把继受 entitlement 冒充已入账持仓，`position_booked=false` 保持不变。它关闭的是跨证券实际入账前最危险的身份歧义，为后续原子交付投影建立确定目标。

## 严格契约

- 新 Spin-off/并购候选必须同时提供合法的继受 Listing ID 与正版本号；缺一个、缺两个或格式无效均阻断。
- 存储预览必须从同一本地证券目录解析继受证券与精确 Listing 版本，不能只相信表单 ID。
- 继受证券种类当前只允许股票、ETF 或存托凭证；Listing 必须属于指定证券，并在公司行为生效时点覆盖有效代码区间。
- 继受证券与 Listing 的记录时点都不得晚于请求知识截止，防止用未来身份解释历史公司行为。
- 当前只允许继受 Listing 币种与母证券成本币种一致；跨币成本转换没有明确 FX/税务证据时 fail closed。
- 新候选版本为 `corporate-action-application-v5-successor-listing-identity`，提案与报告冻结 Listing ID/版本。
- 历史 v3 Spin-off 与 v4 纯换股记录缺少 Listing 字段时仍可验证、重放和读取；同样缺字段的新命令不能创建，避免以兼容路径绕过新门禁。
- 不生成交易、现金或继受证券已入账持仓，不修改原始证券目录和公司行为来源。

## 验证证据

- 红灯：新字段、v5 版本和冻结输出尚不存在时编译失败，日志 `.runtime/validation/v02-successor-listing-identity-red.log`。
- Core 公司行为应用 19 passed：覆盖新身份必填、字段冻结、历史 v4 可重放但不可新建，以及既有配股、拆并股、Spin-off、并购和分红。日志 `.runtime/validation/v02-successor-listing-identity-core-contract.log`。
- Core 全量通过。日志 `.runtime/validation/v02-successor-listing-identity-core-full.log`。
- SQLCipher 应用合同 12 passed：未知 Listing、属于另一继受证券的 Listing 均拒绝；正确同币种版本可预览，Spin-off/并购关闭重开保持精确。日志 `.runtime/validation/v02-successor-listing-identity-storage-contract.log`。
- 全部 storage 测试目标编译成功。日志 `.runtime/validation/v02-successor-listing-identity-storage-compile-all.log`。
- Core/Storage Clippy 均退出 0；输出仅含项目既有警告。日志 `.runtime/validation/v02-successor-listing-identity-core-clippy.log`、`.runtime/validation/v02-successor-listing-identity-storage-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,151,488 字节，SHA-256 `AB1C46FA7A2873D399D5F68307C502DF02AA23B66A4FEAB06207269AE8580D99`。日志 `.runtime/validation/v02-successor-listing-identity-windows-build.log`；摘要 `.runtime/validation/v02-successor-listing-identity-build-artifact.json`。
- 构建后应用进程 0，1420/5173 端口 0；未启动软件或进行 GUI 点击。

## 未覆盖与下一步

- 继受 entitlement 尚未进入目标 Listing 的独立持仓投影；报告仍明确未入账。
- 尚无跨父/子证券的原子交付确认、撤回、目标持仓重放和备份恢复合同。
- 未覆盖跨币成本、现金/混合并购、零股现金、配股行权/放弃/出售或真实券商交付。
- 无真实公告、账户、API、网络、Android/设备测试、GUI 点击或发布。

下一步以当前冻结的精确 Listing 身份为目标，建立不伪造成交的跨证券交付事实与确定性持仓投影。
