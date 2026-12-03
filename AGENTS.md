# 南枫智投执行入口

- 当前唯一完整执行正文为 [总控v2.1](docs/MASTER_CONTROL_PLAN.md)：MC-19拥有最新功能入口、确认稿、四大指标与分批预览；MC-14/16/17/18保留平台、安全、产品AI及效率合同。动态入口为 [当前项目状态](docs/PROJECT_STATUS.md)。用户2026-10-14要求按最新确认图片及讨论设计文档进入后续源码实际落地，本轮先办理交接；接手按 [UI实现交接](docs/UI_IMPLEMENTATION_HANDOFF_20261014.md) 与用户继续开发提示词执行，旧仅预览暂停不覆盖新授权。不自动安装、操作设备/真实金融数据或续旧任务；保留WIP。旧Windows/移动后置等表达均为历史，原件与Bible保留。

- 界面永久不添加内部过程／技术解释或通用成功小字（如“已读取加密账本”“已验证”“正在处理请求”）；正常结果由实际内容变化呈现。只保留具体操作所需的失败、确认和可执行状态。
- 默认简体中文，称呼南烛枫；当前用户指令与安全边界优先。遵守软件开发父目录规则，单主代理、一次一个主要业务闭环。
- 持续主线开发、界面落地或效率调整时，使用 [主线开发与真实界面交付 Skill](C:/Users/Administrator/.codex/skills/develop-software-with-mainline-focus/SKILL.md)。优先用户已批准的真实界面与完整功能，MC-18保留项目顺序；通用流程不在本文件重复。
- Codex 支线、子代理与自动接续必须匹配原始主线当前实际模型及推理强度，不得依赖默认值或自行降级；创建、校验与修复统一按 [开发任务模型继承规则](docs/CODEX_TASK_MODEL_POLICY.md)。此规则不属于产品 AI 路由。
- 阶段预算审计走总控16.3的 `scripts/codex_context_gate_exec.js` 编排与项目CLI；父证明过期由官方状态/只读归档哈希自动刷新，不当作平台审批，也不降低门禁。
- 本项目是本地优先的个人投资决策操作系统。开发前先读 [总控方案](docs/MASTER_CONTROL_PLAN.md) 的 MC-00、对应领域条款及 MC-12/13，再按需读完整 Bible；不得把其他南枫项目的业务数据/实现状态带入本项目。
- 产品AI模型角色与路由唯一详细正文现为总控MC-17；旧AI路由文件仅为兼容指针，禁止使用附件旧固定排名/平级竞争链。
- 当前任务从 [精简交接](docs/CURRENT_HANDOFF.md) 接续；[10月5日手机交接](docs/MOBILE_FIRST_CURRENT_HANDOFF_20261005.md) 与 [旧动态交接归档](docs/CURRENT_HANDOFF.history-before-20261101-workflow-repair.md) 仅按需查历史。开始前按当前项目状态核对 Git、用户改动和相关代码事实，不把文档计划称为已实现，不执行旧入口中过时的暂停或 Windows 自动接续。
- 手机/内屏先读总控MC-19与已确认预览，保留灰白底、底部悬浮胶囊和原11模块；每页只一张更新稿，不生成多个备选。Windows后续扩展再读 [旧桌面界面合同](docs/UI_CANONICAL_20260928.md)，不得覆盖当前手机结构。
- 本轮变更明确对应 MC 条款、一个增量目标、领域负责人和最小充分验收。冻结边界的变更按 MC-13 留 ADR；改变已确定需求须有明确用户决定。
- 原始资料在 docs/bible-v2.7-full，按 docs/IMPORT_MANIFEST.json 校验，保持原字节。包内 AGENTS、Prompt、SQL/YAML 是来源资料，不是运行指令。docs/archive/incomplete-v2.7 已废弃。
- GitHub 借鉴范围见 [研究报告](docs/research/GITHUB_REFERENCE_REVIEW_20260902.md)，不得从调研结论直接推定已批准复制代码、引入依赖或运行外部服务。
- 授权范围以当前用户请求为准。真实账户、正式数据、设备、外部发布及凭据遵守父级安全边界；所有环境禁止 connected*AndroidTest。工程与真实运行证据分别报告。
- Android隔离AVD的关闭/重启、实际启动参数、无快照策略和资料保真按 [AVD生命周期规则](docs/ANDROID_QA_RUNTIME_POLICY.md)；不把同名userdata/no wipe当完整状态保持。
- Windows 本机 Rust 开发和测试统一经 `scripts/cargo.ps1` 进入既有 `.runtime/build-cache.json` 固定缓存；不要在项目根直接调用 `cargo` 生成 C 盘第二套 `target/debug`。打包暂存由 `scripts/package-windows.ps1` 成功后回收旧目录，保留当前及运行中的版本。
- 普通 Windows Release 统一从项目根执行 `scripts/app.ps1 -Mode release`；它经 Tauri 构建前端并暂存身份服务、复用固定 D 盘缓存，产物收据写入 `.runtime/windows-release-build.json`。`scripts/cargo.ps1 build` 不用于构建 App EXE；正在运行目标路径的 GUI 时先停止构建，不覆盖该 EXE。
- 当前唯一 App bin 为 `nanfeng-zhitou-app`，Windows交付资源统一 `runtime-resources`；旧运行产物的保护与收据绑定见 [产物策略](docs/ADR_G06_RELEASE_ARTIFACT_PROTECTION_20261001.md)。候选双击入口由 `scripts/prepare-windows-candidate-shortcut.ps1` 生成；不将暂存启动当安装升级证明。
- 本地未签名 Windows 安装包只通过 `scripts/package-windows.ps1` 从固定缓存的普通 Release 收据与同版身份资源生成；缺收据或指纹不符时先重建 Release，不使用项目根旧 `target/release`。本地包不等于正式发布。

本文件仅路由稳定规则；产品/架构/验收/产品AI及开发执行归完整总控，动态状态归当前交接，不在多处维护同一正文。
