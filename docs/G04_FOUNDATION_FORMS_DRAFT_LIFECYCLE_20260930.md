# G04 证券、负债、报价与 FX 主要表单组

2026-09-30 最新：本组普通完整历史读取与FX真实控件清空已补验，前台8/8、三项定向原生合同及完整Debug通过。正常GUI证券/负债/FX完整明细在关窗重登后逐字一致；G04全部草稿与G01–G24仍未放行。

## 本接续普通历史与文件控件补验

- 本接续`01a0f1f2-30f6-7ba3-8171-a2d1373d4897`及原始主线`01a08ba0-6c5c-7be1-939c-23b22d970eac`实际SQLite回核同为`gpt-6.1-sol/medium`。全部WIP同checkout保留，单主代理、源码仅apply_patch。
- 证券普通`security_history`读取同证券工具完整上市版本与引用来源，最多256版，超限明确容量限制，不提示不存在的缩小范围操作。该入口不调用恢复屏障、不使正在编辑的预览失效。FX普通`fx_archive_history`按当前身份和可选UTC归档起点读取最多256条，核对观测、原文件、SHA、理由及本地权限；超限或缺失来源明确报错。证券/FX界面与认证profile.user_id严格匹配，自洽的错身份回包也拒绝展示。负债沿原`liability_read`展示完整历史事件，而非只列表ID。FX匹配成功才清真实file input.value；明确absent继续保留原文件和草稿。
- `FoundationDraftLifecycle.interaction.mjs`最终8/8：实际FileList匹配后清空、错身份自洽回包拒绝、原恢复/草稿合同均通过。TS通过。原生`foundation_fx_history_reads_full_source_after_reopen_and_rejects_foreign_identity`、`foundation_recovery_liability_and_fx_fence_late_original_writes`及扩充`security_revision_native_preview_confirmation_and_lock_cleanup`各通过；证券预览间读历史仍能正常发布，完整历史关库重开一致。日志`.runtime/g04-foundation-history-{ui-contract,native-contract,security-native,ts,rust-check}.log`。
- 完整Debug构建exit0，日志`g04-foundation-history-debug-build.log`，SHA`D7B04329A59AE14E171AC3AF4FD87B1FF7A9DF761EED2C66823E0AF2C2A65DA3`。首次Rust检查因旧Debug身份资源在用而失败，正常关窗112856后复核通过，不强杀身份服务；普通Release129372持续响应且未关闭覆盖。
- 正常GUI在142572中普通读取证券同工具2版/2来源、负债历史`6c9ee15cb8fe5e4a3227c8e0f1904e14`完整事件，新增一条虚构FX归档只验证控件清空（无真实资料/联网/交易）。实际file.files=0/value空、理由空、控件重新可用。正常关窗142572并以同root/DB/WebView/端口重开114984、合成在线登录后，证券完整JSON显示、负债完整事件JSON显示及两条FX完整JSON显示均与before逐字一致。证据`.runtime/g04-foundation-history-{security,liability,fx}-{before,after}.json`及`reopen-comparison.json`；它们是正常可见DOM结果收据，不是独立重放日志。
- 本SHA仅补普通明细复读与FX清空，不混同3A04的关闭/注销/锁定保护矩阵，也不将局部合成链称真实投资验证。下一主能力转G21本地调度在设置中的真实会话状态与集中停止，系统通知与外部自动获取仍需独立闭环。

## 本次接续新增事实（旧段落按历史读取）

- 原始主线与本接续`01a0f1c0-894c-7ee0-ba50-aa4d275e11f0`已实际SQLite回核同为`gpt-6.1-sol/medium`；接续前主线再次回核同值。
- `foundation_recover`经原生身份Mutex串行入口先失效原报价/证券/负债token，再返回精确身份回执。证券核对完整历史发布来源/版本指纹；负债核对原账户与完整事件。FX新增命令ID及会话终结集合，读回执先封旧命令，迟到/重复写拒绝；无ID旧API回执不声明terminal。同步ref阻止同批多次确认。缺/错owner、错正文、非terminal继续锁定，terminal且明确absent才保留输入重新审阅。
- 新前台6/6包含pending、absent、错账户/owner/来源、同批双击；三项身份合同通过（负债FX屏障、报价、证券）。首次合同发现新请求漏入旧分发，拒绝屏障仍保留，补路由后通过。日志`.runtime/g04-foundation-recovery-*.log`；TS通过。功能审阅已同步。
- 新完整Debug日志`g04-foundation-recovery-debug-build.log`exit0，SHA`1ACE5C63A7C1F4652374A7E89B0C73531CF1C17827542ED7BF2F8A4EF96B7D32`。旧70760/身份134620及本轮158264均正常退出；现112856/身份153748，原root/DB/WebView/17379/CDP9239，在线合成登录验证、首页、窗口响应。
- 正常GUI保存合成报价`d1c4f53291362ac634a87b2bdb092cd2`、零负债历史`6c9ee15cb8fe5e4a3227c8e0f1904e14`、同上市身份`c21a6e8dead7b79ba52bcf15118dcb67`代码G10GUI→G04SYN及虚构USD/EUR文件。关窗重登报价同ID全部展示逐字一致；负债历史同ID/时点和依据正常返回；证券目录新代码返回。before/after JSON仅DOM结果汇总，非独立重放日志。
- **证据限制/下一步**：负债历史列表未展示账户/顺序等全部原事件字段，before只存列表，不称完整事件GUI复读；证券/FX没有完整历史回执普通读取入口。FX状态file已清空但原生文件控件仍显示旧文件（files=1），待修。SHA3A04的四领域关闭/注销/锁定取消与跨页、新建账户保护已补验；SHA1ACE只验正常保存与退出重登，未重复全保护矩阵。勿为此伪造内部handler/数据库回包；收窄补必要普通明细后转下一主要能力G17/G21等，不无界扩测已绿字段。
- 普通Release129372/SHA4F78184B响应与指纹保护；C103GiB/D483GiB，固定D缓存。context_gate70.07%HANDOFF；工作流审计HARD_ERRORS none，软警告既有。动态快照`.runtime/g04-foundation-recovery-handoff-baseline`。无真实投资/截图/设备/发布。

## 范围与行为

对应 MC-03/04/12/13：Financial Foundation 拥有证券身份，Ledger 拥有负债事实，Market Data 拥有行情/FX；本组只完善现有表单的草稿与确认结果生命周期。全部 WIP 留在同 checkout，没有 worktree/reset/clean，没有真实资料/凭据/设备操作或发布。

- 公共 `JournalDraftState` 增加可选领域标签、返回页面，保留基金旧调用兼容。`Ledger` 正常关闭、注销与锁定向主壳传实际不确定领域，负债账户切换/创建须先决定草稿去留。
- 证券修订登记完整字段；更换身份需明确丢弃，取消保留。来源消失保留输入。发布回包丢失锁定原预览，正常证券目录按完整身份/版本匹配后才清空完整对应输入。
- 负债事实与零负债历史确认登记输入；保存后正常读本账户事件，按唯一 ID 与完整事件核对；回包丢失、缺记录或内容冲突保留并禁重提。
- 报价保存保留原 command ID，成功回包后也必须正常 `market_quote_read` 核对完整 command（仅确认时点允许推进）及 view；错内容、缺字段或异常继续锁定，成功仅清本次表单。报价仍只保存来源，不生成成交或收益。
- FX 归档新增身份绑定只读 `fx_archive_receipt`，按本次提交时段、原字节/SHA、理由与授权查找唯一记录；读取一致快照至多 256 条，超限、冲突或无效证据报错。结构化明确 absent 时保留输入并取消授权，须重新审阅；正常匹配才清 FX 输入。文件/理由/授权在待核对时禁改。ECB `FxProbe` 只有公开参考读取，无用户草稿，未扩展联网。
- 原生检查发现 ResearchPanel 内嵌 JournalDraftContext 只上传 dirty 布尔值，报价 uncertain/label/page 被吞。已修复嵌套登记向父容器转发原领域元数据；新增测试通过。最后一次构建包含此修复。
- 设置“功能审阅”已列本组去留、按需入口和理由，未新增常驻导航或按键。

## 证据

- `FoundationDraftLifecycle.interaction.mjs` 最终 6/6：跨页/注销卸载、证券替换取消、丢发布精确版本读回且清完整字段、FX错hash/理由/明确absent重审、负债丢历史回包精确事件恢复、报价丢回包经真实嵌套ResearchPanel转发。`.runtime/g04-foundation-interaction.log`。
- 工作区定向最终 7/7：多领域 uncertain 关闭/注销准确返回、基金旧行为、定存/负债账户替换取消、关闭与锁定保护；嵌套转发修复后完成定向复核，`.runtime/g04-foundation-workspace-interaction.log`，不冒充全批。存储与面板合同及基金6/6均通过，`.runtime/g04-foundation-targeted-checks.log`。TS通过。
- FX storage 1/1：身份隔离、原内容/理由与时段匹配、明确不存在、重复记录拒绝；`.runtime/g04-foundation-fx-receipt-test.log`。执行只经 `scripts/cargo.ps1`，固定 D 盘缓存。首次 `--exact` 被PowerShell参数层消耗，改唯一测试名过滤；初次read闭包错误改用既有只读事务helper后通过。
- 早先无必要的全 InvestmentWorkspace 批量发现4个失败；基金提示文字回归已修复并定向通过，其余3个旧基金新账户/抄录/范围夹具与现存精确重读路径不符尚未修订，不声称全批绿色。后续只做本组最小充分验证。
- 第一次完整Debug `.runtime/g04-foundation-debug-build.log` exit0，SHA `757752F45FFF21906B9885691ADBF936E51B9C718BF11E5675643A78EFCE46A6`。PID120240/身份141476：正常合成登录和在线检查；四表单输入跨页保留、证券替换取消、负债账户替换取消、关闭/注销/锁定取消保留通过。报价真实入口须先读取卖后跟踪；最初未读取时入口不存在，随后沿正常入口补验。没有保存金融记录。
- 第一次原生提示把报价标为研究，发现嵌套转发缺口后修源码。仅明确丢弃本轮验收输入正常关窗，PID120240及身份141476消失。
- 最终完整Debug `.runtime/g04-foundation-debug-build-final.log` exit0，SHA `3A04CA1978C6D712F0792B8958540A8744F6F2953E587226317C707BB369052B`。最终PID70760/身份134620，原root/DB/WebView/CDP9239/身份端口17379保持；正常合成登录、检查在线会话与异步read后已验证，实际窗口“南枫智投”且响应。未再抢焦点、未做截图。
- 普通Release PID129372/指纹 `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 再核实并保留。本轮C约103GiB/D487GiB，固定`D:/CodexBuildCache/nanfeng-zhitou-target`，未产生第二套缓存；临时RUST_MIN_STACK=8388608 finally还原。

## 未完成与接续

1. 最终SHA的正常四表单/替换/关闭/注销/锁定复验、必要合成记录保存→关窗→同ID正常复读；不重复已绿全部外围合同、不造真实投资或基金资料。
2. 报价 `market_quote_read` 目前以 Result/String 报不存在，没有结构化权威 absent；缺字段或错误文本不能解锁。证券目录没有历史全版本精确缺失证明，负债缺事件完整/账户绑定回执仍须核验；当前保守锁定，不能称所有失败重试闭环完成。
3. 若需修复权威“未保存”分支，作为本组核心恢复继续处理，不另开每个小字段任务；最终改源码则先正常关闭精确Debug后再完整build一次。缺真实来源/凭据暂跳，继续剩余G01–G24，不扩G16。
4. 模型策略按 `CODEX_TASK_MODEL_POLICY.md`：原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`；2026-09-30只读实际SQLite回核主线与本接续 `01a0f18d-269a-7700-b0ef-49f600c66bad` 均 `gpt-6.1-sol / medium`。下一create_thread前重核并显式传model/thinking，创建后回核，不能依赖“默认模型”。

原生小JSON仅实际DOM/进程工具输出的人工汇总，不是独立重放日志；无视觉截图、真实投资验收或正式发布证据。上下文门禁70.49%触发紧凑接续，保留现场。
