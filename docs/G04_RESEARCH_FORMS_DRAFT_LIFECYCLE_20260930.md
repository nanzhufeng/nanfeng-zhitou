# G04 研究证据、候选、问题草稿与精确保存核对

2026-09-30 当前限定收据。MC-03/MC-12/13，负责人 Research；延续原报告收据，合并证据/候选/问题为一个业务增量。G04、G11 和 G01–G24 均未整体放行。

## 当前结论

证据、候选、问题未生成 JSON 的原始输入已接入 ResearchPanel → Ledger 的既有草稿门禁。跨模块保留；退出、注销、锁定按需提示；明确丢弃后身份表单卸载，不写明文草稿。读取其他证券/研究、新建研究、冻结版本交接和手动修改 Thesis/分支前要求明确替换。已保存记录留在原加密库。

原报告、证据、候选保存后，沿正常读取用例核对同 kind/ID 及提交字段；精确读回才清空 JSON 和对应表单。本表单生成 ID 匹配才清空本表单，其他表单原始输入保留。请求或后续读取失败保留输入，锁住编辑与重复保存，必须先“核对研究事实保存状态”。同 ID 内容不匹配继续保留且锁住；查无该 ID 后保留原 JSON/ID 供审阅重试。研究问题同样核对 ID、正文、关联来源、创建时点和身份/证券范围；结果不确定不重提。

设置功能审阅已同步此行为与未完成边界。问题列表现在显示实际问题 ID 便于正常入口追踪。未新增常驻主壳按钮。

## 源码与前台证据

涉及 ResearchEvidenceForm.tsx、ResearchCandidateForm.tsx、ResearchQuestions.tsx、ResearchPanel.tsx、featureReviewCatalog.ts。

- ResearchDraftLifecycle.interaction.mjs 1/1：原报告既有链、证据原始输入跨页与失败保留/同 ID 成功清空、候选和问题独立 dirty、完整候选生成、已落库回包丢失不重写、同 ID 错误内容仍保留并禁重提、精确核对才清空、替换研究取消保留、保存另一事实保留无关原文、卸载撤销登记。
- ResearchQuestions.interaction.mjs 2/2、ResearchEvidenceForm.contract.mjs 1/1、ResearchCandidateReceipt.interaction.mjs 2/2、TypeScript exit0。
- InvestmentWorkspace.interaction.mjs 最终 96/96。初次 94/96 的两项旧文案/无 ID 夹具失败保留在 g04-forms-workspace-tests.log；修正后两项定向通过，再完整该文件96/96。
- 扩展工作区脚本串行逐进程2048MiB。其余38条命令日志 g04-forms-workspace-rest-tests.log，37条exit0、一条机会测试等待不足。另 TermDepositUtc 七个旧夹具 snapshot 缺 account，接入既有恢复合同后全部7/7；机会测试固定20ms早于两次 SHA 异步完成，改为最多1秒条件等待后4/4。仅修测试夹具/等待，不改定存或机会业务源码。失败原日志保留，未靠扩大内存或反复全量重跑。

## 隔离正常原生链

原 G10 合成身份、资料根、WebView/CDP9239全部复用。正常 DOM 点击/输入/审阅/保存；无内部函数写库。未再写原报告，未新增账户、证券、现金、范围或冻结。

| 对象 | 正常路径与证据 |
| --- | --- |
| 证据 | 未生成 JSON 标题输入→投资终端→公司研究保持；正常关窗提示，注销提示，锁定提示，均选择继续编辑；选择既有原报告、作者与全文定位→生成→审阅授权保存→精确读回后清空。 |
| 候选 | 九组正常文本与已有证据 neutral 立场→跨页返回保留→生成→审阅授权保存→同候选精确读回清空；新未提交候选单独触发正常关闭提示。未发布正式研究。 |
| 问题 | 输入本人合成问题与已保存证据→跨页保留→明确授权保存→精确读回清空；新未保存问题触发证券替换提示，取消保留；锁定提示后明确丢弃，私人表单卸载。 |

保存的记录：

- 原报告沿用 `8cb258a6dbb4491b8c603df2d1c9d341`。
- 证据 `0e61a167f0a749a5aa4c9bd6c14cb065`，标题 G04合成成本证据20260930，来源 synthetic-g04-native-20260930，关联上述原报告、81 UTF8字节、全文定位。
- 候选 `e5a9f1869de042a3a041f627211d5d75`，Thesis `b2487b8cae0b4e08a83b978a1cb3fa42`/main，标题 G04合成成本研究20260930；证据领域指纹 `0034599590dbcfc8e0f34257311462d182c0e78202ef15db45b4c22982ef17fe`，neutral。
- 问题 `3200d0b1f5744373bb115b6c132c4d38`，正文“G04合成问题：成本上升是否侵蚀收入增长？”，关联上述证据，创建 `2026-09-30T05:55:49.948Z`。
- 三者属于 owner `72ff5fb298c7199a416154c749d11b7b`、entity `eda4e80712e7b15b31f24bdbae039e47`。

两次正常关闭/重开/合成登录，在最终EXE下读取同研究和正常展开事实详情。可见证据/候选 JSON 与原提交逐字段一致，再次重开 JSON 全部一致；证据正文/来源/ID/SHA非空且一致，元数据458字。问题可见正文/ID/时间/来源326字再次一致。独立 UTF8正文SHA `d8f13bb08fbf91dcc9a9a8c699939178845416fefa484f573076955ba179e6be`，与证据记录及原报告一致。重开三个输入均空。

验证入口 `.runtime/g04-forms-check.mjs`；结果 `.runtime/g04-forms-persistence-check.json`。主要原生文件 `.runtime/g04-forms-{cross-page,close-guard,logout-guard,lock-guard,evidence-prepared,evidence-saved,candidate-cross-page,candidate-prepared,candidate-saved,question-cross-page,question-saved,candidate-close-guard,scope-guard,question-lock-guard,locked,final-visible-facts,reopened-visible-facts,final-visible-evidence,reopened-visible-evidence,final-question,reopened-question,reopened-empty-inputs}.json`。

## 构建与当前现场

两次完整 `scripts/app.ps1 -Mode build -FoundationProbe` exit0，日志 `.runtime/g04-forms-debug-build.log` 和 `g04-forms-final-debug-build.log`。既有固定缓存 D:/CodexBuildCache/nanfeng-zhitou-target；构建前 C/D 105.8/489.0GiB可用。Node2048MiB串行，临时RUST_MIN_STACK8388608均finally恢复。构建前正常关闭精确隔离Debug，确认身份子服务退出；普通Release始终保留。

最终 Debug SHA `1ECB2269DFD751B96091448300DF8EB4299B9D28BB7E7BF6E098421081655D66`，PID154824/窗口南枫智投响应，停公司研究已展开证据和候选详情供查看。最新进程 `.runtime/g04-current-process.json` 与 `g10-xirr-process.json`。普通Release PID129372继续响应；沿用保护指纹4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA。没有发布、签名交付、截图或真实身份/资料/设备验收。

全部 checkout WIP保留，无worktree/reset/clean。回滚只能定向撤销本增量，不回退整个WIP或删除新合成记录；失败测试和旧收据保留历史。

## 下一主线与边界

G04仍有决定/复盘/会议/卖后、估值/机会、基金、证券/负债/行情/FX等业务草稿边界待核。下一先按现有代码登记和正常旅程把决定/复盘/会议/卖后作为一个有界公共草稿增量；已覆盖部分只核证据，不重做每个字段或无限回包故障扩测。真实资料/凭据缺口暂跳，继续G01–G24主控，不扩G16替代业务。

已落库回包丢失与错误内容核对本轮为前台合成行为合同；正常原生保存/重开为本机合成身份事实。没有在原生传输层注入丢回包，也不能称全部业务恢复、跨身份或真实业务验收完成。
