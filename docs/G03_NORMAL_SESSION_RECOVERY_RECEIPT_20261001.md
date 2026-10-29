# G01/G03 正常本人账本与会话恢复收据

2026-10-01；MC-00/03/09/12/13。当前唯一执行聊天 `01a0f516-44cb-7771-a469-3139d7356dbe`，原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动时 SQLite 只读核本聊天、主线与前任 `01a0f500-6bb2-78a1-97f2-da613de80eaf` 均 `gpt-6.1-sol / medium`。开始 820 项 WIP 全部保留；没有 reset/clean/worktree/子代理。

## 用户问题与实现

正常在线身份检查遇到网络错误时，Native 已清除 key、access_id 和财务句柄，前台却将旧身份及访问 ID 保留在 verification_pending；用户无法在设置明确选择本人已授权离线进入。新增行为测试先真实失败于 `native lock must remove private workspace`。

`Identity.tsx` 将已收到、带错误且缺 profile 或 access_id 的 check 回执视为已锁定；卸载私人财务、样本和草稿，取消旧队列，回到完整访客壳。已有授权身份在设置明确选择离线进入后，使用新访问 ID 重新读取本人资料。撤销设备仍禁离线；没有自动降权进入。IPC 回执丢失与尚未确定的核验继续走原不确定恢复规则。未改变原生权限、数据库、认证协议或密码体系。设置功能审阅同步原 identity_runtime 条目，未增加常驻按键。

Security 拥有身份与授权；Ledger 拥有正式账务与读取投影。此次正常合成账户通过 GUI 明确首次创建身份账本、建立账户、预览、本人勾选和确认写入；没有内部预置、假回包或 probe。

## 验证与产物

- `IdentityFinanceFailure.interaction.mjs` 全部 **27/27、0 skip**，包含新增断网锁定与明确离线恢复、既有过期/撤销/丢回执/草稿恢复及设置回执合同。首轮 red 与最终结果为本聊天任务输出，未虚构独立日志文件。
- `IdentityGuest.interaction.mjs` **1/1、0 skip**，`.runtime/g03-guest-contract.log`；TypeScript `node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit` exit0。该命令同一调用中前置读取误用了 desktop cwd，读取报错已单独纠正，不冒称前置读取成功。
- 经 `scripts/app.ps1 -Mode release` 完整普通 Release exit0，Rust optimized **16.38 秒**，`.runtime/g03-offline-release-build.log`。临时 RUST_MIN_STACK=8388608 并 finally 恢复；固定 `D:/CodexBuildCache/nanfeng-zhitou-target`，没有第二缓存/profile。
- `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，57,255,424 字节，SHA **BD8CE31D7CC28F400C85BB996D8F8DD76638E5973A2D706F3711DD4A23AB76B3**；资源树 SHA **6193DE99472F58B006FC38209C4594924D7360CD78EDEDD381F94FD2FF36FCF3**。普通 schema2 收据 `.runtime/windows-release-build.json` 已更新。未重打安装包，G06 上轮安装器不能当作本源码的新包。
- 最终普通 Release 原生 **1/1、0 skip，25.4831741 秒 / 总25.5700202 秒**；`.runtime/g03-offline-native-final.log`、`.runtime/g03-offline-native-receipt.json` 及 `.session.json`。全部 probe false，实际 HEAD `53fa319892676a462533cde44be0b2b1c0b68fde`、sourceState dirty；真实窗口标题与响应、11标签、独立 WebView/Node 与正常关窗服务停止仍核对通过。

最终复用本聊天第六次受控合成候选 `.runtime/g06-candidate-native-gZQYlJ/data` / port5962，没有读取正式库；正常身份 `73afa16fa57bc14536fa39203b377ee2`。最终收据明确 normalActivation=false、syntheticExistingIdentityReused=true；邀请激活及账户首次创建发生在此前驱动轮次，不能将最终轮称为重新激活。本候选仍走普通登录，测试仅选择已归属根，没有认证快捷通道。

正常 GUI 合成账户 `G03 synthetic owned account`、明确期初 **1234.56**、来源 `G03 synthetic opening source`、时点 2026-09-01T12:00。真实终止该候选本人拥有的身份子进程（先验 ParentProcessId）制造服务故障 → 设置检查会话 → 原生 profile=null/access_id为空/finance=null、私人组件卸载 → 设置本人明确离线进入 → 新访问 ID、同账户来源和现金精确复读 → 等真实 health 就绪后 GUI 重新验证在线 → 当前设备列表撤销 → 访客壳、全部已知离线授权禁用 → GUI 密码重登 → 正常关窗/同身份重登 → 原账户模型精确复读一致。

模型摘要 **a98dddd01748fae2b0a519120569917044dcc38133fd7bfd61baad3410d830e4**。比较排除唯一随读取时钟变化的 `snapshot.as_of_ms`，仍要求该字段为安全整数；全部持久账户/来源/事件、库位置和金融计算字段逐项精确一致，现金与期初另按独立常数 1234.56 断言。不把观察时间归一化称为完整响应逐字相同。

## 原生红灯与边界

各失败日志保留 `.runtime/g03-offline-native.log`、second/third/fourth/fifth/sixth、diagnostic、resume-diagnostic、resume-ready。前两次分别为驱动局部变量 process 遮蔽、read 缺必需 account；随后是未先明确首次创建账本、先停止服务再导航触发另一读取路径、访客切壳返回首页却等待设置中的离线按钮、在线重验前服务未就绪，以及成功撤销不应等待错误提示。均已按实际公开路径修正，没有放宽权限或改产品金融计算。增加受控根复用和更清楚的驱动错误，避免每次重建合成身份。

单独诊断轮还遇到 `系统凭据存储不可用`；没有重试新建身份或清理凭据。只统计 cmdkey 输出行数与本应用 target 命中数（3698/910），不输出凭据内容，不据此断言配额或根因。后续复用已创建的本人合成根成功；该系统存储失败根因仍未验证，不能称已修复。诊断轮直接正常 check 返回 NETWORK_UNAVAILABLE，证明当时服务尚未就绪；最终轮移除该额外核验，只在真实 health 可达后由 GUI 重验，不把诊断辅助调用当作最终 UI 恢复证明。

默认330项资料 metadata 摘要始终 **5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96**。旧 Release PID129372/SHA **4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA** / Node2244 / port17365 前后相同且响应；没有候选 App 残留。未操作设备/浏览器编辑器窗口/真实凭据或正式业务资料/安装升级/外部发布。

本阶段只放行上述隔离合成正常本人账户恢复旅程。真实七日会话过期、服务端会话失效、密码恢复正常旅程、不同身份完整隔离、真实生产身份与来源、全部草稿覆盖图、完整视觉 QA 和长期试用仍未放行。缺真实资料凭据暂跳，G01/G03/G06/G01–G24 整体均未完成。下一从余项与真实源码选择剩余主能力，优先正常失效/密码恢复/不同身份隔离之一；不继续重复已绿 G06、基金收益或本阶段边角。

回滚仅撤本次 Identity 的 checkLocked/identityLocked 增量及功能审阅说明，保留所有此前 WIP、合成账本与失败证据；前台新合同与驱动可保留作回归。

动态文档同步前快照 `.runtime/g03-session-before-doc-sync`；CURRENT_HANDOFF、余项、证据矩阵与进度首段同步。最终工作区821项（820原WIP加本收据1项）；workflow审计 exit0 / HARD_ERRORS=[]，`.runtime/g03-workflow-audit.json`。阶段切换门禁 context65.2% WARN；本阶段完成后停止源码/测试/构建，按持续授权唯一串行同模型接续。
