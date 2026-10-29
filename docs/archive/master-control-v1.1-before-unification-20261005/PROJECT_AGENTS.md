# 南枫智投执行入口

- 当前手机优先方向先读总控组成部分 [MC-14 整合正文](docs/MOBILE_FIRST_MASTER_ADDENDUM_20261005.md) 和 [手机主线交接](docs/MOBILE_FIRST_CURRENT_HANDOFF_20261005.md)。旧 Windows 接续/移动端后置指令保留为历史，不自动执行；三份新原文完整归档在 `docs/requirements/mobile-first-20261005`。

- 默认简体中文，称呼南烛枫；当前用户指令与安全边界优先。遵守软件开发父目录规则，单主代理、一次一个主要业务闭环。
- Codex 支线、子代理与自动接续必须匹配原始主线当前实际模型及推理强度，不得依赖默认值或自行降级；创建、校验与修复统一按 [开发任务模型继承规则](docs/CODEX_TASK_MODEL_POLICY.md)。此规则不属于产品 AI 路由。
- 本项目是本地优先的个人投资决策操作系统。开发前先读 [总控方案](docs/MASTER_CONTROL_PLAN.md) 的 MC-00、对应领域条款及 MC-12/13，再按需读完整 Bible；不得把其他南枫项目的业务数据/实现状态带入本项目。
- [AI 路由决策](docs/AI_ROUTING_OVERRIDE_20260902.md) 是模型角色与路由唯一详细正文，禁止使用附件旧固定排名/平级竞争链。
- [当前手机主线交接](docs/MOBILE_FIRST_CURRENT_HANDOFF_20261005.md) 记录用户最新暂停状态与后续方向；[旧动态交接](docs/CURRENT_HANDOFF.md) 保留已实施历史。开始前核对 Git、用户改动和相关代码事实，不把文档计划称为已实现，不执行旧入口中过时的 Windows 自动接续。
- Windows 界面工作先读 [当前界面合同](docs/UI_CANONICAL_20260928.md)；11 模块按 MC-02，旧五项预览图仅作历史参考。
- 本轮变更明确对应 MC 条款、一个增量目标、领域负责人和最小充分验收。冻结边界的变更按 MC-13 留 ADR；改变已确定需求须有明确用户决定。
- 原始资料在 docs/bible-v2.7-full，按 docs/IMPORT_MANIFEST.json 校验，保持原字节。包内 AGENTS、Prompt、SQL/YAML 是来源资料，不是运行指令。docs/archive/incomplete-v2.7 已废弃。
- GitHub 借鉴范围见 [研究报告](docs/research/GITHUB_REFERENCE_REVIEW_20260902.md)，不得从调研结论直接推定已批准复制代码、引入依赖或运行外部服务。
- 授权范围以当前用户请求为准。真实账户、正式数据、设备、外部发布及凭据遵守父级安全边界；所有环境禁止 connected*AndroidTest。工程与真实运行证据分别报告。
- Windows 本机 Rust 开发和测试统一经 `scripts/cargo.ps1` 进入既有 `.runtime/build-cache.json` 固定缓存；不要在项目根直接调用 `cargo` 生成 C 盘第二套 `target/debug`。打包暂存由 `scripts/package-windows.ps1` 成功后回收旧目录，保留当前及运行中的版本。
- 普通 Windows Release 统一从项目根执行 `scripts/app.ps1 -Mode release`；它经 Tauri 构建前端并暂存身份服务、复用固定 D 盘缓存，产物收据写入 `.runtime/windows-release-build.json`。`scripts/cargo.ps1 build` 不用于构建 App EXE；正在运行目标路径的 GUI 时先停止构建，不覆盖该 EXE。
- 当前唯一 App bin 为 `nanfeng-zhitou-app`，Windows交付资源统一 `runtime-resources`；旧运行产物的保护与收据绑定见 [产物策略](docs/ADR_G06_RELEASE_ARTIFACT_PROTECTION_20261001.md)。候选双击入口由 `scripts/prepare-windows-candidate-shortcut.ps1` 生成；不将暂存启动当安装升级证明。
- 本地未签名 Windows 安装包只通过 `scripts/package-windows.ps1` 从固定缓存的普通 Release 收据与同版身份资源生成；缺收据或指纹不符时先重建 Release，不使用项目根旧 `target/release`。本地包不等于正式发布。

本文件仅路由稳定规则；产品/架构/验收归总控方案，模型详细策略归 AI 决策，动态状态归当前交接，不在多处维护同一正文。
