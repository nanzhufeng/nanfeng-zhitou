# G04 基金正常保存与决定／成交关联已知 ID 保护

阶段接续：按用户阶段切换契约，本聊天停止源码后创建 `01a0f346-9d00-7940-a3f4-60bf23a48b87`，标题“南枫智投 G11 原报告文件主链接续”，同 checkout 串行继续。创建显式 gpt-6.1-sol / medium，创建后只读 SQLite 回核与原主线一致。context_gate 56.87% OK，切换原因是 G04→G11 主能力阶段变化，不是总任务完成。最终 WIP 674 项；工作流审计 hard_errors=[]。

2026-10-01；MC-00/03/04/12/13。同 checkout、单主代理，无 worktree/reset/clean，原 673 项 WIP 保留。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`、上一接续 `01a0f30b-0210-73d2-b768-23f8d346eb9c` 与本聊天 `01a0f32f-9e68-7be3-a079-ccbfa0543290` 的只读 SQLite 回核均为 gpt-6.1-sol / medium。

## 基金保存正常主链

沿用正常基金配置、本人手工抄录、独立确认 JSON、结算 JSON 和已有现金事件关联入口，使用隔离合成资料。订单与 FundUnit 确认不是规范证券成交，不将基金确认转为证券成交、自动下单或真实平台接通。真实五平台格式、账户与凭据仍待资料。

真实红灯：独立确认归档已经正常精确核实、React 文件状态已清，但实际浏览器文件控件仍持有文件，`files.length = 1`。结算控件有同样写法。修复在文件状态为 null 时通过输入 ref 同步清空真实控件；状态仍保留文件的未核实写入不清空。不改归档、订单、结算、现金领域规则。

- 前台 FundDraftLifecycle / FundSettlementRecovery 共 10/10，stderr0；日志 `.runtime/g04-fund-file-control-interaction.log`。TS exit0。
- 完整 `scripts/app.ps1 -Mode build -FoundationProbe` exit0，日志 `.runtime/g04-fund-file-control-debug-build.log`。正常 GUI 实际 Debug SHA `CC8F01A1A3913C1FA387BE0A2DCD0369F4228B7181A23A3AC7B42332CFB1F304`。
- 新专项 `NANFENG_NATIVE_G04_FUND_SAVE_PROBE`：正常 GUI 1/1、0skip、17.435 秒、stderr0；日志 `.runtime/g04-fund-save-native.log` / `.stderr.log`。配置理由、申请数值／理由／身份选择、确认及结算文件控件与现金关联输入正常清空。已选保存账户的持久名称保留。
- 正常保存后直接关窗，不选择丢弃草稿；同隔离身份重登后正常展开→读取基金候选并等待原 ID→读取结算并等待原 ID。订单、独立确认原文、结算回执的三份可见文本分别 827/428/661 字符，逐字一致。不是数据库原字节或全部源字段原生比对。
- 身份来源 `fcb494aa3009968dafa8de17d72f8f2a`；候选 `758dfe5c7757e99916140bcb5cad0e92`；确认原文 `792b96048cd6f13d39c90c50ff3c0a4c`；结算回执 `836a8b2afe05a9d1415303e47469ef5b`；现金事件 `f617514b99227cd0ab6c2549f5c5a1ca`。独立订单指纹与确认原文 SHA 见日志，均绑定原事实。

失败日志保留：`g04-fund-save-native-fixture-red.log` 是测试误要求已选账户名清空；`g04-fund-save-native-historical-message-red.log` 是旧文案等待，实际原文已确认；`g04-fund-file-control-native-red.log` 是产品文件控件红灯；`g04-fund-save-native-reopen-read-red.log` 是重登后未展开、未串行等原候选的读取夹具。仅修正常入口与 ready，逐字断言未放宽。

## 决定与规范成交关联 known ID

两个前台定向红灯分别复现：保存已经返回 ID、正常历史暂缺该 ID，显式核对却解除 pending 并可重新预览。已知已保存不能降为未写入。

最小修复只改 TypedDecisionPanel 的两处恢复门禁：已获 ID 未精确核实继续锁定；精确来源、原 preview/draft 和当前身份历史核对不变；未获 ID 且完整可信历史确实无本次写入的重新审阅路径保留。无新增按钮，设置功能审阅同步。

红灯见 `.runtime/g04-execution-known-id-red.log`、`.runtime/g04-decision-known-id-red.log`；最终 JournalExecutionDraft + JournalSaveReceipt 共 7/7、stderr0、TS exit0，见 `.runtime/g04-decision-execution-known-id-final.log`。最后完整 Debug 构建 exit0，日志 `.runtime/g04-decision-execution-known-id-debug-build.log`，SHA `014D70E948B9FE1285C18248A2AF2C9FE8EF167492EFF82CA5141A57D32ECD78`。该新增故障恢复没有额外原生注错证据；上述基金正常 GUI 属于前一个 CC8F 构建，不冒充在最后 SHA 重跑。

## 保护与下一主能力

测试均已退出；受保护普通 Release PID129372 仍响应，SHA `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 未变。Node 2048、串行；专项环境与构建临时参数 finally 恢复，固定 D 缓存。没有真实金融数据、凭据、主设备或发布操作。

G10 的简单证券现金链已由较新 `G10_BOUNDED_ENDPOINT_XIRR_VALIDATION_20260930.md` 证明，不能因旧源码收据重复整链。下一选择矩阵真正缺失主能力：G11 本地 PDF/Office 原报告归档与可追溯文本读取，先核现有格式实现及既有来源合同；若缺真实原件，用明确合成原件验证正常链，不声称真实资料覆盖。基金决定执行关联、基金期初／重叠／范围保存的剩余分支仍列待验，不将其混称本次正常链通过。G04/G09/G11/G12/G17/G21 与 G01–G24 均未整体放行。
