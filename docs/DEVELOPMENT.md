# 开发与隔离验收

实现范围和业务规则见 [合同索引](CONTRACT_INDEX.md)，当前环境及已通过的验收见 [项目状态](PROJECT_STATUS.md)。下面的 V00/V02 工程用例保留历史环境和隔离测试路径。

## 基础领域与历史隔离用例

单账户/单币种现金计算见 [V00_CASH_CALCULATION_VALIDATION.md](V00_CASH_CALCULATION_VALIDATION.md)、ADR-021。core::cash_projection重放明确期初后的已确认现金；cash_analysis将资金解释与估值独立处理；xirr是唯一非线性近似边界。存储使用 `save_analysis` / `read_analysis`，保存输入及精确事件引用，结果按原known_seq重算；外部流总额/盈亏采用精确批次净额。含计算表的现金备份为数据4/审计4，旧v2/v3仍严格兼容。新cash_analysis.sql只安装新临时catalog，不升级已有App样本。定向合同：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-core','-p','nanfeng-storage','--test','cash_projection_contract','--test','cash_analysis_contract','--test','xirr_contract','--test','cash_analysis_process_contract','--features','platform-credential-tests')`；进程81/82代表封口前/提交后退出。当前无真实证券持仓、费税、FX或多币种收益。

证券身份最小合同见 [V00_SECURITY_IDENTITY_VALIDATION.md](V00_SECURITY_IDENTITY_VALIDATION.md)：core/storage securities 分离 Instrument、Listing 与人工映射候选；时间线以事务末尾封口，按发布顺序重放。本地目录不是账户/用户或全局主库。只对新临时 catalog 安装 securities.sql，不挂入现有工程 catalog。定向合同：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-core','-p','nanfeng-storage','--test','securities_contract','--test','securities_process_contract','--features','platform-credential-tests')`。独立进程 71/72 为封口前/提交后退出，74/73 为人工决定事务内/提交后退出。没有产品证券页面或真实市场主数据接入。

账户/币种生命周期见 [V00_ACCOUNT_CURRENCY_VALIDATION.md](V00_ACCOUNT_CURRENCY_VALIDATION.md)：storage::accounts 负责显式登记、启停和开户/启用/关闭，事件模块不再登记任意字符串上下文。新隔离catalog先装原events.sql再装accounts.sql；旧库非空时拒绝，不能借此升级真实资料。不含证券目录/计算表时现金数据/审计仍为2，安装目录后为3，安装计算表后为4，算法仍1；专用恢复入口严格检查实际结构对应版本。现金v1材料保留，尚无自动映射工具。最小合同：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-core','-p','nanfeng-storage','--test','accounts_contract')`，独立生命周期中断沿用 events_process_contract 的 exit61/62。

现金备份恢复使用 `VerifiedCashBackup::new` → 审阅 `audit()` → `restore_to_new`，禁止现金调用方跳过全库审计直接选通用无领域门禁回调。合同命令：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-storage','--test','cash_recovery_contract','--test','cash_recovery_process_contract','--features','platform-credential-tests')`。独立进程退出43模拟发布后未回执，恢复码只经匿名管道；详见 [全库审计与恢复证据](V00_CASH_RECOVERY_VALIDATION.md)。

最小现金事实合同见 [V00_CASH_EVENT_VALIDATION.md](V00_CASH_EVENT_VALIDATION.md)。`core::events` 负责状态机，`storage::events` 负责事务与迁移片段。运行：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-core','-p','nanfeng-storage','--test','events_contract','--test','events_process_contract','--features','platform-credential-tests')`。仅使用新临时库和随机 Windows 测试凭据；events-process-probe 的退出 41/42 分别为事务内/提交后故障注入。事件迁移尚未挂入工程或正式应用 catalog，不要用它升级已有样本。

## Windows 工具链

- 当前验证环境：Node 24.15.0、pnpm 11.19.0、Rust/Cargo 1.97.0、x86_64-pc-windows-msvc、Visual Studio 2022 Build Tools、Edge WebView2。
- 工作区最低 Rust 为 1.89，以使用标准库跨进程文件锁；其他平台仍需独立验证。
- [Tauri 官方前置条件](https://v2.tauri.app/start/prerequisites/) 要求 MSVC 和 WebView2。工程窗口已通过本机原生 IPC/存储验证，详见 V00_FOUNDATION_VALIDATION.md；尚非完整产品验收。
- SQLCipher 使用 rusqlite 的 bundled-sqlcipher-vendored-openssl 特性，在项目内构建加密后端。所选版本由 Cargo.lock 固定。
- [OpenSSL 的 Windows 构建说明](https://docs.rs/crate/openssl-src/300.6.1%2B3.6.3/source/openssl/NOTES-PERL.md) 要求与编译目标一致的 Perl。Git 附带的 Cygwin Perl 不作为 MSVC 构建工具。
- [Strawberry Perl 官方发布清单](https://strawberryperl.com/releases.json) 的 5.42.2.1 便携包由 bootstrap-windows.ps1 下载并校验 SHA-256；只提取所需目录到 .tools，不改全局 PATH/注册表，不打入 App 安装包。

## 命令

```powershell
pwsh -NoProfile -File scripts/bootstrap-windows.ps1
./scripts/cargo.ps1 test -p nanfeng-core -p nanfeng-storage
./scripts/cargo.ps1 @('fmt', '--all', '--', '--check')
./scripts/cargo.ps1 @('clippy', '--workspace', '--all-targets', '--features', 'foundation-probe', '--', '-D', 'warnings')
pnpm install --frozen-lockfile
pnpm check
./scripts/app.ps1 -Mode build
./scripts/app.ps1 -Mode dev
./scripts/app.ps1 -Mode release -PlanOnly
```

`app.ps1 -Mode build` 是本地 Debug；需要旧工程探针时显式加 `-FoundationProbe`。Windows 普通 Release 使用 `app.ps1 -Mode release`，按 [Windows Release 合同](G06_WINDOWS_RELEASE_ENTRY_20260929.md) 核对固定缓存、产品 EXE、身份服务与解析资源。构建记录与真实 Windows 交付分别核验。

系统凭据真实写入测试单独运行：`./scripts/cargo.ps1 test -p nanfeng-storage --features platform-credential-tests --test credential_contract`。只创建随机 ID 的本应用测试凭据，测试后删除；普通测试不接触凭据存储。不枚举现有密钥，不打印密钥值。

跨进程/故障恢复测试：`./scripts/cargo.ps1 test -p nanfeng-storage --features platform-credential-tests --test managed_process_contract`。vault-process-probe 是受该特性控制的测试辅助程序，不进入桌面安装包。测试中的非零子进程退出码是明确的故障注入，父测试负责核对恢复和清理。

可移交恢复合同：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-storage','--test','recovery_contract')`。Windows 独立进程恢复：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-storage','--test','recovery_process_contract','--features','platform-credential-tests')`。后者只用新 TempDir/随机平台测试凭据，移除这些原测试密钥以演练设备密钥丢失，恢复材料通过匿名 stdin 管道传递并不落盘；退出 31/32 分别表示发布前/后故障注入。recovery-process-probe 仅是特性控制的测试辅助进程，不用于真实资料或安装包。详见 [恢复格式与证据](V00_RECOVERY_VALIDATION.md)。

早期工程恢复用例使用 `ManagedVault::create_recovery_backup` → `VerifiedBackup::open_in` → 审阅 `audit()` → `restore_to_new`。恢复码保持独立保管；现行入口及资料范围按 [MC-09](MASTER_CONTROL_PLAN.md#mc-09) 与 [MC-19](MASTER_CONTROL_PLAN.md#mc-19)。

工程探针的 Windows 恢复界面用合成资料验证，证据见 [V00 恢复工程记录](V00_RECOVERY_UI_VALIDATION.md)。现行产品通过「数据与备份」分开处理普通资料、私人资产和应用配置。

桌面持久化探针仅写入 `com.nanzhufeng.zhitou.poc/foundation-managed-v1` 的 AppLocalData 目录，平台密钥为本应用随机 Local 凭据。可保存后重启、读取、轮换；当前保留样本用于继续验收，详见 V00_MANAGED_STORAGE_VALIDATION.md。

Windows 通知工程验证先显式运行 `./scripts/register-notification-probe.ps1`，仅准备当前用户的本应用 PoC 通知名称及带相同 AppUserModelId 的开始菜单快捷方式；已有目标不一致时拒绝覆盖。随后从工程窗口点击“发送验证通知”“核对本次通知”。只查询固定本应用身份、固定 Tag/Group 与本次随机工程标识，保留提交、历史存在、异步失败和激活的不同状态，不更改系统通知开关。当前边界及保留注册项见 V00_NOTIFICATION_VALIDATION.md。

通知激活增量增加 `./scripts/register-notification-probe.ps1 -InspectOnly` 只读检查。实际准备还会注册本应用当前用户 COM 服务器，并为经验证的旧自有快捷方式追加激活 CLSID、保留旧原件备份；不覆盖外来注册。当前现场已完成这次升级，见 [真实注册与启动记录](V00_NOTIFICATION_REGISTRATION_VALIDATION.md)。正常工程窗口会启动本进程 MTA 接收器并在退出时撤销；系统冷启动参数只用于注册命令，不是一般用户操作入口。发送动作已被自动审批拒绝，等直接授权被识别后再做，不以脚本发送或 COM 模拟替代。

工程请求与首次激活回执位于 AppLocalData 下 notification-receipts-v1，仅含随机 ID/PID/时间；重复不覆盖、损坏拒绝，不读取 CSV/账本。窗口回传成功和错误快照，历史回执保留原首次时间。实际用户点击与冷启动必须另有当前 EXE 指纹/进程/窗口证据，不能用临时 COM 类合同替代。

当前 Debug EXE 的 `--inspect-notification-probe-identity` 只读核对身份；`--prepare-notification-probe-identity` 创建或核对同一快捷方式；`--send-notification-probe` 发送合成提醒并查询本次记录；`--cleanup-notification-probe` 只移除本应用固定工程 Tag/Group 并复核不存在。这些参数仅在 Windows foundation-probe 特性下提供，不接受任意应用、路径或内容。清理不注销工程身份，不清空其他提醒；工程快捷方式不构成正式安装/卸载或冷启动激活流程。

Windows 文件工程入口只选择本地 UTF-8 TXT/CSV 合成文件，最多 1 MiB；选中后先校验/预览，明确勾选确认后才向隔离 SQLCipher 保存原字节与审阅版本。验证范围见 [Windows 文件记录](V00_WINDOWS_FILE_VALIDATION.md)。全工作区测试含多个特性时用 `./scripts/cargo.ps1 @('test', '--workspace', '--all-targets', '--features', 'foundation-probe,platform-credential-tests')`，避免 PowerShell 把逗号拆为测试过滤参数。

更新依赖后运行 `cargo fetch` 和 `python scripts/dependency-inventory.py`，记录锁文件与许可证声明。其结果不是完整分发许可或安全审计。

Windows 参考汇率工程入口由 `crates/market-data` 拥有来源合同及追加保存，原生 `ecb_http` 只请求固定 ECB 官方日 XML；页面不传 URL、不解析金额。手动“获取并保存参考汇率”会联网并写入隔离样本；“读取本地参考汇率”不联网。新来源表属于共用工程 Schema 4，打开已有工程资料库时按原迁移协议追加；旧 Schema 1–3 SQL 不改。执行真实抓取须具备自动审批能识别的直接用户授权，目前 GUI 抓取两次被拒绝，未绕过。实际边界见 V00_MARKET_DATA_FEASIBILITY.md。

来源合同与加密往返：`./scripts/cargo.ps1 test -p nanfeng-market-data --test ecb_contract`。固定官方 XML 样本及来源说明位于 crates/market-data/tests/fixtures；单测不联网、不接触既有 Windows/Android 样本。缓存标旧阈值只是工程保守策略，不包含 TARGET 日历或交叉汇率计算。Android 目前不暴露 FX 按钮/HTTP 请求，只共用 Schema 4 与数据代码；独立 AVD 的 Schema 2→3→4 升级已通过，见 V00_ANDROID_SCHEMA_UPGRADE_VALIDATION.md，其他设备/ABI仍须独立验收。

## Node 测试入口

从仓库根目录运行既有测试脚本，或用通用入口运行临时 Node 回归。

```sh
npm --prefix apps/desktop-mobile run test:google-account
npm --prefix apps/desktop-mobile run test:node -- --test src/GoogleAccountEntry.interaction.mjs
npm --prefix apps/desktop-mobile run test:node-guard
```

每次 Node 调用默认使用 2 GiB V8 旧生代堆上限、3 GiB 测试进程树内存阈值和 120 秒超时。macOS 优先采样物理内存占用并同时检查 RSS。堆外分配和测试启动的子进程也计入阈值。超限后的清理只针对本轮测试进程树。退出码 137 表示内存超限，124 表示超时，125 表示监测或清理异常。测试原有的退出码会保留在未触发守卫的运行里。

需要收紧资源限制时，从 `apps/desktop-mobile` 直接运行 `node ../../scripts/run-node-test.mjs --memory-mib 768 --timeout-ms 45000 -- --test src/GoogleAccountEntry.interaction.mjs`。阈值只能收紧，超时时间可按测试需要调整。每轮的命令、测试输出、终止原因和内存峰值写入 `.runtime/node-test-logs/`，单轮测试正文上限为 2 MiB。优先使用合成资料，测试参数和输出均应避免凭据与真实账本。

## 升级与维护核对

1. 用 [合同索引](CONTRACT_INDEX.md) 确认唯一领域所有者和受影响入口。文档、源码现状、冻结历史和验收状态分别更新。
2. 涉及数据格式时，在隔离副本上验证现有版本打开、已发行迁移、升级后冷重开及恢复。已发行脚本和冻结事件需要保持可识别性，追加变更由现有兼容层处理。正式资料保持原 owner、来源和引用。
3. 涉及模型目录时同步核对前端型号、核心路由、原生测试授权与历史兼容。涉及设置或权限时从正常入口覆盖访客、当前身份、返回、取消与失败。
4. 交付分别记录工作区源码、构建包、系统覆盖与真实业务证据。签名和备份范围按发行身份及资料所有者核对。沿原回执复用已证结论，缺口留在 [项目状态](PROJECT_STATUS.md)。

## Android 构建、验证与覆盖

- macOS 构建使用 `python3 scripts/android-build-mac.py --release --target aarch64`。该入口要求 Node 24.15 至 24.x，可用 `NANFENG_NODE` 指向受控版本，工具链按脚本及项目锁文件检查。
- Windows 隔离构建沿 `scripts/android-build.ps1`，原签名正式构建入口见 [Android 签名合同](ANDROID_RELEASE_SIGNING.md)。
- 构建只产出 APK。正式包由 `scripts/verify-android-package.py --release` 检查包名、签名、ABI、不可调试和对齐。主设备按签名合同保数据覆盖；隔离 AVD 按 [AVD 政策](ANDROID_QA_RUNTIME_POLICY.md) 管理。所有环境永久禁止 `connected*AndroidTest`。
- 账本、恢复和迁移验证使用临时合成数据。升级检查对应的已发行迁移兼容、恢复内容与原身份，不能只比较界面或 APK 版本号。

以下 Windows NDK、盘符和工程探针说明供对应开发环境使用。

已验证项目本地 NDK 29/API 36、共享 Android Studio jbr 21 和 x86_64/aarch64 Rust target 的构建组合，详见 [Android 构建与运行记录](V00_ANDROID_BUILD_VALIDATION.md) 及 [arm64 静态核验](V00_ANDROID_ARM64_VALIDATION.md)。现可在物理中文项目根直接执行 `pwsh -NoProfile -File scripts/android-build.ps1 -BuildTarget x86_64 -Offline` 或改为 `-BuildTarget aarch64`；入口自动准备所需 ASCII 别名并核对/回收，见 [盘符生命周期验证](V00_ANDROID_BUILD_ALIAS_VALIDATION.md)。

现有依赖齐备时加 `-Offline`，对 Cargo 和项目 Gradle home 启用离线依赖解析；缓存缺失时失败，不自动联网补齐。随机 Gradle init 以独占方式创建、退出时按哈希核对清理，环境变量只在本进程设置。它不是系统网络沙箱；仍应遵守联网授权边界。

打包后运行 `scripts/verify-android-package.py`，指定 `--apk`、`--abi`、预期 `--expected-certificate` 和尚不存在的 `--output`。该入口只读检查所有包内原生库/当前 target 哈希、ELF/ZIP 16 KB 对齐、动态依赖名称、签名和工程 Manifest；不接触设备。具体 arm64 命令、指纹和运行证据边界见上述报告。

自动别名默认 N:，占用时拒绝，不覆盖/复用已有驱动器或映射；需要时用 `-AliasDrive M` 显式指定另一空闲盘符。退出只回收本轮创建且 Unicode 所有权未变的映射；若有本项目工具继续使用则保留并报错。此前手动别名调用仍可使用，其映射由调用者管理。源码、SDK、缓存均留在同一项目目录，不复制完整编译树。本次结束 N: 已回收。

只运行别名合同：`pwsh -NoProfile -File scripts/test-android-build-alias.ps1 -Output .runtime/evidence/android-alias-recheck.json`；输出须不存在，默认测试盘符须空闲。测试仅在项目 .runtime 创建合成目录和暂时映射，覆盖成功、异常、子进程非零、占用拒绝与归属变化，不启动编译或 Android 工具。

脚本先让 Tauri 编译；只有已识别的“编译完成后符号链接权限不足”转为 ELF 依赖检查、文件复制/哈希确认及 Gradle 打包，其他错误失败。过程级 Java/Perl/Cargo 环境变量结束后恢复。当前 Debug APK 只供本项目隔离模拟器，不能部署到主设备或视为正式版本；不运行 connected*AndroidTest。

命令出现大量原生输出时先重定向至 .runtime/logs，保存 `$LASTEXITCODE` 后再汇总日志，避免后续汇总命令掩盖失败。MSVC 的 DLL 导入库创建提示会被当前 Rust 记录为 linker_messages 警告；不会把它称为编译错误。

使用现有项目构建缓存。工程 PoC 的 ECB 与 IBKR CSV 样本核对只适用于对应记录；当前行情、券商与 AI 的生产入口和真实服务验证见 [合同索引](CONTRACT_INDEX.md) 与 [项目状态](PROJECT_STATUS.md)。真实样本、凭据和正式账本不传给测试夹具。

环境错误不算行为测试红灯，编译/单测通过也不代表真实桌面、设备、账户或正式发布完成。便携依赖和构建结果由本项目管理；本仓库尚未选择对外分发许可，所有 crate 禁止发布到包注册表。

成交交收现金影响的 V02 工程起点见 [V02_TRADE_CASH_EFFECT_VALIDATION.md](V02_TRADE_CASH_EFFECT_VALIDATION.md)、ADR-032：它是与不可变现金事件账显式关联的可复算视图，要求明确期初现金；该收据只证明当时的交收现金路径。

期初及截点余额对账见 [V02_OPENING_BALANCE_RECONCILIATION_VALIDATION.md](V02_OPENING_BALANCE_RECONCILIATION_VALIDATION.md)、ADR-033：声明余额是不可变证据，成交对账只报告结果，不生成校正现金。

完整交易账本协调层的 V02 工程起点见 [V02_TRADE_LEDGER_REPLAY_VALIDATION.md](V02_TRADE_LEDGER_REPLAY_VALIDATION.md)、ADR-034：它统一读取成交、持仓、交收效果与声明余额，不产生调账或事实写入。

公司行为人工审阅提案见 [V02_CORPORATE_ACTION_PROPOSAL_VALIDATION.md](V02_CORPORATE_ACTION_PROPOSAL_VALIDATION.md)、ADR-035：本阶段不自动入账。
