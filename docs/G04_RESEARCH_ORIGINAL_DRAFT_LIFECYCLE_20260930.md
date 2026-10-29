- 2026-09-30 后续研究证据/候选/问题的共同草稿边界、范围替换提示与研究事实精确核对已推进，当前现场与限定验收见 [后续收据](G04_RESEARCH_FORMS_DRAFT_LIFECYCLE_20260930.md)。下方原报告阶段现场与未完成清单为历史；不把后续限定链解释为全G04放行。

# G04 研究原文草稿正常链收据

2026-09-30。对应 MC-00/03/04/12/13；负责模块为前台工作区与公司研究，正式原文仍由本人加密研究库拥有。本轮只完成研究原报告输入及待核对 JSON 的跨页、关闭、注销、锁定和保存正常链，不放行全部 G04 或 G01–G24。

**最后源码与运行现场优先于下方阶段记录**：清空原文进一步限定为成功保存本表单准备的同一原报告ID；保存另一种事实必须保留无关原文，新增交互断言通过1/1、TS再次exit0。第三次完整构建 `.runtime/g04-exact-original-debug-build.log` exit0；最终EXE SHA `4E3F41C693BC4541B8FCC225F23001BABD21795EB4C7E7B1B635B09AE4B10614` / PID147548 / 南枫智投响应。正常登录→复读原报告可见完整来源/正文/SHA→未保存输入关闭提醒→继续编辑→明确丢弃锁定→重新打开本人账本→原记录复读再次通过；`g04-native-final-visible-report.json`、`final-close-guard.json`、`final-after-lock-report.json`。未写第二份报告，所有B5E82596/PID130300均为阶段证据。

## 原行为与修改

- `WorkspacePanel` 已保留跨模块挂载，但研究原报告表单未报告 dirty。旧 Debug SHA `027160612FB2F310192228B811870FB66B5DDF9D3E9EBD76D397BDEABFB7E464`、PID146820 正常输入合成正文后调用正常关窗，直接退出，无草稿提示；红灯见 `.runtime/g04-old-exe-close-red.json`。
- `ResearchOriginalForm` 报告来源/发布时间/正文/准备中的输入状态；`ResearchPanel` 合并原文输入、待核对 JSON 和发布预览状态，`Ledger` 汇入既有关闭/注销及锁定保护。原文成功保存才重建空表单；明确拒绝或失败保留输入。选择继续编辑研究返回研究模块。
- 表单与设置功能审阅写明策略：跨功能模块保留本次输入；明确成功保存后清空；失败保留；明确丢弃锁定/注销/退出后卸载。切换研究证券会丢弃该证券未保存输入，当前仍需补替换前提示；没有明文 localStorage 草稿或新正式金融写入口。
- 没有改原始资料、存储结构、金融算法或凭据。回滚只需撤回本轮草稿报告及合并、表单成功清空与文案，全部先前 WIP 必须保留。

## 分层验证

前台新交互 1/1：正常原文输入→模块隐藏/返回保留→模拟明确写前拒绝保留原文与 JSON→成功保存才清空→卸载撤销 dirty。工作区相邻交互96/96，原文编码/来源合同4/4，TypeScript exit0。每个 Node 进程2048MiB、串行；新测试 `apps/desktop-mobile/src/ResearchDraftLifecycle.interaction.mjs`。

两次 `scripts/app.ps1 -Mode build -FoundationProbe` 完整前台/身份资源/Windows Debug 构建 exit0。固定缓存 `D:/CodexBuildCache/nanfeng-zhitou-target`；C盘约106GiB/D盘约489GiB可用，临时 `RUST_MIN_STACK=8388608` 和 Node 上限均 finally 恢复。日志 `.runtime/g04-debug-build.log`、`g04-final-debug-build.log`。最终 EXE SHA `B5E825960CC925A17585BE1373C9404F8C55385372F6D0B65685D3173D9473A4`。

隔离合成身份、原 G10 资料根正常 DOM 主路径，没有内部函数写库、没有重复建账户/证券/现金/范围/冻结：

1. 正文输入→投资终端→公司研究返回完全保留；正常关闭触发“继续编辑／丢弃草稿并退出”，程序继续运行。
2. 设置→锁定要求明确“继续编辑研究／丢弃研究草稿并锁定工作区”；继续编辑保留来源、日期、正文。
3. 正常生成原文→审阅 JSON→暂改无效 kind 并授权保存，原生拒绝后原文及完整待核 JSON仍保留；恢复原 JSON、重新审阅授权、正常保存成功，原文和 JSON清空。
4. 正常保存原报告 ID `8cb258a6dbb4491b8c603df2d1c9d341`，81 UTF8字节，来源 `synthetic-g04-native-20260930`，SHA `d8f13bb08fbf91dcc9a9a8c699939178845416fefa484f573076955ba179e6be`。正常关窗、重开、合成身份登录、选择同证券、正常原文预览复读同ID/正文。
5. 新未保存正文→明确丢弃并锁定，私人表单卸载；必须正常“重新打开当前身份账本”才能进入，原文输入空、原已保存记录仍存在。在线会话检查不等于解锁，最初误把未出现表单当作空输入的断言失败不计通过。
6. 新草稿→注销提示→继续编辑保留→再次提示后明确注销并丢弃，私人表单卸载；随后正常关窗。

上述守卫原生链在修复实现 EXE SHA `A12118B0FE0438ECECBD134E6D79069B917A43C939598A2A739D397E18CFC1AA` 验证，最终 B5E82596 仅再同步功能审阅文案，正常重开及精确原文复读补验。

## 元数据证据纠正

初次 `g04-native-saved-report.json` 与 `g04-native-reopened-report.json` 的 body一致，但 text均空。`g04-native-reopened-check.json` 的 sameMetadata=true仅是空值相等，**不能证明来源/SHA**，这些原文件保留。

修正驱动为沿所有父级 details 正常点击展开，并要求正文 section实际可见、innerText非空、来源及64位SHA存在。最终 EXE下不再写入报告，正常读取→关窗→重开→重登→再读。`g04-native-visible-provenance-first.json` / `reopened.json` 可见元数据均314字；`g04-native-visible-provenance-check.json` 强制同原报告ID、同正文、同来源、同SHA与非空metadata通过。正文内容仍为明确合成报告。

## 当前现场与边界

- 最终 Debug PID130300/窗口“南枫智投”响应，停公司研究原文预览供查看；当前过程 `.runtime/g10-xirr-process.json`。原隔离根、身份资料、WebView/CDP9239和G10全部冻结保留。
- 普通 Release PID129372/“南枫智投”响应，SHA `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA` 再次核验；未关闭、覆盖或发布。
- 证据：`.runtime/g04-native-{cross-page,close-guard,close-state,lock-guard,prepared,original-reference,save-failure,save-success,saved-report,reopened-report,reopened-check,locked,unlocked,after-lock-report,logout-guard,logout-cancel,logout-discard}.json`，以及以上 visible-provenance 文件。无截图，不宣称视觉QA。
- 失败测试证明明确拒绝/失败保留；**未补研究写入已落库但回包丢失的精确核对与锁定机制**。不得把这一结果解释为允许盲目重复提交研究事实。真实来源/身份、其他身份与全部业务草稿未全验。

## G04 全业务草稿后续清单

| 草稿组 | 当前事实与下一缺口 |
|---|---|
| 账户/现金/成交、定存、文件映射 | 既有 dirty和范围/锁定门禁及相邻96项通过；各自完整正常保存/重开证据按既有收据核齐，不由研究链替代 |
| 研究原报告/待核JSON/发布预览 | 本轮限定正常链；切换证券替换前提示、已落库回包丢失待补 |
| 研究证据/候选表单及问题 | 原报告之外的未生成JSON输入未见 `onDraftChange`；下一先完成证据或候选正常输入→跨页→退出/锁定提示→审阅保存→重开，并复用共同边界 |
| 决定/复盘/会议/卖后 | 各有既有提交/回执保护；所有未提交表单 dirty/跨页/锁定仍待逐项核验 |
| 估值/机会 | 页面保留挂载；表单原始输入、预览、失败及确认不确定状态的全局退出门禁待核 |
| 基金开户/订单/结算/持仓/重叠 | 页面保留挂载；各表单草稿生命周期与切换范围门禁待核齐 |
| 证券修订/负债/成交现金/行情/FX/来源/组合收益 | 复用各现有领域入口；未保存草稿与预览全局门禁待核齐 |
| 市场线索/工具/观察/AI/同步/设置 | 不扩大外发或凭据授权；未保存偏好与授权/费用不确定状态分别核齐 |

下一仍是 G04 同类公共草稿边界，缺真实资料/凭据的分支暂跳；继续 G01–G24 总控，不继续无限故障扩测或回到扩展G16。
