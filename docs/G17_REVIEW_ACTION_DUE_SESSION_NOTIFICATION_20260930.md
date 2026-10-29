# G17 复盘行动到期的本人会话本机通知

## 串行接续

本阶段结束、context61.89%预警后，上一接续停止源码修改，显式创建唯一下一接续 `01a0f2c8-6cee-7c22-834a-afd43015ea73`，model=`gpt-6.1-sol`、thinking=`medium`。派发前回核原始主线／本聊天实际设置，创建后只读SQLite回核原始主线与新聊天均匹配两个字段。下一聊天在同checkout持续推进G17卖后到期通知及G01–G24矩阵；不是宣布G17、G21或项目完成。工作流审计无硬错误，已有软警告保留，没有全局变更。

2026-09-30；MC-00、MC-03、MC-04、MC-12/13。Journal 原复盘版本与原行动、追加式提醒处理历史拥有业务真相；本机通知仅为本人本次会话提示，不创建观察任务、执行事实或第二套行动状态。

原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`、上一接续 `01a0f284-ca0f-77d1-bcda-d490bfc91f17` 与本接续 `01a0f2a3-bfc9-7cc0-b4bb-b1543f603ad8` 开始时只读 SQLite 回核实际均为 `gpt-6.1-sol/medium`。同 checkout 保留全部 WIP，单主代理，源码仅 apply_patch。没有全局／记忆、真实资料、凭据、设备或发布变更。

## 用户结果与边界

- 现有设置“自动化与通知实际状态”增加本人另行勾选复盘行动子范围，默认关闭；须同时勾选本次会话通用 Windows 提示。无观察 jobs 仍每5秒独立轮询，同 credential／offline／正常资料库门禁，零网络、AI、写账。
- `review_due_cues` 从原 `investment_review_view` 的 root 最新版本选 planned 行动，以原 due_ms 判到期，**0 为合法目标时点**。按原 `review_alert_view` 排除确认、关闭、未到期延后；超过512版本明确失败停止通知，无迁移或新业务表。
- 初始 cycle 为原行动ID；延后到期与本人 Close→Reopen 为原处理历史ID。通知标识包含精确复盘版本、行动及 cycle，普通轮询／停止恢复不重发，旧回执保留。修订淘汰、完成、放弃、确认、关闭及未来延后撤回旧提示。
- 复盘、决定、会议及观察共享每轮最多一条新提交与32条会话上限。即使额度本轮已用，仍核复盘精确 tag/group 撤回；关闭复盘子范围不碰其他范围，已撤回回执迟到 Failed 不停其他范围。
- Windows 只接收原通用文案，不接收复盘标题、行动文本、目标日期、金额、证券或原文。Activated 须当前 owner／epoch／未撤回；前台重读原最新root、精确行动、目标时间和处理cycle后走原复盘定位入口。沿用成功才标记、最多3次前台派发，不重发OS。
- 功能审阅 `local_watch_scheduler`／`alerts` 已同步复盘能力；使用既有设置折叠区，无新增常驻按键。人工提醒处理不完成原行动。

## 分层证据

| 层 | 本轮结果 |
|---|---|
| 加密存储 | `.runtime/g17-review-notification-storage.log` 1/1：原500到期边界、周期稳定、确认抑制、延后700精确处理ID、关闭／恢复、最新完成修订淘汰、独立0到期行动及备份恢复抑制。复用真实原复盘与精确收益／研究／估值来源合同，不以模拟数组冒充持久事实。 |
| 前台 | `.runtime/g17-review-notification-ui.log` 7/7：复盘独立授权、合法0时间、最新root／精确行动／due／cycle定位正反例、完成／放弃抑制、混合业务歧义拒绝，保留决定／会议／观察相邻合同。TypeScript `.runtime/g17-review-notification-ts.log` exit0。 |
| Native内部 | `.runtime/g17-review-notification-session-final.log` 3/3：原身份／epoch／去重、有限成功派发、复盘同cycle不重试、其他业务已用额度不提交、精确撤回后的迟到失败不影响决定子范围，关闭复盘授权保留旧回执。没有真实OS点击。 |
| 普通检查及构建 | `.runtime/g17-review-notification-check.log` exit0；初版 `.runtime/g17-review-notification-build.log` 完整Debug exit0，SHA `2AE4D0F9B235BA0AD57357B95E22643DA193A0DCFD058D80FEB7EEBFD1287ADD`。功能审阅完整同步后 `.runtime/g17-review-notification-build-final.log` 完整Debug exit0，最终SHA `57550DA7B362E80BCBD3AC94923EF4C6B8D7BB106540AAC7EBBD0F38286D0B04`。固定D盘缓存，Cargo／GUI串行。 |
| 最终正常GUI | `.runtime/g17-review-notification-native-ui-complete.log` **1/1、0skip、120.662秒，stderr空**。正常组合范围／Unknown收益冻结→人工复盘原行动due=0→本人独立双勾选授权→无jobs精确系统history present→11秒无重复→原正常延后精确撤回→真实时钟到期新cycle精确等于原snooze处理ID→正常关闭撤回→本人恢复第三cycle精确等于原reopen处理ID且只有一条history present→确认撤回→11秒无新增→原行动仍planned→正常CloseMainWindow重登空授权、0回执→原确认历史和原收益冻结可定位→11秒无新增。复盘 `a1c5788c673f2217ce8b8b878f42753b`、原行动 `69945878e27247038b9b60af84229bff`、原收益冻结 `9c028f2166199c2d977aa9b249020f05`。全部测试退出，无Debug。 |

## 保留红灯与限制

首次 Native 内部测试过滤使用文件名，实际0项，保留 `.runtime/g17-review-notification-session.log`；改用实际模块 `notifications::tests`，有效2/2后补复盘子范围合同取得3/3。

首轮GUI在延后到期后等待关闭按钮可用，但脚本尚未填写必需关闭理由，108.904秒失败，保留 `g17-review-notification-native-ui.log`。第二轮移到填写后，未等待React提交按钮状态即点击，77.757秒失败，保留 `g17-review-notification-native-ui-final.log`。按 deep-debugging-workflow 回核真实表单门禁及fill只派发input的行为，添加原值与按钮ready的明确等待和控件快照；未删除精确history、2／3条、cycle等于原处理ID和重登断言。

第三轮 `g17-review-notification-native-ui-canonical.log` 在113.670秒完成正常关窗前全部通知闭环，重启时脚本误用不存在的freePort，失败保留。修正为项目原freeLocalPort，并以输入控件disabled精确等待读取结束，替代可能匹配不到“正在读取”按钮的文字判断。最终控件快照reason正确、input_disabled=false、button_disabled=false，全链通过；没有修改产品关闭门禁。

真实系统点击、混合子范围实际OS撤回、完成／放弃修订后的实际OS撤回GUI仍未验；存储、前台、内部证据不能替代这些GUI。关闭后后台、持久授权、外部刷新、正式身份／资料与发布均未放行。G17、G21及G01–G24未整体放行。

普通Release PID129372、窗口“南枫智投”仍响应，最终回核路径为固定release.exe，SHA仍为 `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA`，未关闭或覆盖。旧G10 root／DB／WebView／CDP9239保留，不使用旧PID。

## 下一主能力

继续G17卖后到期系统通知，再按G01–G24矩阵选择主要本地闭环；缺真实资料／凭据暂跳，不重复扩已绿字段。先核原 `sell_followup_view` 的 active计划、due且未报告候选与 `sell_alert_view`／`handle_sell_alert`，沿原精确候选定位入口。`anchor_active` 是原成交来源状态，原人工提醒判定并未将其作为额外到期门禁，不自行改变原业务语义。
