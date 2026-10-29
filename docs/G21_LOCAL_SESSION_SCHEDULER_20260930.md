# G21 本次会话本地调度：实现及分层收据

## 最新接续 01a0f245：80070490已解，真实系统历史与停止撤回已验

- 已创建唯一下一接续 `01a0f25d-8fb4-7bf2-92cd-f9e13e070f96`，显式model=`gpt-6.1-sol`/thinking=`medium`，创建后只读SQLite再次回核原始主线及新接续实际均为 `gpt-6.1-sol/medium`。本聊天停止编码，下一聊天继续同checkout单编码链。

- 交接前最终功能审阅同步后完整Debug `g21-notification-registration-final-catalog-build.log` exit0，SHA `AB89B4C50F058CABF35383E5AFEE2A61947AB16726318A0873F6BD0305EB4EA7`；与030752F3业务代码相同，仅功能审阅声明更新。无Debug运行；Release129372响应。context_gate **73.06% HANDOFF**，停止编码并串行接续。顶层CURRENT/next、MAIN_FUNCTION_REMAINDER及EVIDENCE_MATRIX最新入口和G17/G21行已同步，历史保留。
- 明确后续风险：`forward_activations` 当前先置 `activation_forwarded=true` 再忽略 `app.emit` 结果，派发失败可能丢导航；尚未发生真实点击，不能把上述未点击超时归因此。待同一后续主能力中核验错误传播与有限重试（不得重新提交OS通知）。重登通知空授权/0回执新增断言尚未运行，不为已绿链重复扩字段；按差距矩阵先选下一未实现主能力。

- 原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 与本接续 `01a0f245-810e-7f03-9fe9-f1ad45a3e2e1` 已只读SQLite核到 `gpt-6.1-sol/medium`。全部WIP保留，单编码链，无worktree/reset/clean。
- 官方 Windows Toolkit `ToastNotifierCompat.Setting` 先调用 `PreRegisterIdentityLessApp`，源码明确未打包应用须先发送通知才能读Setting。见 https://github.com/CommunityToolkit/WindowsCommunityToolkit/blob/main/Microsoft.Toolkit.Uwp.Notifications/Toasts/Compat/ToastNotifierCompat.cs 与同目录 ToastNotificationManagerCompat.cs。本实现仅在本人勾选并启用且Setting返回80070490时尝试一次注册探针：无业务内容、SuppressPopup、15秒过期、精确随机tag及owner group、先登记尝试再Show、立即精确Remove、最后重新读真实Setting。未知仍不开启，不重发；没有新增CustomActivator或复用PoC COM，没有改全局权限。注册探针单独回执，不充当业务提醒。本人新授权先分配新epoch，旧探针失败/迟到回调不停止新授权，当前epoch失败仍停止。
- 普通Rust check通过 `.runtime/g21-notification-registration-check.log`；内部epoch/身份/去重合同1/1 `.runtime/g21-notification-registration-session.log`；前台2/2 `.runtime/g21-notification-registration-ui.log` 及再核2/2 `g21-notification-registration-adjacent-ui.log`。这是内部合同与前台证据，不替代GUI。
- 完整Debug通过 `g21-notification-registration-debug-build-final.log`，SHA `030752F3762B03C2D5F4521EA2F1FA0402165F119C6E7EDD2805D66CD357F17E`。首次正常GUI已越过原权限断言并核到一条精确Windows业务历史；后续失败分别为返回收件箱尚未读取、再次点击已展开设置标题使通知区折叠。仅补等待实际目标提醒出现及条件性真实summary点击，原权限/精确历史断言不降级，旧失败日志保留。
- 最终正常GUI `.runtime/g21-notification-registration-stop-native-ui.log` **1/1、0skip、stderr空、61.00秒**：真实Setting允许→自然Run1→精确通知ID/job/run/completion提交且系统历史存在→原提醒回精确job→设置集中停止→该精确系统历史不存在→11秒无新增→本人恢复Run2/同提醒去重→正常关窗重登空调度授权→11秒仍Run2。此构建后功能审阅补正“系统通知未接入”旧声明；测试再补重登读取通知空授权/0回执，尚待运行此新增断言。
- 有限真实点击专项 `g21-notification-real-click-native-ui.log` **失败**：同样已提交且精确历史存在，但未取得实际系统点击，90秒等待后未收到Activated/精确job导航。`@oai/sky`经独立node_repl可初始化并读取Debug窗口；list_windows/list_apps未返回Toast/通知中心可点击窗口，没有使用Win键、没有注入handler或事件，没有请用户操作。失败不是已完成点击后的路由失败。真实点击仍未验，不无限困在该细节；后续有合法可观察系统UI再核验。
- 普通Release PID129372响应、原指纹保护；自动隔离GUI测试自然退出，旧G10 root/DB/WebView/17379/CDP9239不动。所有Cargo串行且仅scripts/cargo.ps1；App仅scripts/app.ps1 -Mode build -FoundationProbe，固定D缓存；Node2048与临时环境恢复。G17/G21及G01–G24均未整体放行，后续先按当前主要能力余项核源，缺真实资料/凭据暂跳。以下均历史。

## 最新接续 01a0f219：集中停止GUI已解，本机通知真实权限红灯继续

- 已显式创建下一同checkout接续 `01a0f245-810e-7f03-9fe9-f1ad45a3e2e1`，派发前及创建后SQLite实际回核原始主线与新接续同为 `gpt-6.1-sol/medium`。本接续停止编码，由新接续继续唯一编码链；不以本通知权限红灯作永久跳过。

- 原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 与本接续 `01a0f219-ca98-75d3-b3ab-b5a64228f37c` 已两次只读SQLite回核同为 `gpt-6.1-sol/medium`。单主代理、同checkout全部WIP保留、源码仅apply_patch；没有worktree/reset/clean、真实数据凭据设备或发布操作。
- 原1930停止断言保持。两次完整DOM采样证明不是“已停止：error”文字问题，而是跨页WatchPanel的inbox自动watch_view与手动调度读取碰撞，Ledger.run的requestInFlight门禁直接返回undefined。watch_view改经既有身份只读串行队列，写操作仍有原门禁并传播实际错误。跨页在途读回归1/1，相邻7/7。完整Debug构建通过；正常GUI `g21-session-read-queue-native-ui-final.log` **1/1、0skip、stderr空**：自然Run1→设置集中停止0授权→11秒无新增→本人恢复Run2/同提醒去重→正常关窗重登→设置空授权→11秒仍Run2。重登1952最初没有导航设置，DOM确为首页；已补真实设置按钮，不降低断言。旧失败日志保留。
- 下一主要能力已实接普通windows-app：`identity_watch_notifications.rs` 持有身份会话、授权轮次、精确Reminder/Job/Run/Completion、32条容量及先登记尝试后OS提交；停止/锁定/退出撤销，本人新授权不重发旧ID，旧epoch迟到失败不停止新epoch。默认Windows内容仅“有新的本地观察提醒”，不含金额、账户、证券或原文；不更改历史 `local_inbox_only`，这是另行本人授权的通用呈现通道。每轮至多提交一条。设置新增折叠内 `SessionNotificationControl`、严格owner/字段、本人勾选、失败先重读、实际快照、精确tag/group历史与点击回调分开；功能审阅同步。原生当前身份串行控制 `WatchNotificationControl`，普通ledger execute拒绕过。点击代码经当前认证owner/epoch转发到前台，再正常读目录按精确提醒/任务定位；**真实OS点击尚未验**，不能宣称已通。
- 普通Rust check与TS通过，前台最新9/9 `g21-local-notifications-ui-final.log`、跨页回归1/1。原生Session内部身份/历史时点/去重/epoch合同1/1 `g21-local-notifications-session-contract-final.log`，这是内部合同，不等于实际control权限/恢复GUI已验。自然计时器停止/恢复/锁定重开工程合同1/1、22.13秒 `g21-local-notifications-scheduler-runtime-final.log`（foundation-probe）。第一次与GUI并行跑Cargo资源 staging被在用node.exe锁定；该失败保留，后续只在GUI自然退出后串行执行，不能并行此类检查。
- 新通知代码引入真实窗口激活路径后，普通lib测试EXE装载 `0xc0000139`。PE精确发现System32/comctl32.dll缺TaskDialogIndirect、测试EXE无manifest；不是PATH猜测。build.rs用外部XML `/MANIFESTINPUT`+EMBED为lib测试合成Common Controls v6，bin显式MANIFEST:NO保留Tauri已有resource.lib清单，避免重复ID1。第一次含空格MANIFESTDEPENDENCY导致LNK1181、第二次全局EMBED导致bin资源重复LNK1123，均保留。最终lib合同通过，PE实读单份v6清单；完整GUI构建也通过，无DLL复制/系统配置变更。
- **当前真实红灯**：正常GUI本人读状态→勾选→启用，在 `native-identity-ui.test.mjs:1873` 未开启。第一次只shortcut、新版另登记HKCU `Software\Classes\AppUserModelId\com.nanzhufeng.zhitou.local.debug` 后均仍是 `ToastNotifier.Setting()` HRESULT **80070490**，状态尚未读取、deliveries=0，不能将unknown当allowed。两日志 `g21-local-notifications-native-ui.log`、`g21-local-notifications-identity-native-ui.log` 保留，stderr空。后续真实系统历史/集中停止撤回/重登通知授权/系统点击未执行。登记仅本应用DisplayName与NanfengExecutable，不改通知总开关、不覆盖其他shortcut；新版UI已明确说明。可继续核Windows应用身份/shortcut/进程AUMID/COM注册完整性，或有证据设计本人明确试发+未知权限回执；不能回退PoC固定tag、假权限或绕过严谨owner。
- 最新完整Debug `g21-local-notifications-identity-debug-build.log` exit0，SHA `D78FF5EEE9DC5A86BBCF66586D98C887286BE7A4EC8999F61402B21AAE75194E`；该构建后只修通知身份注释，业务源码一致。固定D缓存，C102.4/D478.9GiB。自动隔离测试均已退出，当前无Debug；旧G10 root/DB/WebView/17379/CDP9239保留，不把旧pid当当前。普通Release129372仍响应、未关闭覆盖。工作流审计HARD_ERRORS none、软警告既有；context_gate70.03%触发接续。
- 接续必须先解本机通知真实门禁与闭环，再继续G17/G21及G01–G24剩余项，缺真实资料/凭据可暂跳；不以以上局部绿灯结束，不扩自动交易或未授权外发。上节及以下段落均作历史。

## 2026-09-30最新：设置全会话状态与集中停止，正常GUI仍有红灯

- 本接续`01a0f1f2-30f6-7ba3-8171-a2d1373d4897`实际模型与原始主线均`gpt-6.1-sol/medium`。设置新增原折叠区“自动化与通知实际状态”，严格认证owner读取全部会话授权、最后原生轮询和逐任务错误；支持集中停止，不改变持久Run/Reminder、不自动恢复授权。回包缺失、错身份或停止后仍enabled不显示成功，先重新读取状态。恢复仍须原任务本人授权。
- 原生`watch_scheduler_state`/`watch_scheduler_stop_all`属于身份串行Runtime安全会话入口；普通ledger execute拒绝绕过。返回owner绑定当前缓存认证profile；原生每次实际poll记录last_poll_ms，UI将状态明确列为本次读取快照，不据旧快照声称持续运行。锁定/重开继续撤销授权，历史保留。
- 新设置2/2及相邻控制2/2通过，`.runtime/g21-session-settings-ui.log`；TS及完整Debug构建通过，日志`g21-session-settings-debug-build.log`。新SHA`AE517067B879810ACE6D0CC389A5D64886B6DFD1CD9F8A15A37DAD5D20C3BE50`，同时含G04完整历史包装复用ocr-text及功能审阅最新说明。真实原生计时器`watch_scheduler_real_timer_stop_resume_lock_reopen`扩为从全状态读取和集中停止，再原任务本人授权恢复及锁定重开，通过1/1，`g21-session-settings-runtime.log`。
- **尚未通过的正常GUI链**：定向原生页面新建合成研究/估值/观察→自然计时Run1→设置读取1项授权与最近轮询→集中停止回执0项均到达；回提醒中心点“读取调度状态与运行历史”后，未等到固定文案“本次会话未开启或已停止”，失败在`native-identity-ui.test.mjs:1930`。该步后“停止超过到期不新增/原任务恢复/关窗重登”未执行，不能将工程绿灯称此GUI链已验。`.runtime/g21-session-settings-native-ui.log`保留失败现场，stderr文件为空。下一步先直接记录该控制的实际完整状态/错误，区分产品状态同步与过窄断言；不能无依据扩大等待或降低门禁。
- 原Debug114984已正常关窗以构建；旧G10 root/DB/WebView/17379/CDP9239保留。此次失败测试是另一自动隔离root/动态端口，不是旧G10；不要混同普通Release129372，后者始终保护。下一次启动旧现场须`.runtime/g04-valuation-start.ps1`，不得以旧pid收据声称当前运行。
- 下一个主增量必须接本机Windows通知：本人权限/显式开启、默认不含金额/原文、身份隔离、去重、停止及失败可见；本机通知不依赖真实行情凭据，不能永久以“未接入”代替实现。真实外部行情刷新缺资料/许可可暂跳；G17/G21和G01–G24未整体放行。现有`notification_{identity,activation,receipt,probe}.rs`仅工程PoC，先核当前调用边界。

以下按历史证据读取。

2026-09-30；对应 MC-00/08/10/12/13，领域所有权为既有 watch Job/Run，原生身份 Runtime 持有会话授权。本地会话正常页面链已通过；G21 与 G01–G24 未整体放行。

## 已实现

- 现有观察详情中的低频会话开关：先读状态，再本人勾选开启；停止无需再次授权，恢复必须再次勾选。设置功能审阅列出去留及入口建议。
- 普通 Windows 配置启动单个原生 worker，5秒一轮，繁忙跳过、至多一个任务、最多32个会话授权任务，按最近检查时间轮转。任务间隔至少5秒。单个 worker 固定8MiB栈；默认 Windows 测试栈曾出现 STATUS_STACK_OVERFLOW，明确记录此容量门槛，不设无限线程或无限资源。
- 授权仅在当前进程/身份会话内。锁定、打开恢复工作区及主库切换撤销会话授权；退出后 weak Runtime 引用释放。历史仍在本人加密库，重登不自动重新授权。
- 使用既有冻结 Job/Run、来源、预算、隐私和日历规则。一次 tick 将 Run/Attempt/Completion/Notification 作为同一事务提交；来源指纹变化则拒绝事务。未决结果不盲重试，不创建外部付费 attempt。
- 本地确定性执行以 CostStatus::Reported(0) 及明确 local-only-deterministic-scheduler 来源记零费用；不声称真实供应商费用已核对，不联网、不调用 AI、不写正式账务、不发系统通知。
- 缺日历记 UnknownCalendar 与去重失败提醒；未变化不重复通知。失败停止会话任务，读取显示原因。当前时区与冻结偏移不匹配时拒绝授权；夏令时变化不自动改写冻结绑定。

## 验证

- 真正原生后台定时器工程合同通过：不调用手动 tick，等待自然触发；1条运行/1次尝试/1条完成、日历 Unknown、零费用；停止超过到期时间不新增，显式恢复再新增，同未知日历提醒数量不变；锁定重登保留历史且授权为空。相邻人工预览/确认/只读合同通过。当前完整定向日志：`.runtime/g21-local-scheduler-runtime-tests.log`。
- 前台调度开关2/2、相邻收件箱3/3；每个 Node 2048MiB，并行冲突警告出现后改用 test-concurrency=1 复核。读取调度状态同时回填观察历史，未读或缺回执不能声称已开启。
- TypeScript/Vite、普通 Rust check --tests 及固定 D 盘 foundation-probe debug构建通过。最终 debug EXE SHA-256 `C6C8DE71FD6EC0FF56F5DF40B7BD0DF72D5DA7862E8AC14B18CA61F5C4AFDA8B`；构建日志 `.runtime/g11-g13-domain-receipts-debug-build.log`。普通运行 Release 没有覆盖。
- 最终隔离正常 Windows 页面专项 **1/1、0 skip、NodeExit=0**：正常研究保存/发布→正常估值表单保存/发布→提醒中心读取→本人会话授权→自然5秒计时触发，Run/Attempt/Completion各1，UnknownCalendar及一条本地提醒可见；清空任务选择后点击该收件箱提醒，返回精确冻结Job ID；重读调度回执后停止，超过到期时间没有新Run；再次本人勾选恢复后Run2，未知日历通知去重；正常关窗重登后历史仍2且授权为空，等待到期仍无新Run。`.runtime/g21-domain-receipts-native-ui.log`；stderr独立保存在 `g21-domain-receipts-native-stderr.log`，为空。每Node2048MiB、test-concurrency=1、只匹配 `native local scheduler naturally`，隔离合成root及端口；没有人工tick/注入时钟，也未关闭用户身份服务。
- 页面锁定、恢复工作区、主库切换不据此称原生页面已验；工程锁定合同另有上述日志。系统通知、应用外调度、真实外部来源/供应商及持久授权仍未放行。

## 前置产品风险已修复，历史红灯保留

`researchCandidateDraft.ts` 正常人工候选、`ResearchPanel.tsx` 高级模板、`ValuationCandidateForm.tsx` 正式 Thesis 引用均使用浏览器 JSON.stringify 重算指纹。Rust research::fingerprint 对声明结构序列化计算。foundation-probe 的 Value 回包会重排 map 字段，隔离链已复现研究候选指纹冲突；只在 G21 合成夹具中按原 ResearchEvidence 字段顺序重建同一证据指纹后，研究候选及发布通过，但正常估值保存又被领域门禁拒绝。

以上为先前失败现场。现已由 research_view/valuation_view 从 typed 领域事实返回明确证据/Thesis指纹，正常候选及估值表单引用领域回执，Rust继续重新校验。临时 schedulerFixtureEvidence 字段重排补丁已删除。前台22/22、存储研究/估值各1/1及正常原生前置通过，见 [G11/G13收据](G11_G13_DOMAIN_REFERENCE_RECEIPTS_20260930.md)。普通typed IPC是否必现原故障未作为已验事实。G21测试入口另修正旧 `.ledger-shell` 选择器与加载完成等待；实际证券时区从隔离身份库读出，以当前时点求偏移，不硬编码纽约/上海。

## 当前运行保护

根任务已通过 scripts/app.ps1 -Mode release 更新普通 Release，SHA-256 `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA`，PID129372、标题“南枫智投”、响应正常，11项橙白访客主壳已展示。路径 `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou.exe` 运行中，禁止覆盖/关闭。本任务曾停止并发 debug 构建以避免混版；之后仅构建独立 debug 层。后续观察刷新细化在新 debug 内，不能推定全部最新源码已入运行 Release。

同 checkout 保留全部 WIP；无真实资料/凭据/外部发布/设备验证；禁止 connected*AndroidTest。
