# V00 参考行情观察不可变性验证

日期：2026-09-03。对应 MC-03、MC-04、MC-09、MC-12、POC-005 与 ADR-023。状态：本地 ECB 日参考观察的存储完整性已增强；真实网络获取、证券价格、多市场行情、交叉 FX 和投资终端仍未实现。

## 实现

- 保留既有 `reference_observation_probe` Schema 4 原文不变，新增 Schema 5 `reference_observation_immutable_guards`。
- Schema 5 禁止对已保存的参考响应 UPDATE、DELETE 或同一 `(payload_sha256, fetched_at)` 的 REPLACE。来源响应只可追加。
- `repository::append` 先查询既有同一输入；完全相同的重试返回原记录，避免依赖 `INSERT OR IGNORE` 穿过不可变 guard。不同获取时点或不同原文仍保留为新的观察，供原有修订/冲突状态表达。
- 读取继续从原始 XML 重解析、对比保存元数据和哈希。若有人绕过 guard 篡改，读取会失败，不将损坏响应包装为正常汇率。

## 行为证据

1. 先以缺少 `IMMUTABLE_GUARDS_SQL` 的编译错误建立红灯。
2. 升级前写入 Schema 4 的参考观察，升级至 Schema 5 后原观察逐字段保真。
3. 直接 SQL UPDATE、DELETE、`INSERT OR REPLACE` 均被触发器拒绝；相同的 repository 重试仍幂等。
4. 测试专门移除 UPDATE guard 后篡改元数据，`latest` 仍因原文/元数据不一致而拒绝。
5. 共享工程 catalog 的迁移测试证明旧精确金额、OCR 原图/文本和文件原字节/确认时间在迁移至 Schema 5 后保持不变，旧 catalog 仍拒绝降级读取。

## 验证范围

- `cargo test --offline --workspace --all-targets --features foundation-probe,platform-credential-tests`：106 项通过。
- Clippy（`-D warnings`）、Rust fmt 和 `pnpm check` 通过。
- Windows 离线 Tauri 构建通过，`target/debug/nanfeng-zhitou.exe` SHA-256 为 `68bffa11cfbda40d0b44d083fce0f3a95949d66249ad00920510fdff318da482`；只构建，未启动 GUI。
- `scripts/android-build.ps1 -BuildTarget x86_64 -Offline` 通过；APK SHA-256 为 `ac89b7fb32edecbcd7ea768a9f5ccb37ae1323bc864c501d577282a4fc26a0ce`。只读包体核验确认 2 个 x86_64 原生库、ABI、16 KB ELF/ZIP 对齐、Debug 证书和 Manifest 约束通过。没有启动、安装或连接 AVD/设备。

现有 Windows/Android 工程样本本轮没有打开，所以未实际迁移；下次打开该工程 PoC 时会在资料库事务中追加 Schema 5。真实 ECB 请求仍保持暂停，公开 XML fixture 仅是既有固定回归材料；本次没有访问真实账户、报表、API 或外部网络。
