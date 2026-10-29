# G11/G13 研究与估值领域引用回执

2026-09-30；MC-00/03/06/12/13。解决正常研究候选与正常估值候选跨 IPC 回包字段重排后引用指纹不一致的问题；不改变人工保存、预览或发布权限。

## 行为与所有权

`identity_research::research_view` 从已审计的 typed ResearchEvidence / ThesisPublication 生成 evidence_fingerprints / publication_fingerprints；`identity_valuation::valuation_view` 从相同 typed ThesisPublication 生成 thesis_fingerprints。只读派生回执不写入事实、不改变冻结历史字节、不引入迁移或第二套指纹算法。

正常 ResearchCandidateForm → prepareCandidateDraft 与 ResearchPanel 高级模板引用当前领域证据回执；正常 ValuationPanel → ValuationCandidateForm 引用领域 Thesis 回执。页面不再对上述引用执行 JSON.stringify SHA-256。缺字段、缺指定 ID 或无效指纹明确要求重读，并保留本人输入、阻止提交。Rust 保存时继续按原事实独立核对身份、范围、证据/版本及锚点。

G21 原生夹具中的 schedulerFixtureEvidence 字段重排补丁已撤销；普通 typed IPC 是否必现原故障没有作为已验事实。Value 错序是确切可复现的故障路径。

## 验证

- 前台定向 **22/22**：错序证据使用领域回执、缺回执阻止草稿、正常研究表单接线、估值正常页面错序回包和缺 map 不提交，以及相邻人工财务事实选择、模型输入与不确定保存恢复。`.runtime/g11-g13-domain-receipts-frontend.log`。
- 身份加密存储研究与估值相邻合同各 **1/1**：领域回执等于原 typed 事实指纹；Value 重排序指纹不同且被估值门禁拒绝；原有外来身份、发布历史、备份恢复仍通过。`.runtime/g11-domain-receipts-storage.log`、`g13-domain-receipts-storage.log`。工程测试临时 RUST_MIN_STACK=8388608，finally 恢复。
- TypeScript、Vite、storage check --tests、普通 native check --tests 与固定 D 盘 foundation-probe debug 构建通过。`.runtime/g11-g13-domain-receipts-check.log`、`g11-g13-native-check.log`、`g11-g13-domain-receipts-debug-build.log`。
- 最终 debug SHA-256 `C6C8DE71FD6EC0FF56F5DF40B7BD0DF72D5DA7862E8AC14B18CA61F5C4AFDA8B`。G21 正常页面原生研究保存/发布及估值保存/发布前置已越过，完整调度最终收据见 [G21](G21_LOCAL_SESSION_SCHEDULER_20260930.md)。真实财报、普通 Release 最新源码、正式发布与全部 G11/G13 不据此放行。

同 checkout 保留全部 WIP；运行普通 Release 路径受保护。本次不触及真实账户/文件/凭据/主设备或外部发布。回滚本次视图派生字段及页面引用接线即可；持久研究与估值事实未改写。
