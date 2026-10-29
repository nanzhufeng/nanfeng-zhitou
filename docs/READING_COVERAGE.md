# 完整包阅读与覆盖清单

日期：2026-09-02。范围：本次 Full Final Codex 完整包的全部 53 个文件。

- 31 份专题、2 份架构参考、4 份模板、6 份提示词、1 份 Issue 清单、1 份 ADR 模板、8 份包根文件。
- 合订本通过逐段一致性检查确认完整覆盖全部 31 份专题；已阅读模块正文和合订本独有说明，不把相同正文当成第二套独立规格。
- SHA256SUMS 的 52 条记录全部校验。逐文件字节和哈希见 [IMPORT_MANIFEST.json](IMPORT_MANIFEST.json)。
- 包中指令和代码片段均作为资料读取，未执行。原始内容完整保留，实际采用的新模型政策见 [用户路由决策](AI_ROUTING_OVERRIDE_20260902.md)。
- 上轮独立工作流文档已全文读过，本次作为补充参考保留；旧短包及旧报告已退出当前依据。

| 文件 | 字节 | 行数 | 阅读/核对方式 | 理解范围 |
|---|---:|---:|---|---|
| [AGENTS.md](bible-v2.7-full/AGENTS.md) | 3235 | 64 | 全文已读 | 附件协作资料，不提升为根级执行指令 |
| [CHANGELOG.md](bible-v2.7-full/CHANGELOG.md) | 911 | 18 | 全文已读 | 明确废弃此前短版 |
| [CODEX_USAGE.md](bible-v2.7-full/CODEX_USAGE.md) | 2077 | 53 | 全文已读 | 分阶段使用说明及旧模型摘要 |
| [FULL_PROJECT_BIBLE.md](bible-v2.7-full/FULL_PROJECT_BIBLE.md) | 139706 | 5135 | 31 份正文逐段精确匹配；独有说明已读 | 5,135 行合订本无额外独立专题 |
| [PACKAGE_MANIFEST.md](bible-v2.7-full/PACKAGE_MANIFEST.md) | 3567 | 64 | 全文已读 | 31 个专题行数与覆盖声明均已核对 |
| [README.md](bible-v2.7-full/README.md) | 3027 | 68 | 全文已读 | 完整包入口；风险文档错链已登记 |
| [SHA256SUMS.txt](bible-v2.7-full/SHA256SUMS.txt) | 5809 | 52 | 全部 52 行解析与哈希校验通过 | 该文件自身由导入清单记录哈希 |
| [START_PROJECT.md](bible-v2.7-full/START_PROJECT.md) | 3060 | 95 | 全文已读 | 完整首启提示，执行边界以用户当前请求为准 |
| [adr/ADR-0000-template.md](bible-v2.7-full/adr/ADR-0000-template.md) | 375 | 34 | 全文已读 | 空白 ADR 模板已读；不是已采纳决策 |
| [docs/00_Baseline_and_Decision_Register.md](bible-v2.7-full/docs/00_Baseline_and_Decision_Register.md) | 7879 | 151 | 全文已读 | 用户需求、平台账户范围、旧 AI 规则及本次覆盖点 |
| [docs/01_Product_Vision_Scope_and_Success.md](bible-v2.7-full/docs/01_Product_Vision_Scope_and_Success.md) | 3964 | 98 | 全文已读 | 个人投资决策闭环、首版目标和成功标准 |
| [docs/02_Information_Architecture_and_User_Flows.md](bible-v2.7-full/docs/02_Information_Architecture_and_User_Flows.md) | 6185 | 198 | 全文已读 | 11 个模块、账户导入、研究决策和移动端流程 |
| [docs/03_UI_UX_Design_Specification.md](bible-v2.7-full/docs/03_UI_UX_Design_Specification.md) | 10021 | 353 | 全文已读 | 浅色 UI、资产状态、终端/基金/研究/日志页面和旧 AI 模式 |
| [docs/04_System_and_Technical_Architecture.md](bible-v2.7-full/docs/04_System_and_Technical_Architecture.md) | 6738 | 164 | 全文已读 | Tauri/React 候选架构、分层、本地与云端、跨平台 PoC |
| [docs/05_Core_Ledger_and_Financial_Data_Model.md](bible-v2.7-full/docs/05_Core_Ledger_and_Financial_Data_Model.md) | 5919 | 210 | 全文已读 | 账本真相、Decimal、货币汇率、事件、持仓、双时间 |
| [docs/06_Market_Data_Instrument_and_Corporate_Actions.md](bible-v2.7-full/docs/06_Market_Data_Instrument_and_Corporate_Actions.md) | 3776 | 137 | 全文已读 | 行情 Registry、状态、缓存、公司行为与数据许可 |
| [docs/07_Transaction_Cost_Basis_and_Return_Engine.md](bible-v2.7-full/docs/07_Transaction_Cost_Basis_and_Return_Engine.md) | 3514 | 135 | 全文已读 | 移动加权成本、基金交易、TWR/MWR 和黄金样例 |
| [docs/08_Portfolio_Terminal_IBKR_and_Eastmoney.md](bible-v2.7-full/docs/08_Portfolio_Terminal_IBKR_and_Eastmoney.md) | 3997 | 143 | 全文已读 | IBKR 只读、东方财富导入与估算、多账户终端 |
| [docs/09_Fund_Center_Specification.md](bible-v2.7-full/docs/09_Fund_Center_Specification.md) | 3657 | 145 | 全文已读 | 基金平台、份额/NAV/在途、QDII 与校准 |
| [docs/10_Data_Connectors_Raw_Archive_Import_and_OCR.md](bible-v2.7-full/docs/10_Data_Connectors_Raw_Archive_Import_and_OCR.md) | 3560 | 147 | 全文已读 | 原始存档、连接器、导入/OCR 校验和统一确认 |
| [docs/11_Estimated_Position_Reconciliation_Confidence_and_Audit.md](bible-v2.7-full/docs/11_Estimated_Position_Reconciliation_Confidence_and_Audit.md) | 4387 | 174 | 全文已读 | 估算状态、对账差异、可信度、审计与恢复 |
| [docs/12_Company_Research_Hypothesis_Evidence_and_Versioning.md](bible-v2.7-full/docs/12_Company_Research_Hypothesis_Evidence_and_Versioning.md) | 4251 | 184 | 全文已读 | Fact/Opinion/AI/Thesis、假设、证据和研究分支 |
| [docs/13_Valuation_Discipline_and_Opportunity_Engine.md](bible-v2.7-full/docs/13_Valuation_Discipline_and_Opportunity_Engine.md) | 3486 | 155 | 全文已读 | 确定性估值、纪律、机会条件与候选确认 |
| [docs/14_Investment_Journal_Sell_Review_and_Investment_Meeting.md](bible-v2.7-full/docs/14_Investment_Journal_Sell_Review_and_Investment_Meeting.md) | 3478 | 122 | 全文已读 | 决策日志、买卖复盘和投资会议 |
| [docs/15_Market_Observatory_and_Tool_Ecosystem.md](bible-v2.7-full/docs/15_Market_Observatory_and_Tool_Ecosystem.md) | 3622 | 107 | 全文已读 | 六个工具 Registry、分级集成和市场线索 |
| [docs/16_Data_Pipeline_Automation_and_Notifications.md](bible-v2.7-full/docs/16_Data_Pipeline_Automation_and_Notifications.md) | 3823 | 158 | 全文已读 | 任务管线、本地/云调度、通知去重与降级 |
| [docs/17_App_AI_Provider_Framework_and_AI_Hub_Boundary.md](bible-v2.7-full/docs/17_App_AI_Provider_Framework_and_AI_Hub_Boundary.md) | 2601 | 88 | 全文已读 | App 自有 Framework、Null、本地与可选 Hub |
| [docs/18_AI_Gateway_Engineering_Routing_and_Model_Governance.md](bible-v2.7-full/docs/18_AI_Gateway_Engineering_Routing_and_Model_Governance.md) | 5205 | 210 | 全文已读 | 网关、旧候选链、重试/预算、Trace 和模型治理 |
| [docs/19_AI_Reliability_Privacy_Review_Pack_and_Tool_Runtime.md](bible-v2.7-full/docs/19_AI_Reliability_Privacy_Review_Pack_and_Tool_Runtime.md) | 4426 | 174 | 全文已读 | AI 权限、证据引用、隐私、外部复核包与工具边界 |
| [docs/20_Security_Identity_Multiuser_and_Event_Sync.md](bible-v2.7-full/docs/20_Security_Identity_Multiuser_and_Event_Sync.md) | 4440 | 171 | 全文已读 | 邀请认证、多用户、加密、Outbox 与事件同步 |
| [docs/21_Free_Deployment_Cloudflare_and_Operational_Boundaries.md](bible-v2.7-full/docs/21_Free_Deployment_Cloudflare_and_Operational_Boundaries.md) | 2197 | 77 | 全文已读 | Cloudflare 候选部署、费用分层与本地可用边界 |
| [docs/22_MVP_Roadmap_Milestones_Sprints_and_Issues.md](bible-v2.7-full/docs/22_MVP_Roadmap_Milestones_Sprints_and_Issues.md) | 6173 | 235 | 全文已读 | 账本先行路线、Phase 0 PoC、版本与 Issues |
| [docs/23_Repository_Codex_Workflow_and_Development_Standards.md](bible-v2.7-full/docs/23_Repository_Codex_Workflow_and_Development_Standards.md) | 3402 | 140 | 全文已读 | 协作、Migration、契约、依赖和文档职责 |
| [docs/24_Testing_Data_Quality_and_Release_Gates.md](bible-v2.7-full/docs/24_Testing_Data_Quality_and_Release_Gates.md) | 3567 | 142 | 全文已读 | 金融/迁移/连接器/AI/安全/E2E 验收 |
| [docs/25_Risk_Register_and_Deferred_Items.md](bible-v2.7-full/docs/25_Risk_Register_and_Deferred_Items.md) | 2947 | 104 | 全文已读 | 风险、暂缓事项与后续 PoC |
| [docs/26_Core_Entity_Data_Dictionary.md](bible-v2.7-full/docs/26_Core_Entity_Data_Dictionary.md) | 6140 | 335 | 全文已读 | 设计级数据字典，包含版本/归属与 AI/同步实体 |
| [docs/27_Architecture_Freeze_and_Change_Control.md](bible-v2.7-full/docs/27_Architecture_Freeze_and_Change_Control.md) | 1673 | 59 | 全文已读 | 一级模块和核心边界冻结、ADR 变更规则 |
| [docs/28_AI_Gateway_Reference_Interfaces.md](bible-v2.7-full/docs/28_AI_Gateway_Reference_Interfaces.md) | 5406 | 191 | 全文已读 | 参考接口与伪代码，非可直接执行实现 |
| [docs/29_Database_Schema_Reference.md](bible-v2.7-full/docs/29_Database_Schema_Reference.md) | 5865 | 228 | 全文已读 | 参考 Schema，事件序列/归属/约束仍需完善 |
| [docs/30_External_Review_Integration_Matrix.md](bible-v2.7-full/docs/30_External_Review_Integration_Matrix.md) | 2998 | 73 | 全文已读 | 外部参考的接受、调整与拒绝边界 |
| [issues/Phase-0-and-Phase-1-Issue-Backlog.md](bible-v2.7-full/issues/Phase-0-and-Phase-1-Issue-Backlog.md) | 866 | 28 | 全文已读 | 待办已读；未创建远程 Issue |
| [prompts/00_First_Start_Full_Prompt.md](bible-v2.7-full/prompts/00_First_Start_Full_Prompt.md) | 3060 | 95 | 全文已读 | 提示词已读；未触发对应阶段执行 |
| [prompts/01_Phase0_Foundation_Prompt.md](bible-v2.7-full/prompts/01_Phase0_Foundation_Prompt.md) | 1065 | 41 | 全文已读 | 提示词已读；未触发对应阶段执行 |
| [prompts/02_Financial_Data_Foundation_Prompt.md](bible-v2.7-full/prompts/02_Financial_Data_Foundation_Prompt.md) | 984 | 36 | 全文已读 | 提示词已读；未触发对应阶段执行 |
| [prompts/03_Feature_Task_Template.md](bible-v2.7-full/prompts/03_Feature_Task_Template.md) | 648 | 48 | 全文已读 | 提示词已读；未触发对应阶段执行 |
| [prompts/04_Architecture_and_Data_Review_Prompt.md](bible-v2.7-full/prompts/04_Architecture_and_Data_Review_Prompt.md) | 571 | 16 | 全文已读 | 提示词已读；未触发对应阶段执行 |
| [prompts/05_Release_Validation_Prompt.md](bible-v2.7-full/prompts/05_Release_Validation_Prompt.md) | 458 | 17 | 全文已读 | 提示词已读；未触发对应阶段执行 |
| [references/Reference_OpenAI_Compatible_API_Adapter.md](bible-v2.7-full/references/Reference_OpenAI_Compatible_API_Adapter.md) | 18488 | 444 | 全文已读 | 非权威工程参考；冲突项在报告登记 |
| [references/Reference_Personal_AI_Hub_Architecture.md](bible-v2.7-full/references/Reference_Personal_AI_Hub_Architecture.md) | 19496 | 463 | 全文已读 | 非权威工程参考；冲突项在报告登记 |
| [templates/ai-routing-policy.yaml](bible-v2.7-full/templates/ai-routing-policy.yaml) | 524 | 16 | 全文已读 | 样本已读；未用作运行配置 |
| [templates/connector-manifest.yaml](bible-v2.7-full/templates/connector-manifest.yaml) | 462 | 23 | 全文已读 | 样本已读；未用作运行配置 |
| [templates/data-source-registry-entry.yaml](bible-v2.7-full/templates/data-source-registry-entry.yaml) | 415 | 21 | 全文已读 | 样本已读；未用作运行配置 |
| [templates/model-registry-entry.yaml](bible-v2.7-full/templates/model-registry-entry.yaml) | 779 | 36 | 全文已读 | 样本已读；未用作运行配置 |
