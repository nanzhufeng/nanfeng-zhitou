# V00 离线依赖与许可发行门禁验证

日期：2026-09-03。对应 MC-12、MC-13 与 D-12。范围是当前工作区已存在的锁文件、已安装的本地元数据和 Android 已解析运行工件；不联网、不下载、不上传、不打包或发布。

## 行为

`scripts/dependency-release-gate.py` 生成可审计、无时间戳的基线 [DEPENDENCY_RELEASE_BASELINE.json](DEPENDENCY_RELEASE_BASELINE.json)。它记录每个组件的精确坐标、当前锁文件及构建配置哈希、Cargo registry checksum 或 pnpm integrity、已安装包清单哈希、声明许可证和证据状态。类别严格分开：Rust、前端、Android 原生和 ML Kit。

`--check-integrity` 比较当前输入、已记录类别和基线自校验哈希；任意锁文件、清单、配置、包元数据或工具策略变化均以退出码 3 拒绝。`--verify-release` 先做相同比较，再只有所有证据与发行义务闭合时才返回 0；未闭合发行资格时返回 2。写入基线只能用于已经审阅的本地依赖状态，不能替代许可证决定。

## 本轮结果

| 类别 | 已锁定对象 | 当前证据状态 |
|---|---:|---|
| Rust | 474 | Cargo.lock checksum 与本地 Cargo.toml 哈希均可对应；448 个许可声明为可选宽松许可，26 个含 MPL/Unicode 或复合义务，仍需 notices/义务确认。 |
| 前端 | 27 | pnpm lock integrity 与本地 package.json 哈希可对应；25 个宽松声明，2 个 MPL 仍需义务确认。 |
| Android 原生 | 83 | 已有坐标、文件大小和 SHA-256；没有逐件本地许可证来源证据，阻止发行。 |
| ML Kit | 7 | 已有坐标、文件大小和 SHA-256；按 ADR-010 的专用条款/隐私披露边界处理，阻止发行直至单独审阅。 |

当前完整性检查成功，基线 SHA-256 为 `64b1bbeb66ab457ba73e4ffcae1cb74f6cc97a19685b6f9d2ef594010e99b2b7`。发行检查按预期失败（退出码 2），阻断项是 Android 原生许可证证据、ML Kit 条款、Rust/前端的 notices/义务、项目自身发行许可未选定及第三方 notices 包缺失。这是正确的拒绝结论，不代表许可证或发布已经通过。

## 合同与边界

`python -X utf8 scripts/test-dependency-release-gate.py` 在临时目录验证：稳定输入可重复校验、Cargo.lock 变动会返回完整性错误、未知 Rust 许可证会阻止发行结论。该测试不读取真实账户、API、Android 设备或正式资料库。

本轮更新 `DEPENDENCY_INVENTORY.json` 仅重读已下载 Cargo manifests 与已安装 pnpm package manifests；Android 清单复用现有离线解析的 x86_64 Debug 运行工件，不重新解析或下载 Gradle 依赖。没有联网刷新许可证、漏洞数据库或依赖版本。正式发布仍需确定本项目许可、生成并审核 notices、取得 Android/ML Kit 的准确分发依据、完成漏洞审计和目标平台包审计。
