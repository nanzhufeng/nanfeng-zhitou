# G17 计划／决定验证到期的本人会话本机通知

## 串行接续

本阶段完成后，按阶段切换契约显式创建唯一下一接续 `01a0f2a3-bfc9-7cc0-b4bb-b1543f603ad8`，model=`gpt-6.1-sol`、thinking=`medium`；创建后只读 SQLite 回核原始主线及下一接续实际两个字段均匹配。上一接续 `01a0f284` 自派发前停止源码修改，下一聊天在同 checkout 继续复盘行动到期通知。该接续是继续 G01–G24 授权范围，不是宣布 G17 或项目完成。工作流审计无硬错误，既有软警告保留，不改全局规则／插件。

2026-09-30；MC-00、MC-03、MC-04、MC-12/13。Journal 原决定版本及追加式处理历史为业务真相；通知为临时会话提示，不创建观察任务或执行、验证、交易事实。全部 WIP 保留，单主代理，源码仅 apply_patch。

原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`、上一接续 `01a0f25d-8fb4-7bf2-92cd-f9e13e070f96` 与本接续 `01a0f284-ca0f-77d1-bcda-d490bfc91f17` 开始时已只读 SQLite 回核实际均为 `gpt-6.1-sol/medium`。

## 用户结果与负责边界

- 原设置“自动化与通知实际状态”另行本人勾选计划／决定验证到期，默认关闭，须同时授权本次会话的通用 Windows 提示。无观察 jobs 也能独立每5秒轮询；同身份 credential、offline 与正常资料库门禁保持，零网络、AI、自动写账。
- `Ledger::decision_due_cues` 读取原加密决定历史，按 root 选最新版本，仅 Plan/Decision 且正数验证日期已到期；排除确认、关闭及未到期延后。超过512版本明确失败停止，不假为空。无迁移、新业务表或第二份正式事实。
- 初始 cycle 为原决定ID，延后到期与本人 Close→Reopen 用原处理历史ID。同周期普通轮询、停止恢复不重发；旧成功／失败／未知回执保留，不靠删历史绕过32条会话上限。
- 决定、会议、观察共每轮至多一条新提交、32条共享上限。决定撤回核对在本轮提交额度判断之前；会议和决定子范围各自按精确 tag/group 撤回。已撤回回执先屏蔽迟到导航回调；其迟到 Failed 不得停掉其他范围，内部合同已补验。
- 系统只收到通用文案；决定标题、理由、日期、金额、证券和业务正文留在本人资料库。真实 Activated 仍须当前 owner/epoch/未撤回；前台重新读原最新 root 版本、精确到期日和最新处理 cycle，才走既有原决定定位入口。沿用成功才标记、最多3次前台派发、绝不重发 OS 提示的规则。
- 功能审阅 `local_watch_scheduler`／`alerts` 已同步新子范围及建议，未新增常驻按键。提醒中心原人工处理不等于执行或验证，原已确认项目仍可打开查看。

## 分层证据

| 层 | 当前结果与定位 |
|---|---|
| 存储 | `.runtime/g17-decision-due-storage-valid.log` 1/1：真实决定修订淘汰、独立500验证时点、普通周期稳定、真实处理历史延后边界／恢复cycle／确认抑制／关库重开保持关闭。复用完整原决定执行与复盘存储合同；没有拿模拟数组当持久化证据。 |
| 前台 | `.runtime/g17-decision-notification-ui-final.log` 5/5：本人另行双勾选、会议／决定混合回执、模糊双业务拒绝、外身份／畸形／失败、丢停止回包只读核对；原决定最新root／精确日期／cycle定位正反例。这是前台合同，未称OS点击。TypeScript及普通check通过，见 `g17-decision-notification-ts-final.log`／`g17-decision-notification-check.log`。 |
| Native内部 | `.runtime/g17-decision-notification-session.log` 1/1：身份、epoch、去重、旧失败不污染新授权；本epoch已撤回子范围迟到Failed不撤销其他范围。没有真实Toast的内部测试，不能据此宣称混合范围的系统撤回GUI已验。 |
| 完整构建 | `.runtime/g17-decision-notification-debug-build-callback.log` exit0；普通完整Debug含迟到失败屏障，SHA `9810FE079C09870776B6DBA8278E603F55CE082A9AF5001DAF836FF17A16EE45`。固定 `D:/CodexBuildCache/nanfeng-zhitou-target`，Cargo与GUI串行。 |
| 正常GUI初验 | `.runtime/g17-decision-notification-native-ui-final.log` 1/1、0skip、150.508秒、stderr空：正常正式估值引用→人工计划保存→本人授权→无jobs精确history present→11秒无重复→正常延后撤回→真实时钟到期新cycle→关闭撤回→本人恢复第三cycle→确认撤回→11秒无新增→正常CloseMainWindow重登空通知授权/回执→原已确认历史与精确估值引用可见→11秒无新增。此版早于迟到失败屏障。 |
| 最终GUI及精确cycle证明 | `.runtime/g17-decision-notification-native-ui-canonical.log` **1/1、0skip、115.172秒、stderr空**：最终SHA重走完整正常链；当前系统history存在的新周期分别等于原decision_alert_view的snooze/reopen处理ID，旧周期history absent，第三周期只存在一条。决定 `2cf8213949fb4296d4c2034420460a4f`，初始／延后／恢复cycle为原决定ID／`8424f1775516bd7c921d4974fd170336`／`b952ec496dc1aa758a834b6a98fefc1b`。所有自动测试退出，无Debug运行。 |

## 保留红灯、限制与下一步

首轮前台发现决定回执仍展示为任务，已修正并复验。首轮存储命令的PowerShell参数透传 `--nocapture` 错误保留；有效过滤实际跑1项。首轮GUI `g17-decision-notification-native-ui.log` 在52.404秒进入延后新周期后，误把按BTreeMap ID排序的第二项当新提交；保留失败日志，改按history present与精确决定ID选新周期，保留2/3条、原周期不等、新处理ID相等及旧周期撤回断言。抽取正常表单时曾选到更早机会分支，node语法检查发现并在构建／GUI前移除；没有降低业务断言补绿。

真实OS点击未执行；新前台导航仅合同。混合业务实际同轮撤回、关闭一个子范围的具体OS分支，本轮仅源码／内部／前台证据，不能冒称全部正常GUI覆盖。正式身份、真实业务资料、关闭后后台、持久授权、外部刷新与正式发布均未放行。普通Release PID129372／SHA `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 保护，旧G10库／WebView／CDP9239保留，自动测试之外未动真实库、设备、凭据或全局／记忆。

下一主能力：G17复盘行动到期通知，先核 `investment_review_view` 最新root版本、planned行动及原 `review_alert_view`／`handle_review_alert` 和原复盘定位入口。复盘原due允许0，不能复制决定“正数验证日”门禁漏掉合法行动。继续一个有界主闭环，再推进卖后等剩余业务；缺真实资料／凭据暂跳。G17、G21及G01–G24均未整体放行。
