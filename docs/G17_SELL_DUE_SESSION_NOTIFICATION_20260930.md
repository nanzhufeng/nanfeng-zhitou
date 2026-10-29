# G17 卖后到期会话通知：实现与限定原生验收

## 2026-09-30 最新接续 01a0f2e7

只读 SQLite 回核原主线01a08ba0、本接续与上一01a0f2c8均为gpt-6.1-sol/medium。原Debug SHA63B1DF64未变。每5秒读取回执版本已正常通过 `.runtime/g17-sell-notification-native-ui-throttled.log`：1/1、0skip、115.756秒，stderr空。无jobs本人双勾授权、三个原处理cycle/系统history/精确撤回、确认后11秒无新增均通过；正常关闭触发普通未保存日志草稿对话框，明确选择“丢弃草稿并退出”，无未知保存回执。

正常重开并重新登录同合成身份，jobs={}、enabled=false、sell_due=false、deliveries=[]；原确认历史仍在，沿原候选打开精确原计划与候选，11秒仍无回执。计划d285564c593225647b02aeebd1446e73、候选53bf83e1849be18fad64e4861b0c984a；三个cycle集合为原候选ID与两条原snooze/reopen处理ID。测试finally退出，无Debug遗留；普通Release129372继续保护。旧失败日志保留。

这只补齐卖后通知限定合成正常GUI链。真实OS点击、混合scope OS撤回、报告完成/计划取消修订OS撤回以及关闭后后台/持久授权/外部刷新仍未验，G17/G21/G01–G24未整体放行。下一转G04日志保存清空/跨页/退出/复读，不重跑这条已绿链。以下段落为上一接续历史。

## 串行接续

本聊天停止源码修改后，显式创建唯一下一接续01a0f2e7-4085-7a70-a97c-2953003a43da，model=gpt-6.1-sol、thinking=medium；派发前回核原主线和本聊天，创建后只读SQLite回核主线与下一接续均gpt-6.1-sol/medium。下一先完成尚未通过的卖后正常GUI，再推进矩阵；不是宣布G17完成。

2026-09-30，本接续01a0f2c8。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、上一01a0f2a3与本聊天只读SQLite回核均gpt-6.1-sol/medium。MC-00/03/04/12/13，单主代理，同checkout全部WIP保留，源码仅apply_patch。

## 已实现

本人另行勾选sell_due（默认false）及本次会话通用Windows通知，可无watch jobs独立5秒轮询。sell_due_cues只读原sell_followup_view有效计划、due且report_id null候选和原sell_alert_view。anchor_active仍仅为成交关联状态，不新增到期门禁。初始cycle为原候选ID，延后到期与Close→Reopen为原处理ID。按plan/candidate/cycle去重、精确撤回、共享每轮一条及32条上限；同周期停止恢复不重试，旧回执保留，撤回后迟到Failed不影响其他子范围。原身份/offline/正常库门禁、通用OS内容、零网络/AI/写账。前台点击先重核原计划、精确候选、月份、due和处理cycle，沿原候选定位入口。功能审阅local_watch_scheduler/alerts已同步，无新增常驻按键。

正常卖后接续暴露两个纯读仍走Ledger单写门禁，前一操作核对中会直接丢弃读取。将typed_decision_view/sell_followup_view接入现有backgroundReadActions；保留精确来源重核及正式写门禁。修复后GUI进入卖后计划并保存、通知链正常运行。

## 证据与红灯

- 存储 `.runtime/g17-sell-notification-storage-final.log` 1/1：原自然月候选、到期边界、关闭/恢复/延后原处理cycle、确认、报告排除、修订淘汰/取消及备份恢复。首次PowerShell传参丢失双横线，Cargo未执行测试，保留storage.log；改为数组参数后有效1/1。
- 前台 `.runtime/g17-sell-notification-ui.log` 9/9，邻项 `.runtime/g17-sell-notification-adjacent-ui.log` 2/2，TS exit0。精确计划/候选/due/月数/报告/处理周期正反例，anchor_active=false仍允许原提醒定位，独立授权与混合歧义拒绝。
- Native内部 `.runtime/g17-sell-notification-session.log` 4/4：卖后同周期、当轮额度及已撤回迟到失败，原复盘/其他内部合同。
- 完整Debug `.runtime/g17-sell-notification-build-final.log` exit0，SHA `63B1DF64BCF7E44A6494FDCECE0433B765703857A7D9878179917F3898E81935`；固定D盘缓存。新模块 `apps/identity-service/test/sell-notification-native-probe.mjs`。
- GUI首轮native-ui.log 36.918秒与diagnostic.log均在原卖后seed接续被空读取拒绝；修复纯读路由后native-ui-final.log 109.446秒完成系统history present、11秒不重复、原正常延后精确撤回、真实时钟到期第二cycle等于snooze处理ID、正常关闭撤回/恢复第三cycle等于reopen处理ID、确认撤回、11秒不新增且原候选仍due/report null；最后CloseMainWindow未退出，**重登未验**。
- 原退出保护可能仍有表单草稿：下一轮脚本已读取退出对话框，仅在无未知保存回执时走原“丢弃草稿并退出”；未知回执仍断言失败，不能绕过。此路径尚未验证。
- native-ui-complete.log 76.893秒遇原身份服务“尝试过于频繁，请一分钟后再试”，解锁失效，未完成。脚本原每秒读取回执；已改为每5秒（与原生tick一致）减少读取，**修改后尚未重跑**。不取消限流、不扩大测试内存、不以失败中途链路声称完整GUI通过。

真实OS点击、混合子范围实际OS撤回、报告/取消/修订后的实际OS撤回未验。关闭后后台、持久授权、外部刷新、正式资料凭据与发布未放行。G17/G21/G01–G24未整体放行。

## 下一安全动作

先以最终Debug重跑正常卖后限定GUI，5秒读取版本，stdout/stderr另名保留；核原正常退出草稿对话框，未知保存回执须在原表单重读核对后再关窗，普通未保存合成草稿可本人正常丢弃。必须完成重登空授权/0回执、原确认历史/原候选定位与11秒无通知。不重跑已绿存储/前台/构建，除非代码变化。成功形成主要闭环后转G04决定/复盘/会议/卖后正常草稿保存/退出生命周期，缺真实资料凭据暂跳，不无限扩OS点击。

环境：NANFENG_NATIVE_EXE固定D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe；NANFENG_NATIVE_FOUNDATION_PROBE_BUILD=1；NANFENG_NATIVE_G17_SELL_NOTIFICATION_PROBE=1。node --max-old-space-size=2048 --test --test-concurrency=1 --test-name-pattern='native sell due notifications' apps/identity-service/test/native-identity-ui.test.mjs。TEMP/TMP固定D:/CodexBuildCache/nanfeng-zhitou-tmp，finally恢复专项env。Cargo仅scripts/cargo.ps1，App仅scripts/app.ps1 -Mode build -FoundationProbe，Cargo staging/GUI串行，临时RUST_MIN_STACK8388608 finally恢复。

普通Release PID129372窗口南枫智投响应，SHA仍4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA；不关闭/覆盖。HEAD53fa319/codex/v00-foundation，至少663项WIP保留。测试finally清退出，旧G10 root/DB/WebView/CDP9239保留，不用旧PID。context67.87%WARN，停止本聊天源码修改后串行接续；workflow audit HARD_ERRORS none，既有软警告保留，无全局/记忆变更。
