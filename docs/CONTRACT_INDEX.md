# 南枫智投合同索引

先找到领域正文，再核对当前源码和与版本对应的验收证据。变更权限、应保持的规则和已经观察到的行为按 [MC-00](MASTER_CONTROL_PLAN.md#mc-00) 判定。[项目状态](PROJECT_STATUS.md) 记录能力及验证层级，[当前交接](CURRENT_HANDOFF.md) 记录工作现场。[决策记录](decision-log.md) 用于追溯变更原因。

## 权威正文与实际所有者

| 范围 | 规则维护处 | 核对实现的起点 |
|---|---|---|
| 产品范围、平台、模块边界 | [MC-01](MASTER_CONTROL_PLAN.md#mc-01)、[MC-02](MASTER_CONTROL_PLAN.md#mc-02)、[MC-03](MASTER_CONTROL_PLAN.md#mc-03)、[MC-14](MASTER_CONTROL_PLAN.md#mc-14) | [原生应用入口](../apps/desktop-mobile/src-tauri/src/lib.rs)、[工作台](../apps/desktop-mobile/src/InvestmentWorkspace.tsx) |
| 普通与私人资料、Google 账号、设备与资产验证 | [MC-09](MASTER_CONTROL_PLAN.md#mc-09)、[Google 账号 ADR](ADR_GOOGLE_ACCOUNT_20261022.md)、[资产验证时窗 ADR](ADR_ASSET_AUTHENTICATION_WINDOW_20261102.md) | [移动身份](../apps/desktop-mobile/src-tauri/src/mobile_identity.rs)、[Android 资产授权](../apps/desktop-mobile/src-tauri/src/android_asset_access.rs)、[原生时窗控制器](../apps/desktop-mobile/src-tauri/gen/android/app/src/main/java/com/nanzhufeng/zhitou/poc/AssetAccessController.kt) |
| 现金、成交、持仓、定存、基金、公司行为、收益与估算 | [MC-04](MASTER_CONTROL_PLAN.md#mc-04)、[MC-05](MASTER_CONTROL_PLAN.md#mc-05)、[研究和账户分析范围](FULL_RESEARCH_ACCOUNT_SCOPE_20261108.md)；细则按业务主题查相应 ADR | [账本工作流](../crates/storage/src/ledger_workflow.rs)、[收益读取与投影](../crates/storage/src/portfolio_returns.rs)、[账户分析](../crates/storage/src/account_analysis.rs) |
| 证券目录、市场数据、IBKR、后台调度 | [MC-08](MASTER_CONTROL_PLAN.md#mc-08)、[MC-14](MASTER_CONTROL_PLAN.md#mc-14)、[MC-19](MASTER_CONTROL_PLAN.md#mc-19) | [公开市场](../apps/desktop-mobile/src-tauri/src/public_market.rs)、[Flex 月报](../crates/core/src/broker_flex_month.rs)、[IBKR 凭据](../crates/storage/src/broker_credentials.rs)、[后台调度](../apps/desktop-mobile/src-tauri/src/identity_watch_scheduler.rs) |
| 研究、证据、估值、机会、日志、复盘和会议 | [MC-06](MASTER_CONTROL_PLAN.md#mc-06)、[研究和账户分析范围](FULL_RESEARCH_ACCOUNT_SCOPE_20261108.md) | [普通研究](../crates/storage/src/ordinary_research.rs)、[身份私有研究](../crates/storage/src/identity_research.rs)、[估值](../crates/storage/src/valuation.rs) |
| 模型目录、任务冻结、密钥、连接测试与费用 | [MC-17](MASTER_CONTROL_PLAN.md#mc-17)、[单次连接测试 ADR](ADR_G15_CONNECTION_TEST_BOUNDARY_20261002.md) | [前端预设](../apps/desktop-mobile/src/aiServicePresets.ts)、[新任务路由](../crates/core/src/ai_routing.rs)、[凭据绑定与回执](../crates/storage/src/ai_service_settings.rs)、[移动 AI](../apps/desktop-mobile/src-tauri/src/mobile_ai.rs) |
| 导航、主题、设置、关于、提醒及可见状态 | [MC-10](MASTER_CONTROL_PLAN.md#mc-10)、[MC-19](MASTER_CONTROL_PLAN.md#mc-19) | [设置分组](../apps/desktop-mobile/src/SettingsIndex.tsx)、[关于](../apps/desktop-mobile/src/AboutPanel.tsx)、[自选展示](../apps/desktop-mobile/src/WatchlistPageView.tsx)、[任务与提醒](../apps/desktop-mobile/src/PublicBackgroundTasks.tsx) |
| 数据迁移、备份与恢复 | [MC-09](MASTER_CONTROL_PLAN.md#mc-09)、[MC-13](MASTER_CONTROL_PLAN.md#mc-13) | [普通备份](../crates/storage/src/ordinary_backup.rs)、[配置备份](../apps/desktop-mobile/src-tauri/src/configuration_backup.rs)、[金融恢复](../crates/storage/src/financial_recovery.rs)、[已发行迁移兼容](../crates/storage/tests/released_migration_compatibility.rs) |
| 工具链、隔离测试、构建与回归分层 | [开发与隔离验收](DEVELOPMENT.md)、[Android 隔离 AVD](ANDROID_QA_RUNTIME_POLICY.md)、[开发任务模型继承](CODEX_TASK_MODEL_POLICY.md) | [Node 入口](../scripts/run-node-test.mjs)、[Android macOS 构建](../scripts/android-build-mac.py)、[Windows 正常构建](../scripts/app.ps1) |
| 签名、安装、版本与公开发布 | [Android 发行签名](ANDROID_RELEASE_SIGNING.md)、[Android 发布和本机安装状态](ANDROID_RELEASE_STATUS.md)、[Windows Release](G06_WINDOWS_RELEASE_ENTRY_20260929.md) | [Android 包校验](../scripts/verify-android-package.py)、[Windows 打包](../scripts/package-windows.ps1)、各次署名产物和安装回执 |
| 依赖、许可与协议结构 | [MC-11](MASTER_CONTROL_PLAN.md#mc-11)、[运行时合同](../crates/runtime-contracts/README.md) | [依赖门禁](../scripts/dependency-release-gate.py)、[Cargo.lock](../Cargo.lock)、[pnpm-lock.yaml](../pnpm-lock.yaml) |

## 如何维护

- 稳定规则更新各自正文，其他入口链接到正文。来源日期、作用平台和受影响的旧表述记录到 [决策记录](decision-log.md) 或对应 ADR。
- 接口、参数或版本发生变化，核对生产入口、写入、读取、回执、旧数据兼容和恢复测试。涉及正式计算或已有冻结记录的差异，保留复现证据与处理决定。
- 源码、同版本验证、已签包、已安装设备、真实服务和公开发布分别维护。新的设备回执写入 [项目状态](PROJECT_STATUS.md)，避免给旧收据换日期。
- [总控原始附录](MASTER_CONTROL_PLAN.md#appendix-a)、`docs/bible-v2.7-full/`、`docs/requirements/` 和 `docs/archive/` 用于保留来源。带日期的方案、ADR、测试报告及旧交接按原日期与适用范围读取。局部 ADR 的保留字段和业务条件仍可通过主题检索。
- 合同调整后运行 `python3 scripts/audit-master-control-completeness.py`，核对总控链接、MC 章节、G01–G24 和附件覆盖。检查本次变更文件的本地链接，并通过限定范围的差异确认是否只改文档。
