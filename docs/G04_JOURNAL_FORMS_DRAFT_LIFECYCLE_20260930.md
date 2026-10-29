# G04 决定、复盘、会议、卖后公共草稿生命周期

2026-09-30 限定阶段收据。MC-03/MC-12/13，领域负责人 Journal。继续同 checkout 全部 WIP；G04/G11/G01–G24 均未整体放行。

## 已完成范围

四类主要表单通过 JournalDraftContext 按挂载实例登记 dirty；ResearchPanel 汇总到既有 Ledger 关闭、注销和锁定门禁。WorkspacePanel 隐藏后继续保留输入，身份/资料库卸载时撤销登记。不写明文草稿。未编辑默认表单和未接受的卖出 seed 不报 dirty，明确接受引用后形成草稿。

研究证券/分支替换前同时检查日志 dirty；取消保留输入，明确替换只改变研究表单，日志继续保留各自的原范围。会议连续流程的未保存复盘退出先提示，取消继续编辑，明确丢弃才退出；已保存的收益与复盘保留。

决定、复盘、会议和卖后确认后均再走正常历史读取。精确字段、来源与对应记录核对后才清表单；保存失败/回包不确定保留并禁重提，提供先核对入口。同 ID/原令牌内容不符保持锁定；未见同 ID/原令牌后保留草稿供重新预览。无 ID 的丢回包恢复要求唯一精确字段匹配，多个匹配仍锁定。

保存决定只清决定输入；保存复盘只清复盘输入；会议计划/取消/归档、卖后计划/取消/报告分别只清对应编辑对象，保留其他未提交表单。设置功能审阅已同步本轮范围和未完成门槛。

源码：JournalDraftState.tsx、journalSaveReceipt.ts、ResearchPanel.tsx、TypedDecisionPanel.tsx、InvestmentReviewPanel.tsx、MeetingCalendarPanel.tsx、MeetingWorkflow.tsx、SellFollowupPanel.tsx、featureReviewCatalog.ts。

## 前台与构建

- JournalDraftLifecycle.interaction.mjs 1/1：四类默认干净、独立 dirty、跨页保留、研究替换取消、其他表单继续 dirty、身份卸载撤销。
- JournalSaveReceipt.interaction.mjs 2/2：决定正常读取同 ID 错字段仍保留锁定，精确读取才清；卖后已提交丢回包保留，读取核对后不再写。
- InvestmentReviewSaveReceipt.interaction.mjs 2/2：缺/错回执不报成功、丢回包恢复。旧夹具只在 finish 回包放正确记录，独立 history 仍空导致初次 1/2；补正确正常 history 后通过，原拒绝断言保留。
- MeetingSaveRecovery.interaction.mjs 1/1；MeetingReturnLookup.interaction.mjs 1/1，后者新增流程退出的保留/丢弃验证。
- ResearchDraftLifecycle、TypedDecisionTarget、SellFollowupDecisionHandoff 各 1/1。八组最终共 10/10，日志 `.runtime/g04-journal-final-*.log`。
- InvestmentWorkspace.interaction.mjs 按 draft/close/logout/lock/草稿/关闭/注销/锁定筛选 21/21；未再跑上一轮完整 96 项与全部长测。日志 `g04-journal-workspace-targeted.log`。
- TypeScript exit0。完整 `scripts/app.ps1 -Mode build -FoundationProbe` exit0，日志 `g04-journal-debug-build.log`。固定 D 缓存；构建前 C/D 约106/489 GiB可用，临时 Node2048MiB 与 RUST_MIN_STACK8388608 finally恢复。

新测试初次取错复盘按钮文案、取到卖后嵌套公司行为 textarea 的日志均保留；修为精确正常标签，未改业务来迎合错误夹具。构建后正常 UI 第一次复盘 snapshot 早于独立读取完成，`g04-journal-review-saved.json` 输入尚未清；后续 `g04-journal-review-saved-final.json` 成功且只清本表单，前者不作为最终保存证据。

## 正常合成原生链

复用原 G10 隔离根、合成身份、原账户/证券/现金/范围/收益冻结。只有正常 DOM 输入、展开、审阅和确认；没有调用内部函数写库，也没有新增金融成交、账户、证券、现金、范围、冻结或外部资料。

| 记录 | 正常操作与复读 |
| --- | --- |
| 决定 `d6f3bbaa55603aa4db01e8709ace132e` | G04合成人工决定20260930，持有动作，既有账户 c4db43fc62873bb6144402104644634a、证券 eda4e80712e7b15b31f24bdbae039e47、上市线 c21a6e8dead7b79ba52bcf15118dcb67/v1。跨页保留，正常关闭弹提示继续编辑；正常保存独立读取后清空。重开同 ID 可见正文/日期/量值/来源内容完全相同；已正常展开财务快照 JSON 非空。 |
| 复盘 `36b453b7d4e46f7b98de369ac8efe9ed` | G04合成人工复盘20260930，引用原收益冻结 9f6b643159e3a13cd7fd540c14acc8ab，七组正文与一个行动。保存后复盘标题空，会议与卖后输入仍在；重开同 ID、完整可见正文/行动/原来源 ID 相同。 |
| 会议计划 `08dcd7e1ac3cd4f1a3209bf057864d0b` | G04合成月度会议20260930，原范围97eca918e1045c50ee315fa01227439c、USD、自然月、2026-09起、UTC0。保存精确令牌内容读回后清空计划输入；重开正常选择同 ID，计划/范围/时差/理由可见内容相同。 |
| 卖后未提交输入 | 跟踪原卖出理由填写合成文字，跨页保留、注销提示、锁定提示，继续编辑保持；最后明确丢弃锁定，四类私人表单 DOM 数为0，重开输入空。未保存卖后计划或报告。 |

三个可见记录复读文本分别 33461/1331/273 字符。决定的完整财务快照 JSON 同样一致。复盘与会议未声称存在完整冻结对象 JSON；本轮核验的是正常入口实际可见内容，应用精确提交核对由前台行为及正常保存回执共同支持，不等于原数据库字节审计。

独立校验 `.runtime/g04-journal-persistence-check.mjs` 全部通过，结果 `g04-journal-persistence-check.json`。关窗前/重开记录 `g04-journal-{before,reopened}-{decision,review,meeting}.json`；跨页、关闭、注销、锁定、卸载与重开空输入等为 `g04-journal-*.json`。读取驱动 `g04-journal-record-ui.mjs`；正常入口驱动仍为 `g04-native-ui.mjs`。

## 缺来源的明确边界

当前库原来没有类型化决定；本轮只加持有决定，没有有效 sell/reduce 决定及其明确关联卖出成交。卖后保存所需来源缺失，不能通过新造金融成交补齐，故原生卖后保存/关窗复读仍待验，前台合成丢回包合同不替代它。

既有收益/复盘对应9月1日至20日，不能充当9月完整自然月会议复盘。会议计划正常保存/重登已验，会议归档、修订/取消的正常原生链仍待匹配期间来源。未新增收益冻结或重写原 G10冻结。

原生未注入丢回包、跨身份与真实业务未验；无截图，不宣称视觉QA。估值/机会、基金、证券/负债/行情/FX/组合等业务草稿仍须按原 G04清单核齐。

## 当前现场与下一主线

最终 Debug SHA `98DB5B0E4699722194C5D474C92070C5D124F604FDD02F9043F9E7F97D6F2FE5`，PID31400/窗口“南枫智投”响应，已恢复首页前台最大化；身份服务138064为其子进程，端口17379，CDP9239。进程收据 `.runtime/g04-current-process.json`、`g10-xirr-process.json`、`g04-journal-final-process-check.json`。

普通 Release129372仍响应，SHA `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 再验未变。所有 WIP/原隔离资料根/WebView/既有合成记录保留，无 worktree/reset/clean/发布/设备操作。

下一 G04 估值/机会公共草稿主增量：先核实际 dirty、预览/结果不确定、范围替换与正常来源入口；复用公共边界，不能重复生成本轮日志记录或把 G04 整体放行。缺真实资料/凭据暂跳，继续 G01–G24总控，不扩 G16。执行必要原生验收可正常关闭精确隔离 Debug并核子服务退出，使用固定D缓存，结束恢复首页前台；普通 Release始终保护。
