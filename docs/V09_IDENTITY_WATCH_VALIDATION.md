# V09 身份本地观察与提醒验收

状态：本地合成增量已实现并验证；完整V09/V00–V10未关闭。基线70a30f6，MC-08/09/12/13，ADR-069。范围见 [Scope](V09_IDENTITY_WATCH_SCOPE.md)。2026-09-11 增量补齐应用中断后的显式结果未知登记，不扩大为后台或真实行情能力。

## 唯一业务链

复用watch_jobs唯一领域：当前身份正式估值的原文根范围→冻结job/任务键/日历listing与revision/时区和明确offset/间隔/退避/隐私/预算→人工预览复选→冻结run资料及截止→attempt/合成结果和费用→变化去重的本地提醒/无变化安静→取消/恢复审阅。

创建任务默认未授权私有资料读取；未授权保留PausedPrivacy。预算/每次预留显式输入，费用Unknown不当零、剩余预算未知并阻断。结果未知不盲重试，必须先本人确认费用、明确重复风险与同attempt重试。没有后台调度器、网络、AI分发、外部通知或投资账务写入；network_allowed/financial_write_allowed/ai_dispatch_allowed均false。需要模型的任务另走V08完整冻结与隐私费用门禁，本入口不能代替。

市场日历为独立人工预览动作，来源local-synthetic-human-calendar明确可见；按冻结listing时区和用户声明固定offset计算日期，不用宿主日期、真实市场日历或自动夏令时推断。缺值Unknown，节假日/休市Waiting，冲突不能视为交易。run冻结既有资料和日历，后续资料不改旧run。

每个动作都有Native内存token、5分钟有效期、本人复选、owner和全量审阅指纹；错误token、锁定、切换、来源变化失效；取消预览零事实。确认事务重验，Completion与Notification原子追加；精确重试幂等，变更提醒依据领域dedup_key，提醒仅本地存储。

对于已持久化但未有 Completion 的 attempt，`reconcile_unknown` 是唯一补终态动作：必须指明 `process_interrupted` 或 `timed_out` 并填写非空理由，才追加既有 `ResultUnknown + Unknown` 费用事实。恢复后不自动重发、不把未知费用记零；需先明确费用、再勾选重复执行风险并授权重试。定向领域合同与当前 Windows WebView2 隔离工作区均走过“Begin → 精确停止应用 → 重开显示结果未知 → 登记进程中断 → 核实 0.1 USD → 授权重试 → 第二次 Begin/Ready”链；没有网络、模型、外部通知或交易写入。

catalog24追加market_session_observations、25追加watch_job_facts；1–23不改。active/recovery审计包括非空观察和日历事实，空历史兼容。恢复Ledger/Native双只读；报告total_changes为零且没有watch_job_report_cache。Native独立watch分发，不把新领域的大型临时值放进主dispatch；实际Windows无栈崩溃。

## 验证面

- watch核心8、存储5、跨进程1通过：初始化/无变化安静、单条变化/失败去重、日历未知/休市/冲突、断网/休眠/来源失败/限流、退避与RetryAfter、未知结果、费用/隐私/预算/取消、篡改、通知部分提交与缓存中断回滚。
- 市场日历核心4、存储2、跨进程1通过：非UTC跨日期按明确offset而非宿主时区、缺失/假日/停牌、冲突、listing时区绑定、重新计算SHA的字段篡改与事务回滚。
- 身份工作区13通过；新增观察合同覆盖预览零写/复选/过期/幂等、有效job后非法owner取消的事务整体回滚、初始化/无变化/变化一条/再次无变化不增提醒、未知结果和未知费用、明确重试、预算/隐私暂停、新日历使预览失效、取消、备份恢复事实相等、异身份与恢复只读。
- Native28通过；新增真实token、错误token、复选、取消零写、run推进、三项外部权限false、实际pending锁定清理、恢复WatchView允许及prepare/confirm/cancel拒绝。纯读1通过。TypeScript、前端和固定EXE构建通过。
- Windows实际EXE12组通过：创建preview/复选/取消零写、冻结日历/offset、首次与无变化安静、变化提醒与去重、未知结果费用门禁、明确费用/重试后完成、取消、休眠/断网/限流attempt、隐私/预算暂停、重启和备份恢复相等、恢复UI与Native只读、现金/成交/基金/FX/AI/估值不变且原研究事实保留。
- 实施期修正日历函数名称、Native响应声明、测试恢复API调用的编译接线错误。Windows首轮脚本未展开新run重新挂载的结果面板而超时；第二轮复制原证据仅改标题/时间，被原有证据dedup正确拒绝。分别补展开步骤、改用同原文根的不同合成摘录字节/SHA/定位后完整复跑通过；未放宽领域门禁、未改产品代码。失败轮次的任务/attempt保留。
- Bible53项SHA匹配，源码集合/逐文件哈希与QA固定EXE一致；git diff --check通过。Native测试4条未使用导入/不必要mut警告，构建MSVC链接提示；SQLCipher VirtualLock1453警告不等于系统内存锁定通过。context_gate仍缺全局codex_thread_token_audit.py，未改全局工具。

## 程序与材料

固定程序 `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，SHA-256 `45cb912801fb2d680d7413da5993b30920f83618159063c59c2710d749e6a91d`。

487源码清单摘要 `114d605b032869156741ed8f58b61a8b50fa7c4c3192f9b51dc389a4fa4393d5`。precommit-binding保存文件集合/逐文件与QA程序比对；提交后final-binding记录commit、clean和CURRENT_HANDOFF SHA。

`.runtime/validation/identity-watch/`：identity-test.log、contracts.log、native-test.log、pure-read.log、calendar-core.log、calendar-test.log、frontend-build.log、native-build.log、ui-first-locator.log、ui-second-dedup.log、ui.log、ui.cjs、native.ps1、result.json、build-source.json、precommit-binding.json、final-binding.json、bible.json、context-gate.log、changed.png、recovered.png。截图只证明最小功能审阅界面，不代表完整中文产品表单或锁定视觉基线。

当前合成任务 6、观察事实 50；完成审阅任务 `d76bcc1a1d0fbb03c547a6f2407e88c0`，新增合成摘录 `502634e5439217cc83485beb67ef063e`。旧研究逐值保留，估值/AI事实完全不变。现金1093 USD/799 USD/6995 HKD、成交2/1/1，基金/FX历史不变。

独立恢复目录 `C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\8ab7defa70b7fbba9630e5ae42fa092b`，未替换主库。owned EXE和身份服务已关闭，17365/9349监听0。

## 回退与限制

保留Git、备份及独立恢复目录；catalog追加后旧代码先在兼容副本验证，不覆盖已迁移主库。本轮合成状态不是操作系统真实睡眠/断网、真实市场日历或调度验收；没有真实API/AI/外部通知/生产账户/投资执行/Android证据。完整V09/V00–V10未关闭。
