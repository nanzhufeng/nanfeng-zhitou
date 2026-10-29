# 当前依赖与采用依据

范围：V00 原语/加密存储及 Tauri/React 工程窗口。版本真相为 Cargo.lock 与 pnpm-lock.yaml；当前没有采用 AGPL/EPL 产品源码。

| 依赖 | 本轮锁定版本 | 用途 | 已检查的许可声明 |
|---|---|---|---|
| rust_decimal | 1.43.0 | 精确十进制与严格边界 | MIT |
| serde / serde_json | 1.0.229 / 1.0.151 | 类型化 JSON 边界 | MIT OR Apache-2.0 |
| rusqlite / libsqlite3-sys | 0.40.2 / 0.38.2 | 本地 SQLCipher 连接、事务、备份 | Rust 包 MIT；内嵌 SQLCipher 为 BSD-3-Clause，不能只保留包装库许可 |
| openssl-src / openssl-sys | 300.6.1+3.6.3 / 0.9.117 | 编译内嵌加密后端 | 包声明 MIT/Apache-2.0、MIT；内嵌 OpenSSL 3.6.3 另含 Apache-2.0 许可 |
| zeroize | 1.9.0 | 密钥内存生命周期 | Apache-2.0 OR MIT |
| getrandom | 0.3.4 | 系统随机密钥 | MIT OR Apache-2.0 |
| sha2 | 0.10.9 | 迁移/内容完整性标识 | MIT OR Apache-2.0 |
| thiserror | 2.0.20 | 类型化错误 | MIT OR Apache-2.0 |
| tempfile | 3.27.0 | 隔离目录、备份原子发布暂存 | MIT OR Apache-2.0 |
| keyring-core / windows-native-keyring-store | 1.0.0 / 1.1.0 | Windows 本机凭据，不启用 search 特性 | MIT OR Apache-2.0 |
| tauri / tauri-build | 2.11.5 / 2.6.3 | 桌面窗口、类型化命令和构建 | Apache-2.0 OR MIT |
| windows | 0.61.3 | Windows 通知工程探针，复用既有锁定包 | MIT OR Apache-2.0 |
| @tauri-apps/api / cli | 2.11.1 / 2.11.4 | 前端 IPC 与开发构建工具 | Apache-2.0 OR MIT |
| react / react-dom | 19.2.8 | 工程窗口 | MIT |
| vite / typescript | 8.2.2 / 7.0.2 | 前端构建与类型检查 | MIT / Apache-2.0 |

本轮已从已下载发布包检查全部 474 个锁定第三方 Rust 包的 Cargo.toml 许可字段、27 个本机安装前端包的 package.json 声明，没有缺失，详见 [DEPENDENCY_INVENTORY.json](DEPENDENCY_INVENTORY.json)。计数包含跨平台/可选依赖，不能当作 Windows 最终编入数量。未下载或未安装的平台前端二进制包不在“27 个已安装”范围内。

传递依赖含 5 个 MPL-2.0 包（cssparser、cssparser-macros、dtoa-short、option-ext、selectors），不是全部 MIT；当前直接使用上游未修改发布包。分发时须保留所需声明并完成相应源码可获得性义务核对；可选多许可依赖也要记录实际采用许可。二进制最终许可材料、漏洞检查与安装包审计仍待发布阶段。

SQLCipher 使用内嵌源码编译，不使用商业试用二进制。当前 SQLite 基线 3.51.3，真实桌面查询 cipher_version 为 4.14.0 community。普通 SQLite backup API 不适用于加密库，本项目使用 sqlcipher_export；Windows 已知内存选项缺陷见 ADR-004。

开发工具：Strawberry Perl 5.42.2.1 便携包，SHA-256 为 32d83be90cf04b807cfb9477482bc36302cdee6f5b04cf57e81adecbd8f07898。它只存在于忽略的 .tools，依据官方 releases.json 校验，不随产品分发。

Windows 凭据及桌面 PoC 已通过定向运行验证；Android/macOS 依赖目前只有下载/声明检查，没有构建或设备验收。项目自己的对外分发许可尚未选择，当前工作区 publish=false。

## D-12 离线发行门禁

[DEPENDENCY_RELEASE_BASELINE.json](DEPENDENCY_RELEASE_BASELINE.json) 是当前已审阅本地输入的可重跑基线，逐项保留 Rust、前端、Android 原生与 ML Kit 的版本、锁定/包体哈希、许可证声明及证据状态。它不是许可证选择或法律意见。常规只读核验执行：

```powershell
python -X utf8 scripts/dependency-release-gate.py --check-integrity
python -X utf8 scripts/dependency-release-gate.py --verify-release
```

前者只有输入与基线一致才返回 0；后者在本项目当前状态预期返回 2，拒绝“可发行”结论。依赖变更获得单独审阅后，先在离线已安装元数据上更新 `DEPENDENCY_INVENTORY.json`，核对变化和完整许可证依据，再用 `--write-baseline` 固化新状态。不得以刷新基线掩盖未知许可证、缺失来源、ML Kit 条款或 notices 缺口；更新依赖所需联网行为仍须按当时授权另行执行。

## D-02 本机身份服务依赖

2026-09-09：新增独立 workspace `@nanfeng/identity-service`，精确依赖 Better Auth 1.7.3（MIT），完整原文保留于 apps/identity-service/BETTER_AUTH_LICENSE.md。Node 24.15.0 内置 SQLite，无新 Rust 依赖。选择范围与 Workers/D1 未验证事项见 ADR-056；沿用默认密码算法。官方 npm audit 本轮返回 0 已知漏洞，不等于完整安全审计或发行许可。传递依赖保留 pnpm lock 与安装清单；发行门禁仍须保留既有未完成条款，不因本轮通过而放行。
