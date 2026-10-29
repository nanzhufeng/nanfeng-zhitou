# G06 普通候选运行上下文：最小实现方案

唯一编码后继01a0f4e5-14f5-76e1-b91c-93a942a3f3af已显式gpt-6.1-sol/medium创建；SQLite回核原主线与后继一致，wait_threads确认active/inProgress。前继01a0f4c8停止源码/测试/构建，仅交接。WebView API补充：已知本地Tauri2.11.5存在WebviewWindowBuilder::data_directory(PathBuf)，WindowConfig相对路径有KnownFolder转换；关于绝对JSON目录必须沿WebviewAttributes完整转换链或实际目录验证，不能仅凭一条“忽略”日志断言fallback。统一运行上下文必须在setup的host/scheduler启动之前建立。

2026-10-01，MC-00/03/09/12/13。状态：已实现，定向合同、普通非probe Debug构建和正常原生候选激活/登录/重开已验证；权威[G06普通候选收据](G06_ORDINARY_CANDIDATE_RUNTIME_RECEIPT_20261001.md)。最终SHA8C08708E，actual HEAD53fa319+sourceState dirty，关于诚实提示不能仅凭提交重建本构建。默认路径/认证/限流不变，真实库与受保护Release未改。最新Release、安装/升级和整体G06未放行。下文设计合同继续有效；其中6C51A3F6未启动等现场描述为实现前历史，由最新收据替代。

## 问题与所有者

普通非probe EXE已构建，但访客挂载自动Boot会初始化默认KnownFolder身份/财务目录并open/create/migrate会话库，固定17365又会复用受保护Release服务，现有AppData/probe变量不足以安全验收。没有现成candidate参数是当前代码事实，不是永久禁止补安全公开入口。

新增Native运行上下文作为路径与loopback端口的唯一所有者，入口为普通启动的明确候选配置/参数。候选仍使用正常windows-app构建、正常注册/登录/认证/金融用例；不启用foundation-probe，不提供SQL、财务预置、身份注入或桥接绕过。默认无候选参数时保留当前正式路径及行为。

## 入口与消费者矩阵

| 消费者 | 当前事实 | 候选模式统一输出 | 默认模式 |
| --- | --- | --- | --- |
| 入口及Tauri配置 | main→lib::run，generate_context及配置窗口 | 在窗口/host/Boot建立前校验并锁定同一候选上下文 | 保持当前配置 |
| Native identity client | app_local_data_dir/identity-client-v1，包含sessions/private | 候选root/identity-client-v1 | 原KnownFolder目录 |
| Native finance与恢复 | client同父目录identity-finance-v1、backups等 | 全从同候选root派生，审计全部传递路径 | 原目录与算法 |
| Native identity host | app_local_data_dir/identity-service-v1、17365 | 同root/identity-service-v1及同一专属loopback端口 | 原服务目录/端口 |
| Node server/base/origin | server按端口构造base和host校验，实际认证由Better Auth | Native显式传运行端口与候选服务归属，不改认证或限流 | 17365，协议兼容 |
| WebView | 普通配置/WindowsWebView数据目录 | Native实际WebView配置消费同root/webview；不依赖APPDATA或环境假设 | 原WebView路径 |
| 本地诊断 | 与identity base同父目录 | 同root/diagnostics-v1，仍固定码脱敏 | 原诊断路径 |
| 资源包/EXE/构建缓存 | 固定D缓存及EXE旁identity/PDF资源 | 读现成普通EXE资源，无第二整套缓存 | 不变 |
| probe专有入口 | configured_probe_root及条件编译若干测试故障注入 | 不借用该开关或把候选当probe；明确互斥 | 现有probe合同不扩权 |
| UI/功能审阅 | 设置已有功能目录与关于/诊断 | 同步候选去留、入口建议与小字理由，必要构建/资料上下文诚实显示 | 不新增常驻按钮 |

## 候选配置和失败门禁

1. 候选由一个显式启动入口选择；不要分别在Native、Node或React解释多套环境变量。根/端口在进程内固定，不允许运行中切换。隐藏入口无用户显式选择时不得生效。
2. 根必须Windows实际解析后的绝对路径，与默认真实应用目录及其父子路径不重叠；首次只允许新建受控空候选目录，后续仅复用该入口创建且schema/profile归属一致的marker。不能拿普通现存目录补一个marker就接管，不能复制真实cache/财务或凭据。规范化、junction/reparse/路径替换边界按当前Windows依赖验证，不能只做字符串startsWith。
3. 候选端口范围须有效，排除正式17365；同一根只允许一个拥有者进程，端口占用/归属不明/错误服务必须在任何身份/财务初始化前拒绝，不退回正式根或端口。不能把仅health协议相同的既有服务认作候选服务。
4. Host只管理自己spawn的Child；启动成功需证明该Child实际持有对应候选端口且其服务归属匹配上下文。若采用最小公开health归属字段，只加非敏感候选实例标识，默认health响应保持兼容；不得输出路径、令牌或凭据。处理bind竞争/意外退出，不能误接第三方或受保护服务。
5. Node使用普通运行端口配置语义而非fixture开关；仅Native向其自身Child提供。base/origin/host校验全部消费相同解析结果，不改认证规则、120POST/60秒或登录机制。
6. WebView目录必须通过Tauri/WebView实际dataDirectory配置证明，不用设置环境变量后自行宣称隔离。若当前API不能在自动窗口创建前安全设置，则先解决该明确架构边界，不先启动默认窗口再搬目录。
7. 参数/配置无效时可解释地失败，且无默认库/服务写入；候选窗口退出只关闭它拥有的服务，保留受保护Release及17365服务；不宽匹配kill、不自动清用户数据。

## 最小充分验收

先用行为合同证明无参数默认解析保真，合法候选全部路径/端口一致，非法/相对/已有非候选/重叠根/被占端口/重复拥有者拒绝且零默认写入。普通与probe开关合同独立，任何候选配置都不能开启probe身份/财务能力。

再经scripts/app.ps1 -Mode build普通非probe完整构建，明确结束后串行运行候选普通EXE：核actual features/EXE SHA、Windows标题响应及子服务无黑窗、真实Native/WebView/Node解析路径、专属端口的进程归属；正常访客11模块/设置关于/身份状态→正常本地合成邀请与注册或登录→正常退出重开保持同一候选身份上下文。只进行完成该主能力所需的公开正常动作，无内部写注入，不重复G10金融旅程。受保护Release/默认库需运行前后只读证据证明不变，避免读取或导出真实敏感内容。

缺失来源或无法证明任一隔离消费者时停止实际启动，明确边界；不要把构建/静态GUI subsystem当普通运行。普通Debug候选通过也只是G06普通原生运行部分，最新Release/安装升级另列，不自动发布、覆盖运行Release或安装到真实资料路径。

## 实现范围、回滚与当前证据

预计仅Native入口/运行上下文、identity root/client/host、普通Node启动端口适配、WebView配置、诊断root、既有功能审阅及定向普通原生驱动；复用现有认证/金融owners。实现后回滚仅移除候选入口与消费适配，默认真实数据无需迁移；候选数据由明确受控收据管理，不当作编译缓存回收真实资料。

当前普通构建SHA6C51A3F6、features default/windows-app、PE GUI2，尚未启动；受保护Release129372/4F78184B、子服务2244/17365保留。准确事实与边界见G06_ORDINARY_DEBUG_BUILD_ISOLATION_BOUNDARY_20261001.md。此ADR不宣称功能已完成，也不授权新增正式账号、真实资料变更、系统目录改写或外部发布。下一阶段先核Native实际API与最小方案再落实测试/源码/功能审阅。
