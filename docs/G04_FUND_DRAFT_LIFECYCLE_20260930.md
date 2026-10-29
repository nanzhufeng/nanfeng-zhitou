# G04 基金与组合范围公共草稿：前台工程收据

**2026-09-30最新：完整Debug及隔离原生阶段已完成，G04/G01–G24仍未整体放行。** 构建exit0见`.runtime/g04-fund-debug-build.log`。原生回执`.runtime/g04-fund-native-receipt.json`基于实际DOM及精确进程退出工具输出，记录SHA `1FFF193B3CC71E48CCC6DF9FA6461DD1765EDDBB7AEB52507C377516A19D80EC`、测试PID147776、重开156568和最终57072；不冒充独立重放日志。配置/订单理由/重叠输入跨页保留，平台及重叠来源取消/明确丢弃、关闭/注销/锁定提示、明确丢弃退出、空表单正常关窗重开通过。退出身份子148400和124420均精确核实消失。最终57072及身份子107944复用原资料根，在线会话与首页正常读取；标题响应/最大化/置前true见`.runtime/g04-fund-native-window.json`。首次SetForegroundWindow未置前，随后临时AttachThreadInput在finally解除后核true，不隐藏初始失败。

基金订单身份来源正常读取仅一个空项，没有新建金融记录；保存→关窗同ID内容精确复读待来源。普通Release129372及SHA4F78184B再验保护；无截图不宣称视觉QA。下文“未构建/未原生”是本次接续前历史状态。前台已绿合同未重跑。下一主要增量为证券/负债/行情FX等其他表单公共草稿，继续完整清单，禁止以此阶段结束任务。工作流审计exit0/HARD_ERRORS none，动态文档快照`.runtime/g04-fund-native-handoff-baseline`；context_gate30.29% OK，此次交接由主要阶段切换触发。

2026-09-30。对应 MC-00/03/04/12/13，领域仍由基金、账本和组合范围既有用例拥有。本轮在原 checkout 保留全部 WIP，仅补既有表单的公共草稿、精确核对与离开联动，不新增入口、账户或金融来源。

**当前结论：前台定向合同与 TS 通过；本轮完整 Debug 尚未构建，本轮原生验收尚未开始。G04/G13/G11/G01–G24 未整体放行。上下文门禁 71.97% HANDOFF，按用户阈值先交接，下一聊天接续构建和原生验收，不能以本收据结束总任务。**

## 已实现的边界

- Ledger 复用 JournalDraftContext 汇总基金 dirty/uncertain，随挂载登记与卸载撤销；开户配置、手工抄录、期初成本、订单、结算、披露/直接持仓重叠和组合范围输入纳入公共离开边界。默认时间使用首次 ref 基线。开户选中既有配置、读取默认启用状态不单独作为编辑意图；实际配置改动、授权、原始文件和预览计入。
- 平台/账户及期初/订单身份来源替换按需确认，取消保留，明确丢弃只处理该表单；结算来源替换保护当前结算输入；重叠输入作用域替换保护来源事实草稿。没有新增常驻按键。
- 开户配置、份额原文归档及声明确认在正常 fund_view 重读后核对。配置须为本次提交后出现的 profile，平台/账户/别名/启用状态/理由一致；归档须唯一且 profile、文件名和原文数组一致；声明须精确文件和确认收据一致。丢回包保留输入并锁重提，正常核对缺本次写入才允许重新审阅。正常配置成功只清配置，独立抄录保留；抄录原文归档核实后才清抄录。
- 订单和期初候选/确认按原预览 ID、唯一性及完整公开内容核对。订单发布先正常 fund_orders_view 再清对应输入；同 ID 错内容仍锁定，不出现“放弃旧确认”解锁路径。确认原文和终止原文归档也正常重读核对原文；丢回包保留待核对提交。期初候选保存后保留成本依据供第二次确认，最终确认正常重读成功才清期初输入。
- 结算保存正常 fund_settlement_view 核对原令牌及完整 preview；丢回包保留输入，错内容或非唯一继续锁定，精确成功只清结算表单。结算原文归档独立核对原文，成功不清无关结算理由。
- 重叠事实/报告正常 fund_overlap_view 核对完整事实或报告；结果不确定时冻结输入、保留预览禁重提。精确成功只清对应来源事实或报告选择，另一表单保留。组合范围使用真实请求 summary_scope_view（summary_scope_inventory 是响应字段），正常读核对原 ID、名称、现金数组、完整基金组数组与理由后才清；未确定时基金复选框同样禁改。
- InvestmentWorkspace 的基金不确定提示及返回核对指向基金中心，估值/机会不确定提示指向估值；保留明确注销和退出选择。Ledger 锁定时基金未确定先要求核对。设置“功能审阅”基金条目已同步本次边界与待验范围。

## 已验证

| 证据 | 结果 | 实际日志 |
|---|---|---|
| 基金草稿、订单、范围、重叠、期初、配置隔离 DOM 交互 | 6/6 | `.runtime/g04-fund-FundDraftLifecycle.interaction.mjs.log` |
| 结算回包丢失/错内容及归档保留另一表单、分笔/合并展示 | 4/4 | `.runtime/g04-fund-FundSettlementRecovery.interaction.mjs.log` |
| 工作区定向退出联动，含新增基金不确定→设置注销→返回基金和正常关闭保护 | 8/8 | `.runtime/g04-fund-workspace-tests.log` |
| FundPanel/Order/Settlement/Overlap/PortfolioScope 相邻合同 | 五个脚本均 exit 0 | `.runtime/g04-fund-*.contract.mjs.log` |
| TS | exit 0 | `.runtime/g04-fund-ts-final.log` |

测试串行执行，每个 Node 进程显式 2048 MiB；没有重跑上轮 96 项或 46 条长命令。首次组合运行器默认并发产生 Vite 24678 端口提示，之后改为单文件串行。新增测试曾因条件表单无来源、实际按钮名/aria 名不符失败，修正夹具为真实界面入口后通过。组合范围请求名在真实 ledger.rs 核对后从错误的响应名修正为 summary_scope_view，fixture 同步拒绝错误请求名。TS 曾发现生成补丁无上下文导致新增状态/替换 hook 落到文件尾，已移回组件内并通过检查。原失败输出在本聊天工具记录，未生成独立失败日志，不谎称有独立失败文件。SyncPanel 既有 React key 警告仍在定向工作区日志，未扩大修复范围。

## 当前原生与来源事实

- 本轮只在旧 Debug `90F04B603C24EFA2E0CFDB4B269C97DA3A047E9366A0E95CC186A163D1452A46`、PID 118420 正常读取基金中心：显式基金账户 0、份额文件 0、订单身份来源选项只有空项。它是来源基线，不是本轮修改的原生证据。没有为验收补造开户、订单、份额、成本、结算、重叠或组合范围。
- 用户要求查看界面，已通过正常首页导航恢复旧 Debug，并核标题“南枫智投”、响应、首页选中、10 个业务导航和设置可见；Win32 回执最大化/前台为 true。本轮未拍截图，不声明视觉 QA。后续用户查看约束已由根聊天协调，必要更新旧 Debug 无需重复小确认，先核有无用户新增输入。
- Release PID 129372 响应，SHA `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 本轮再次核实，绝不关闭或覆盖。
- 原隔离根 `D:/CodexBuildCache/nanfeng-zhitou-tmp/g10-corporate-entry-20260930`、DB、身份、WebView、CDP 9239 保留。启动继续用 `.runtime/g04-valuation-start.ps1`，完整 root/WebView/17379/CDP 参数与 finally 恢复，拒重复 Debug；主壳 ready 和在线会话正常读取完成后再操作。登录仅原 synthetic-fixture，不输出凭据、不 activate。
- C 盘可用约 106.2 GiB，D 盘约 488.4 GiB；配置仍固定 `D:/CodexBuildCache/nanfeng-zhitou-target`，本轮没有启动构建或生成新编译缓存。实际 build 前重新核空间、实际缓存和精确进程。

## 下一步与回滚

1. 先限读本收据和项目入口；不要重复已绿的整个测试批次。必要时只对新改动补定向测试。确认已有 UI 用户输入后，正常关闭唯一隔离 Debug，核其身份子退出，保留普通 Release。
2. `scripts/app.ps1 -Mode build -FoundationProbe` 完整 Debug；Node 每进程 2048、临时 RUST_MIN_STACK=8388608 与 finally 恢复，捕获真实 exit。只复用既有 D 缓存。
3. 用固化脚本重开同资料根，核主壳 ready→原合成登录→在线会话及正常 read。正常验证基金配置/订单输入、重叠来源草稿跨页、平台替换取消/明确丢弃、关闭/注销/锁定提示、空表单关闭重开；无资料的字段明确待验，不强凑金融来源。原生保存→关窗同 ID 精确复读待资料；缺真实资料/凭据暂跳，不以草稿保护代替总控保存闭环。
4. 更新收据和 CURRENT/next/remainder 首段，将本轮新 EXE/PID/SHA 与旧来源基线分开；恢复首页最大化置前。然后继续 G04 其他有界主要表单（证券/负债/行情/FX/组合等见先前清单）及 G01–G24；不扩 G16，不以局部绿灯结束。

回滚只针对本轮源码差异人工逆补丁；所有既有 WIP 保留，不 reset/clean/worktree。动态交接修改前快照在 `.runtime/g04-fund-handoff-baseline/`。工作流审计 `.runtime/g04-fund-workflow-audit.log` exit 0、HARD_ERRORS none，软警告为既有全局 AGENTS 体积/技能 UI 路由，不改全局规则或记忆。禁止 connected*AndroidTest、主设备、真实凭据/金融资料变更与外部发布。
