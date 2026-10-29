# G01/G03 普通 GUI 密码恢复与旧会话撤销收据

2026-10-01；MC-00/03/09/12/13。Security 拥有身份、密码恢复和授权，Ledger 拥有原金融模型。当前唯一执行聊天 `01a0f52e-aba5-7372-b958-cd19ee067f54`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`；启动 SQLite 只读核双方实际 `gpt-6.1-sol / medium`。开始821项WIP全部保留，757只是默认untracked目录合并口径；没有reset/clean/worktree/子代理。

## 用户结果与范围

此前 Better Auth 已配置 revokeSessionsOnPasswordReset=true，服务合同已证明密码重置撤销在线会话；普通 Release 的正常 GUI 材料请求、重置、旧密码失败、本人账本保持及正常重启仍缺完整证据。本轮只扩展 `apps/identity-service/test/ordinary-candidate-native.test.mjs` 的显式 NANFENG_NATIVE_RESET_JOURNEY 模式，没有修改产品认证、数据库、金融计算或常驻入口。

密码恢复仍仅在设置；请求材料仍投递本机已有保护测试目录，不发送真实邮件，不冒称生产恢复交付。驱动只使用已归属隔离合成根，不预置会话/密钥/账户，不改数据库行。第二个旧会话通过同一候选服务的正常公开/login产生，先证明/session为200，再在GUI重置后证明401 SESSION_INVALID；这段是公开API验证，不冒称第二台GUI设备。主GUI正常注销后已有离线授权禁用；因此仅证明本轮已知注销授权禁离线，不泛化为所有其他设备离线授权即时撤销。

## 验证

- Node单进程2048MiB语法检查通过；普通原生 **1/1、0 skip，19.1459853秒 / 总19.230936秒**，`.runtime/g03-password-reset-native.log`、`.runtime/g03-password-reset-native-receipt.json`及`.session.json`。
- 普通GUI：本人原账本读取→设置正常注销→访客壳及Native profile=null/access_id为空/finance=null→本人已知授权全部禁离线→展开密码恢复→请求材料→只读取该根本轮新生成的一份恢复材料→GUI新密码重置→表单敏感输入清空→独立旧在线会话失效→旧财务grant拒绝→GUI重复材料拒绝→GUI旧密码拒绝且保持访客→GUI新密码正常登录→同本人原金融模型精确复读→正常关窗停止本人子服务→同根同身份新密码重登→原模型摘要精确相同。
- 原合成账户1234.56、来源G03 synthetic opening source均独立常数断言。仅排除随读取时钟变化的snapshot.as_of_ms并仍检查安全整数；全部持久账户/来源/事件、库位置和金融计算字段精确相同。摘要 **a98dddd01748fae2b0a519120569917044dcc38133fd7bfd61baad3410d830e4**。
- 复用 `.runtime/g06-candidate-native-gZQYlJ/data` / port5962，本人73afa16fa57bc14536fa39203b377ee2；normalActivation=false、syntheticExistingIdentityReused=true，不能称本轮首次激活/首次建库。
- GUI实际窗口标题“南枫智投 · 普通候选”、响应、11模块、独立WebView和身份子进程、正常关闭停止通过；没有截图，不称视觉QA。

本轮无新App编译或安装包：复用schema2已绿普通Release `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，SHA **BD8CE31D7CC28F400C85BB996D8F8DD76638E5973A2D706F3711DD4A23AB76B3**；资源 **6193DE99472F58B006FC38209C4594924D7360CD78EDEDD381F94FD2FF36FCF3**。实际编译HEAD53fa319892676a462533cde44be0b2b1c0b68fde+dirty，全部probe false。仅驱动变更无需重建产品，不能冒称新源码构建。

## 保留、回滚与边界

合成密码本轮已更新；驱动在重置成功后立即仅保存该合成根保护目录的g03-synthetic-password.txt，并在复用该根时读回，避免后续误用旧密码或重建账本。无真实凭据参与，密码/会话token/恢复token没有进入收据或日志；不得上传该运行目录。最终驱动新增自动读回分支只做语法检查，完整GUI绿轮在分支加入前已通过；后续复用仍须实际验证该分支。

默认330项metadata摘要 **5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96** 前后相同；受保护旧Release129372/SHA4F78184B及Node2244/17365前后相同并响应，未触及正式资料，无候选残留。本次无原生失败轮；只读收据摘取曾因Python未指定UTF-8报gbk解码错，随后显式UTF-8读取成功，不是产品故障。

不同身份完整隔离、服务端正常失效GUI、原生七日过期、生产恢复材料/邮件、真实生产身份来源、全草稿覆盖、安装升级和长期试用仍未放行；G01/G03/G01–G24整体未完成。前轮系统凭据存储失败根因仍未定位。本阶段后下一优先正常不同身份切换与隔离原模型；缺真实资料凭据暂跳，不重复已绿恢复/G06/金融收益边角。

动态同步前快照 `.runtime/g03-reset-before-doc-sync`；回滚仅撤本次驱动reset模式与合成密码读回辅助，并从快照恢复动态入口，保留原821WIP、原账本及证据；不要清凭据或还原数据库。全局规则/技能/记忆不改。

同步后现场822项（821原有加本收据1项），普通候选App残留0。workflow审计前后exit0 / HARD_ERRORS none；AGENTS长度软警告保留，不改全局规则。阶段门禁context37.27% OK；原始累计Token仅诊断，不作有效预算。本主能力完成、下一身份隔离属于阶段变化，按持续授权仅唯一同模型串行接续；本聊天此后停止源码/测试/构建，仅派发回核。
