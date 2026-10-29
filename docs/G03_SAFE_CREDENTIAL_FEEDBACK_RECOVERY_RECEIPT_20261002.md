# G01/G03 安全存储失败反馈与同 KeyId 初始化恢复：限定收据

2026-10-02；MC-00/06/09/12/13；Security 负责凭据分类，既有 ManagedVault/IdentityCache 负责初始化与恢复，Native Identity → 设置负责反馈。原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`，本聊天 `01a0fb3a-5373-7760-be44-c01f7141c204`；启动 SQLite actual 双方 gpt-6.1-sol/medium。起始 801 汇总/866-uall WIP 全保，无子代理/worktree/reset/clean。

**本增量完成安全错误反馈和失败状态保护的限定验证；正常新身份创建/Windows 安全读回仍为 G01/G03 P0 未解决。** 不把资源错误解释为容量已满，不把反馈绿当凭据写入恢复。没有安装、外发、生产身份或真实金融数据验收。

## 产品行为与边界

原 `credentials.rs::map_error` 除 NoEntry 外都变成“系统凭据存储不可用”。现在 Windows 错误 8 提示本地密钥操作未完成、保留数据目录、排查安全存储后重试，并明确不是密码错误或已证明容量满；typed NoStorageAccess 使用独立固定提示。未知平台错误保持原安全兜底。

锁定 `keyring-core 1.0.0` 提供 PlatformFailure/NoStorageAccess 类别，`windows-native-keyring-store 1.1.0` 的 utils 模块私有，PlatformError(u32) 无公开 downcast 类型。其 Display 对 8 固定为 `Windows error code 8`；使用 fmt::Write 精确消费这一完整白名单字面值，不分配、保存、透传任意平台文本，不递归读取 source。匹配失败永久拒绝，后缀、换行、80、14、未知文本一律兜底。依赖升级改变格式时安全兜底，需重新核 API，不能任意猜码。没有直接重写 Windows 凭据 API、修改依赖或加密设计。

NoEntry/Missing、Local 持久化、32 字节密钥、已存在 KeyId 拒绝覆盖保持原合同。ManagedVault 已有同目录/同 KeyId 失败初始化恢复，本轮没有重写该流程，而是新增 IdentityCache 公开边界故障合同证实它。设置“功能审阅”新增该能力与未解决阻断说明，不新增常驻按键。

## 红绿与工程验证

- 凭据适配器分类合同先执行：Windows 8 与访问失败两项因原泛化提示失败，未知错误/NoEntry 一项通过；实现后 3/3 零 skip，最终精确格式拒绝状态补强后再次 3/3。私有平台分类边界以合成平台错误测试，不调用 OS；未为了测试暴露新的公共业务 API。
- 新 `credential_initialization_failure_contract` 在公开 IdentityCache 边界使用纯内存 FaultKeys：两次资源失败回传安全提示、无 DB/head/initialized、initializing 原字节不变；解除合成故障后同目录同 KeyId 恢复并再次重开。1/1 零 skip，0.07 秒。这里是内存夹具恢复，不是 Windows 系统恢复。
- 相邻 `managed_contract` 6/6 零 skip，0.53 秒，覆盖缺密钥不替换、轮换失败保护、代际丢失拒绝与重开；未运行 OS 平台凭据测试。
- 设置页 `IdentityCredentialFailure.interaction.mjs` 1/1 零 skip，97.0339ms/总5407.2257ms，Node2048；合成 boot 错误显示于设置，访客财务保持锁定、无财务请求、不报登录成功。不是原生验收替代。

首个 Cargo integration 命令同时构建辅助 bin，出现 mmap OS1455（页面文件太小），未执行测试，不计行为红灯。立即停止：无残留 rustc/cargo，FreeVirtual18548620KiB，库 rlib490436100字节，32逻辑核、无 jobs 限制；独立 UTC 过滤近期事件2004为0，历史查询回包不作近期告警。并发放大因素已确认，唯一根因未证明。随后最小命令 `scripts/cargo.ps1 test -j 1 -p nanfeng-storage --test credential_initialization_failure_contract --test managed_contract -- --test-threads=1` 18.93秒/exit0。没有扩大分页、清缓存或杀其他任务；临时 RUST_MIN_STACK8388608 finally恢复。首次 PowerShell裸参数传递吞 `--` 导致命令解析失败，改数组参数，不能当产品红灯。

普通 Release：`scripts/app.ps1 -Mode release`，临时 CARGO_BUILD_JOBS1/RUST_MIN_STACK8388608 finally恢复；既有 D 固定缓存，C/D空间及目标运行保护先核，构建1m01s/exit0，含 tsc/Vite/资源暂存。旧 linker缺PDB和同名PDB等警告保留，不称零警告。新 EXE **8AE0CAAA478AC3A95BA78BDD9BC6B22025EC5FCEC028C4A2379085B2674791F3**，57260544字节，PE2；资源 **AFF890BE4D8D91D68A01C3830DAD8F15F66DD4E5F09891FA1A0A248151B07628**，schema2普通收据 `.runtime/windows-release-build.json`。已有安装包未更新，不称已安装/发布。

## 普通 Native 与保护证据

复用既有 `.runtime/g06-candidate-native-cuuNJ9/data`/port10445，候选封印原端口、原失败 sessions 初始化记录/原 KeyId，无新候选根或身份；先确认目标条目不存在，不读取 blob。与 A/B 分离，不激活、不登录。普通 EXE 启动自动 boot 真实经过 WindowsKeyStore → ManagedVault/IdentityCache → 正常 identity_action 错误路径。

首验只断言 DOM 存在，保留 `.runtime/g03-feedback-native-first-dom-only-*`，不能作为实际可见性证明。补强后最终 `.runtime/g03-feedback-native.ps1` exit0：实际标题“南枫智投 · 普通候选”、响应正常；设置点击后等待非隐藏、有尺寸的原身份入口和精确错误 alert，全部 probe=false。正常 boot IPC 同目录重试再次返回固定 Windows8错误；这不是点击 UI 重试按钮，不称 OS鼠键/视觉QA。页面收据 `.runtime/g03-feedback-native-page.json`。

最终 GUI PID164824、直属服务157844，资源路径匹配、服务窗口0；正常关窗后 serviceStopped=true/listenersAfter0，无遗留本次进程。finally保证文件元数据回核。初始化记录SHA37F9FC466A660D10E1D6118067323621955FA2ADB5708AE98FA590655AE0D7E0前后一致，databaseCount0、headCount0、initialized=false。`.runtime/g03-feedback-native-receipt.json` 保存结果。922总/910应用凭据计数前后相同，没有目标创建、旧条目删除或blob读取。

构建/原生前后正式默认目录仅文件路径/size/mtime330项，摘要4C045F688F140EAE67C3CAA2A0DA04506F5B04B07F8E9B9F0C24A70E60EBE06F一致；不读取正式数据库，只在本算法比较。A/B和历史未知凭据保留；不重跑四探针、不改分页/换身份/明文或Sessionfallback。回滚仅本轮 credentials 错误类别/分类、功能审阅新行、两合同文件与本收据；文档入口快照 `.runtime/g03-feedback-doc-before`，不得覆盖原WIP或运行资料。

## 下一主要范围

G03内部写入根因仍待证，正常新身份P0不可暂称完成；现边界已无允许的系统干预可以证明修复，禁止循环重试/B重激活或清910凭据。G15/G20缺Endpoint，成交/基金/行情/FX真实来源不足仍暂跳。已绿G07/G11/G12/G13/G19与G04工作区100/100不重复；完整OS鼠键/多DPI、安装升级、生产服务/身份、长期及整体G01–G24未验。

下一位先按 G24 收窄当前源码与最新领域收据，形成一次紧凑的真正剩余主能力分层核对，再选择可安全闭合的一个产品缺口；旧矩阵/MAIN_FUNCTION_REMAINDER前置大量历史不能当当前事实，不扩已绿通知/恢复边角。源码局部 TODO/暂未实现/空onClick检索0只是初筛，不证明全部可见控件完成。不能以本文替代总目标，也不能重复执行本文绿链来制造进展。阶段context46.77%OK/workflow hard_errors=[]；阶段切换唯一同actual串行接续，不因累计rawToken派发。
