# M0 新 Back 包设备闭环与当前接续

2026-10-13；唯一 writer `01a130d6-7ed0-7610-8372-e6acf4e13cc3`，ROOT `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读协调。完整 MASTER MC00–18／11模块／G01–24／M0–M5保持 Active。启动 `check-codex-task-model.py --verify-permissions` 双方实际设置 gpt-6.1-sol／medium／never／disabled，全指纹一致；阶段审计按原 JS/CLI、实际官方父终态、真 UTC 和完整已归档父哈希刷新，不改阈值或安全设置。

Code baseline `53fa319892676a462533cde44be0b2b1c0b68fde`＋DIRTY／codex/v00-foundation；本轮开始及设备收口前1824 all WIP保持。没有产品源码变更、编译、子agent、reset/clean/stash、DB回退、connected测试、用户设备、安装正式包或外发。只新增隔离QA驱动与收据；此前长期任务已转手机主线，不恢复本聊天旧G03。

## 最新可用证据

- 已重新独立核验并一次 install-r 到 **ee9764c112bbf0bf64fedcae3049e842bdc1a49bc0f96f119235152eca9a676f**／572821606B，SO **825eba69393688250807f1c18c0da823de6bf7639834cc1e08b7a1948eb7cfab**，实际v2 Debug证书 **0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3**。MainActivity、Back、IME、Lifecycle实际模块、classes7.dex与1416声明库存稳定均核对，声明库存不是完整compiler graph；原两个Job PARTIAL不改，不称正式发行签名。`m0-back-apk-verify-01a130d6.json`、`m0-install-01a130d6.json`。旧23ec、d43e及原材料保护不动。
- 本 boot **b23a6cfb-66db-4628-87cd-43272834f8ea**；同原 AVD／5580／D userdata／RAM4096／heap576／no-snapshot-load/save。即时启动提交余量17,631,055,872≥13,421,772,800B；原HANDLE qemu82744、launcher146468、guardian exec32192。单实例swiftshader仅复用，未宣称旧渲染退出问题已解决。
- 新包首装时间仍 **2026-10-05 05:10:19**。App正常启动一次 PID **3283**，没有安装重试、第二次OS boot PIN、wipe、快照、镜像/全局GPU/分页或其他App调整。
- **内／外屏个人菜单与全部功能真实Back通过**。每个当前菜单只发一次系统Back，关当前菜单、留同Activity/PID/view；外屏真实头像中心94,206／bounds34,146,154,267。`m0-back-touch-01a130d6-menus.json`、`...-outer-menus.json`。本轮不是重跑旧42导航矩阵或旧金融微用例。
- **内屏真实IME首Back通过**：当前公共功能搜索正常原生tap和input text，真实mInputShown由true到false，搜索内容、market页、PID3283与Activity不变。`m0-ime-back-hit-01a130d6-first.json`。原生输入节点未传aria标签、整数边界和CSS取整差异导致前两驱动在任何输入前拒绝；实际WebView origin[0,74]、dpr2.625，唯一EditText与CSS中心双向hit验证后才发Native tap，不JSfocus/CDP输入。该IME证据只覆盖内屏。
- **外屏合法本人资产图Back通过**：正常资产→资产可视化真实tap后，一次Back关图；同profile principal／authority／grant／PID／Activity／portfolio页。`m0-asset-back-resume-01a130d6-closed.json`。企图在图中触头像被modal正常遮挡，驱动拒绝，未穿透；`m0-asset-back-01a130d6-priority.log`保留，不称现场叠两菜单测试通过。既有3行为/TS绿证据来自前writer，不冒称本轮重跑或设备全部草稿覆盖。

## 正常授权与保真

首次OS上滑未出现PIN字段、没有提交凭据；观察到实际Awake／logicalDisplay0和当前锁屏真实入口后，同一准备序列唯一SystemUI字段，OS PIN合法一次，RUNNING_UNLOCKED。红前件与成功 `m0-os-pin-ready-01a130d6.json`保留，不改timeout。

暖进程身份系统挑战一次、正常本人offline进入。原Native boot摘要profile0/资产锁定不是资料丢失：前台本人已绑定，而身份切换及私人资产门禁有独立锁定层。进入按钮初被底部资产按钮覆盖；真实elementFromPoint确认，正常Native滚动后才唯一真实click，无offset点击/DOM.scroll/改zindex。

第一次owner挑战未输入PIN，在诊断期间越过120秒窗口；终态没有待认证，原精确callback reason未保留，不捏造成已捕获timeout或取消原因。ROOT明确允许已终态、原因修正后的一个正常新attempt，未永久“一次每boot”禁止业务重试。新序列开始UTC **00:58:52.405970**，唯一SystemUI字段、PIN一次完成UTC **00:59:00.058696**，没有改120秒超时。被动RPC观察器未捕获回包，驱动等待失败 `m0-owner-paired-01a130d6-completed.log`如实保留；不称原始认证回包已捕获。随后真实Native lease unlocked／authenticating=false／generation5／scope2、本人offline／profile1／新grant／私人组件正常读取，`m0-current-lease-01a130d6-observed.json`及service完整原响应证明授权成功，无伪造grant或重复PIN。

**8owner／17collections当前ee包保真通过**：沿0f-before完整原响应及此前实际installed样本，`m3-owner-compare-01a130d6-installed.json`、`m3-owner-classified-01a130d6-installed-v2.json`。原窄分类73／20／15／1／5，全部unresolved0；ordinary／AI／configuration逐字精确，只有既有声明查询/版本字段。每种完整原响应及收集日志只在service保护目录，无rawprivateDTO/secret/access_id输出，无新0baseline或广泛null/schema忽略。

**全KV精确列明**：最后保护 `service/m0-last-live-webview-01a130d6.json` 有4键；`m0-full-kv-compare-01a130d6.json` 对0f-last-live原3键及a2-owner-post原3键完整核对。对0f有两导航原字节变化（字段顺序／实际当前view），对a2原3键逐字相同；其他原键精确。仅新增本轮实际open/Back产生的一个 `nanfeng.asset-analysis-page.v1:<principal>`，严格 `{version:1,page:"overview"}`。准确生产链为 Identity→Ledger identityOwner=profile.user_id→CurrencySummaryPanel owner→AssetOverview owner，新增后缀与当前受保护profile.user_id精确相等。前一次拿authority-user identity key比较false属于错层比较，不改存储值；不宽忽略资产前缀，不称allKVbyteexact。完整owner与原KV值保管，不打印。

## 一次平台fallback及历史崩溃边界

先确认无overlay/IME/preview/exit/logout/可见未知写结果、无financial input/preview/confirm、本轮8owner和全KV已保护。只发送一次系统Back，命令UTC **01:11:43.731101～01:11:43.807751**。实际本boot PID3283 exit-info，设备GMT **2026-10-13 01:11:43.884**，**reason1 EXIT_SELF／status0／trace=null**，最终pid空、Launcher焦点。`m0-platform-back-final-01a130d6.json`及service原exit-info/crash/focus；本次没有匹配Native crash，匹配pid crashlog0B。

退出瞬间WM旧焦点仍MainActivity，驱动随后evaluate已关闭WebView导致ConnectionClosed；`m0-platform-back-01a130d6-once.log`保留。最后由独立只读ADB核真实终态，不冒正常CDP回包成功，不重复Back或重新start来擦红。

旧23ec PID3458／boot9a75／GMT2026-10-12 15:25:22.844 reason5/status11、Trichrome libmonochrome_64.so BuildID2fdf…destroy栈仍未解释。本次一次Exit0只放行实际路径，不证明旧SIGSEGV根因已修复，不全局吞Back、不乱用自有SO symbolicate、不改旧收据。

## 当前停止点与下一安全工作

ROOT允许同boot普通App cold复核。真实状态Awake／deviceLocked0／RUNNING_UNLOCKED后，一次冷启动脚本先在 **5.5GiB=5,905,580,032B** App门禁失败，**尚未发送am start**，没有App新PID/重复OS PIN/安装。随后只读一次测量 **4,755,771,392B**，不能把此值冒称失败assert那一时刻精确采样。`m0-app-cold-resource-block-01a130d6.json`。不降门槛、不反复等待内存偶然回升、不关其他App/扩分页；Appcold授权驱动已准备但未执行，不冒cold保真。

原HANDLE已在App确实退出、原材料/本轮完整8owner/KV已保管、没有未决认证或OS文件操作后正常 **sync＋emu kill**：`m0-preclose-approved-01a130d6.json`、`m0-owned-avd-01a130d6.json`，normalClose=true／originalHandleTerminal=true／guardian exec32192 **exit0**；现在qemu/emulator/本guardian均0。未单独读取qemu ExitCode，不称其0。不把pre-exit最后成功响应冒称post-exit或Appcold重读。

下一ROOT唯一串行：即时资源门禁允许时同原userdata/AVD参数/no-snapshot受控cold，先核ee安装与首装，无需重建/重装；准备同一有界正常身份/owner字段与结果序列，实际新PID完整8owner/17collections＋4KV保真，区分wholeAVDcold与同bootAppcold。已准备 `m0-app-cold-authorize-01a130d6.py` 与原8owner collectors cold模式，但wholeAVD需新boot绑定/新tag不可覆盖本轮。若资源层暂缺，安全必要代码层按完整MASTER继续；不恢复G03、不重跑已绿42/56、只跳对应真实Query/FundXML/issuer材料层，不wholeblocked或goalcomplete。

当前手机保持5底／头像11／白正常橙；用户新父AGENTS桌面灰白recipe只在未来桌面实现触发，不临时改手机皮肤。所有永久设备/connected/源码apply_patch/固定cache/Node2048/Rust8MiB/真实签名分层边界保持。

状态同步前快照 `.runtime/android-identity-qa/m0-before-status-01a130d6`；回滚只撤本轮QA辅助及文档最新入口，从快照恢复摘要，不回滚DB、包或业务资料，不动此前1824WIP。无产品源码回滚增量、无全局规则/技能/记忆修改。工作流审计HARD_ERRORS none，AGENTS软长警告保留；主要设备阶段完成后仅同步交接与官方final，停止写测建/设备，ROOT自动同模型接续，不自行开第二写者。

最后原JS/CLI门禁 **WARN：context61.23%／effective519237**，原始累计17365573仅诊断；`.runtime/android-identity-qa/m0-final-budget-01a130d6.json`，实际官方父终态／已归档完整SHA刷新完成，requires_user_approval=false、安全设置未改。收尾模型/权限再核仍与ROOT一致；当前qemu/emulator/guardian均0。最终1826 all WIP（1824原有，加本交接与原状态矩阵原字节归档各1）；PROJECT_STATUS已缩为5138B，原29313B历史矩阵SHA一致保留，MOBILE_FIRST只加最新短路由。此后本writer停止全部源码/测试/构建/设备动作，只官方final交ROOT。
