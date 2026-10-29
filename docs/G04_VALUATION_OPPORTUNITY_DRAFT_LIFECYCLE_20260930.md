# G04 估值与机会公共草稿生命周期 · 2026-09-30

## 结论与责任边界

限定完成估值/机会公共草稿登记、跨页保留、证券替换确认、退出/注销/锁定提醒及保存结果精确核对。对应 MC-03/06/12/13；估值模块继续拥有候选、发布、观察和计算，Ledger 仅汇总草稿状态，不新增金融写入口、依赖或正式业务规则。G04、G13 和 G01–G24 均未整体放行。

本轮未新增账户、证券、成交、现金、组合范围、冻结、研究或估值/机会记录。原隔离库正常读取 G10GUI 与 SYN 均缺正式 Thesis/估值来源；不能把草稿原生验收代替估值保存→关窗重登闭环，后者明确待验。缺真实资料/凭据分支继续暂跳，不强凑来源或重复生成既有日志记录。

## 原行为与修改

- 候选原来只按 ID 核保存，成功仍留原输入；现在正常 valuation_view 必须同范围、同 ID 唯一匹配及全部提交字段一致才清本候选。JSON 键序不同可以匹配，数组顺序和内容必须一致。同 ID 错内容继续锁定；读回未找到则允许同原 ID 重试。
- 候选与机会输入通过既有 JournalDraftContext 登记到 ValuationPanel，再汇总 Ledger；跨页隐藏保持挂载，身份/库卸载移除登记。公共退出提醒同时传 dirty 和 uncertain。高级 JSON、发布理由、人工确认、预览和集中度类别输入纳入登记。
- 切证券原来直接清输入；现在 dirty 时先明确继续编辑或丢弃替换。结果不确定时不能替换证券。替换只卸载当前估值/机会表单，未改研究及金融事实。
- 机会预览原来可能提前清高级输入；现在保留原输入，确认发布/观察后正常读取对应正式版本或报告中的 observation，精确一致才清对应发布理由/机会表单/高级 JSON。保存失败或回包丢失保留输入及预览，锁重复提交，先正常读取核对；同 ID 错内容不能解锁。正常读取确认不存在时保留输入、退出旧预览并要求重新预览。
- 成功保存候选不清机会输入，成功确认机会不清候选输入。设置功能审阅同步说明入口与理由，不新增常驻导航按钮。
- 机会表单初始有效期带当前时间；dirty 原型比较重新生成 empty 导致跨分钟空表单误报。修正为本次表单初始值基线，成功清空时更新基线；有定向时间前移回归。

兼容/回滚：只有前台交互和说明变动，无 schema/数据库迁移。保留全部既有 WIP，回滚应仅撤销本轮限定差异，不使用 reset/clean 或整文件恢复。

## 定向验证

| 证据 | 结果与范围 |
|---|---|
| ValuationCandidateForm.interaction.mjs | 最终15/15：已有模型/来源门禁、正常保存重读、新增 dirty、取消替换、同 ID 错内容锁定、精确读回只清候选、无关机会保留、时间前移不误报 |
| OpportunityObservationForm.interaction.mjs | 最终5/5：正常预览/来源门禁、旧预览取消、新增已提交丢回包、同 ID 错内容不解锁、精确正常读回只清机会、候选保留且无二次提交 |
| 工作区定向 | 7/7：module navigation retains、closing the native、signing out、locking 相关既有公共边界；未重跑上轮全部96项 |
| TypeScript/完整 Debug | tsc exit0；两次实际完整 Tauri Debug 构建 exit0，最后构建覆盖最终默认时间修正及全部生产源码 |

日志为 `.runtime/g04-{valuation,opportunity}-draft-tests-final.log`、`g04-valuation-workspace-tests.log`、`g04-valuation-draft-build{,-final}.log`。Node 每个进程2048 MiB、串行交互测试；构建走 scripts/app.ps1 -Mode build -FoundationProbe / 固定 D 缓存，临时 RUST_MIN_STACK=8388608 在 finally 恢复。构建前空间 C≈113.7GB、D≈524.7GB；未建第二套 target。

失败证据未解释为成功：新增候选测试初次14/15发现父级不确定状态禁用自己的核对按钮，修正该死锁后15/15；新增机会夹具初次4/5因用 input setter 设置 textarea，下一4/5因报告缺 valuation/thesis/gates，补正确控件及正常报告字段后5/5。第一次日志重定向路径多退一级失败，命令未运行测试，改回项目 .runtime。以上原始输出仍在本聊天工具记录；不声称都有独立原失败日志文件。

## 原生证据及限制

旧 EXE 98DB5B0E/PID31400 只用于基线来源检查，并正常关闭、核原身份子退出；不混为本轮原生证据。第一轮本次构建 CAFE5D86/PID130056 正常人工输入两类草稿，跨页/替换取消保留，关闭/注销/锁定提示，明确丢弃锁定后重新打开原库两输入为空。证据为 `.runtime/g04-valuation-native-{draft-retained,close,logout,lock,reopen}.json`。

最终生产源码 Debug SHA `90F04B603C24EFA2E0CFDB4B269C97DA3A047E9366A0E95CC186A163D1452A46` 的 PID124660 再次验证两输入跨页保留、关闭提示、证券替换取消保留和明确丢弃后两表单空。SYN 正常来源重读仍只有空选项。证据 `.runtime/g04-valuation-native-final-{retained,close,clear}.json`。无截图，不宣称视觉 QA；没有原生丢回包注入、真实业务或原数据库字节审计。缺来源的估值/机会原生正常保存和关窗同 ID 复读仍待验。

启动纠错透明保留：首次 PID85616 缺既有隔离 WebView 环境，停 Tao 初始化；精确关闭后第二次 PID111148 带 WebView 但漏17379端口，本地合成登录被默认服务明确拒绝。未创建/激活身份或成功进入默认资料库，普通 Release未关闭/覆盖。随后正确 root/webview/17379/CDP9239启动并正常登录既有合成身份。完整启动参数已固化在 `.runtime/g04-valuation-start.ps1`，所有环境变量 finally 恢复，脚本拒绝同输出路径已有 Debug。

## 后续主增量

最终空表单在正常驻留后可直接关窗（PID124660退出），修正默认时间误报后不再弹退出提醒；第一次空表单关闭收据写入用了 PowerShell 裸 true 导致文件写失败，进程确已退出，再检查原 PID 不存在后补写带说明收据，未二次关闭/启动。证据 `.runtime/g04-valuation-native-final-empty-close.json`。

同最终 EXE 重开并正常登录原合成身份，最终 PID118420/窗口“南枫智投”响应，身份子132204/17379，首页前台最大化。`.runtime/g04-current-process.json`、`g10-xirr-process.json`、`g04-valuation-final-process-check.json` 已同步。Release PID129372响应，SHA `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 再验保护。全部 WIP/原资料根/WebView 保留。阶段 context_gate 54.3% OK；按既有用户授权在主要阶段结束紧凑交接新聊天，单主代理/默认模型。

下一 G04 基金开户/订单/结算/持仓/重叠公共草稿作为一个有界主要增量：先核已有证据、dirty/范围替换/预览/结果不确定及正常来源，复用公共生命周期，成功只清对应表单，缺真实资料/凭据暂跳。估值/机会正常保存来源缺口保留到可用来源阶段补齐，不能把它改写为完成。其他证券/负债/行情/FX/组合等按 G04 原报告末尾清单继续，不扩 G16，不以局部绿灯结束总控。
