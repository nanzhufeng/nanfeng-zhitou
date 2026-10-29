# G04 规范成交关联与卖后草稿生命周期

## 串行接续

context70.35%HANDOFF及本阶段结束，本聊天01a0f2e7停止源码修改；唯一下一接续01a0f30b-0210-73d2-b768-23f8d346eb9c在同checkout创建，显式model=gpt-6.1-sol/thinking=medium。派发前回核原主线与本聊天，创建后只读SQLite再次回核原主线及下一接续实际均gpt-6.1-sol/medium。下一继续剩余本地主能力与矩阵；本轮绿灯不是总项目完成。最终workflow audit HARD_ERRORS none，既有软警告保留；全局记忆与规则未改。

2026-09-30，接续01a0f2e7，MC-00/03/04/12/13；Journal负责日志与执行关联元数据，金融成交由原Ledger负责。本轮同checkout保留全部WIP、单主代理、源码仅apply_patch；原主线和本接续只读SQLite均gpt-6.1-sol/medium。

## 已确认问题与修复

正常执行关联publish只清linkFor/choices/selected，linkReason/purchaseTranche仍参与公共dirty；已保存关联仍被报作未保存日志草稿。`g04-execution-draft-red.log`在正常表单保存后断言dirty=false失败，确认原因后修复，不通过忽略退出保护绕过。

规范成交关联保存现在独立读取当前身份typed_decision_view，核对原保存ID、原preview令牌/草稿/全部来源及系统时间；同事实精确读回才清理由、批次、选择和该关联面板，其他决定输入保持。不改变原成交、决定版本或关联写入语义。

回包丢失、历史缺失或同ID内容不符时保持本次输入与公共uncertain，禁止编辑/重复提交/替换来源；按需“核对成交关联保存状态”读取原历史。已知ID只按该ID核对，无ID只允许唯一原预览精确匹配；同ID错误或多个匹配仍锁定。确认原历史未见该关联后保留输入供重新审阅，不自动重提。撤回关联同样使用原预览与历史核对。设置功能审阅workspace_exit_guard同步实际能力；无新增常驻按键。

## 验证

- `g04-execution-draft-final2.log` 3/3：正常保存、同ID错误历史、提交后丢回包；另一份决定草稿保留，独立重读后才清，核对不二次写。中途扩展测试在预览后编辑另一决定会正常取消原预览，旧final.log失败保留；改为预览前编辑，无产品改动迎合测试。
- `g04-journal-execution-targeted.log` 8/8：上述三项及Journal原保存/草稿生命周期、决定精确定位、卖后成交交接。
- TypeScript `g04-journal-execution-ts-final.log` exit0；首次根目录不存在的typescript路径未执行检查，原ts.stderr.log保留，改用桌面工作区既有依赖。
- 完整Debug `g04-journal-execution-debug-build.log`/stderr exit0，固定D盘缓存；SHA `583AF31C083A83CEC7A2CFC1D5F6FF3868CAD285B87D8F2565697EA0D624C1FC`。既有链接器警告保留；构建前C/D约102/477GiB可用。

正常GUI专项模块`apps/identity-service/test/journal-sell-draft-native-probe.mjs`，原生测试开关NANFENG_NATIVE_G04_JOURNAL_SELL_DRAFT_PROBE=1。复用原正常合成身份/账本/决定→执行→复盘→卖后计划夹具，不写真实数据，不调用内部写库；测试Node2048MiB、串行，finally恢复环境并清退出测试进程。

首轮native.log 26.620秒在尚未读取会议日历时填写不存在的会议输入而失败；补正常读取入口，不改产品。第二轮native-final.log 27.650秒完成各已保存表单清空，但正常跨页后关闭暴露“汇率与组合草稿结果尚未核实”；未知保存门禁断言拒绝退出，失败保留。

精确定位CurrencySummaryPanel自动只读effect：跨页取消设置active=false，迟到读取提前返回，finally仅active时撤销busy；持久挂载的隐藏面板因此留下busy=true，公共登记把它当作未知写入。`g04-summary-read-cancel-red.log`延迟读取→跨页→迟到回包复现。修复仅把autoReading与原手动busy分离，并在自动effect cleanup撤销autoReading；自动纯读不登记未知写入。手动写入及pendingFx原命令核对保持，未放宽退出门禁。`g04-summary-read-cancel-final.log` 9/9，含原FX归档错哈希/错理由/确认未归档输入保留、证券/负债/行情原回执合同。TS-final2 exit0，最终构建与正常GUI仍在接续验证。

## 最终卖后正常原生证据

最终Debug `g04-journal-execution-debug-build-final.log` exit0、SHA `B2DB2E2A7DBC18743B520AEABD9C627DCE919DC48BEB4714DE97E22E0A4E523A`。`g04-journal-sell-draft-native-complete2.log` 1/1、0skip、41.089秒，stderr空。决定7b1f80568ee6aa3997b0339daaab9588、复盘164a3a568badee41f41605728abceb16、卖后计划8fcb2add29205c2a58f24cfe8be2496b。正常保存并精确重读后各输入清空，另一份未提交会议名称保持；跨页后输入仍在，普通关闭→继续编辑保留；本人清空该会议草稿后没有假退出提醒，正常关闭并重新登录。

通过原正常读取入口复读三份精确记录，可见内容14173/12588/1752字符全部一致，包括原成交关联、原收益来源及卖后四个月候选；重登四类输入空。不是原数据库字节审计、真实业务或视觉QA。第三轮complete.log 40.205秒已正常退出重登，但读取按钮尚未ready而失败；仅补正常控件就绪等待和会议原入口读取，未改产品或删除复读断言，日志保留。

## 匹配自然月会议正常原生证据

同最终Debug新增限定开关NANFENG_NATIVE_G04_JOURNAL_MEETING_DRAFT_PROBE=1；此专项不启用原会议丢回包故障，保留原故障专项分支及断言。`g04-journal-meeting-draft-native-final.log` 1/1、0skip、33.088秒，stderr空。正常原会议计划b72ede31e5c7d978b91f743c74fd14e8→本期收益463e2947884e3838e723e40d1c3a5a5e→本人复盘f794feed540f4ff12a40bc1724fa0db0→归档31f9f2f6966cf5d0b9331bff5f3a1f40；自然月边界由原会议连续流程带入并核对。计划名称/固定时差及归档草稿清空，正常关窗重登后原归档1772字符完全一致，原收益/复盘ID与明确“Missing August source-backed prices and cash history”保留。来源质量仍不完整，不把合成冻结当作已获完整行情/历史。

首轮meeting-native.log 34.214秒误走通用跨币重登分支，未进入会议；将新专项显式接入既有研究/估值/日志正常链后通过，旧失败保留。没有为验收改变金融时钟、伪造真实来源或放宽退出保护。

会议取消修订、卖后报告保存/修订、基金成交关联等其他表单与真实资料仍未整体核齐，G04/G12/G01–G24不放行。下一按矩阵选择剩余本地主能力，优先原来源可支持的会议取消/修订及卖后报告完整主闭环；缺真实资料凭据暂跳，不重复本轮已绿链。受保护普通Release129372/SHA4F78184B不关闭、不覆盖；旧G10隔离根保留。
