# 包清单与完整性检查

本包是完整项目设计文档，不是摘要。模块化文档和单文件合订本内容一致。

## 文件清单

- `docs/00_Baseline_and_Decision_Register.md`：151 行
- `docs/01_Product_Vision_Scope_and_Success.md`：98 行
- `docs/02_Information_Architecture_and_User_Flows.md`：198 行
- `docs/03_UI_UX_Design_Specification.md`：353 行
- `docs/04_System_and_Technical_Architecture.md`：164 行
- `docs/05_Core_Ledger_and_Financial_Data_Model.md`：210 行
- `docs/06_Market_Data_Instrument_and_Corporate_Actions.md`：137 行
- `docs/07_Transaction_Cost_Basis_and_Return_Engine.md`：135 行
- `docs/08_Portfolio_Terminal_IBKR_and_Eastmoney.md`：143 行
- `docs/09_Fund_Center_Specification.md`：145 行
- `docs/10_Data_Connectors_Raw_Archive_Import_and_OCR.md`：147 行
- `docs/11_Estimated_Position_Reconciliation_Confidence_and_Audit.md`：174 行
- `docs/12_Company_Research_Hypothesis_Evidence_and_Versioning.md`：184 行
- `docs/13_Valuation_Discipline_and_Opportunity_Engine.md`：155 行
- `docs/14_Investment_Journal_Sell_Review_and_Investment_Meeting.md`：122 行
- `docs/15_Market_Observatory_and_Tool_Ecosystem.md`：107 行
- `docs/16_Data_Pipeline_Automation_and_Notifications.md`：158 行
- `docs/17_App_AI_Provider_Framework_and_AI_Hub_Boundary.md`：88 行
- `docs/18_AI_Gateway_Engineering_Routing_and_Model_Governance.md`：210 行
- `docs/19_AI_Reliability_Privacy_Review_Pack_and_Tool_Runtime.md`：174 行
- `docs/20_Security_Identity_Multiuser_and_Event_Sync.md`：171 行
- `docs/21_Free_Deployment_Cloudflare_and_Operational_Boundaries.md`：77 行
- `docs/22_MVP_Roadmap_Milestones_Sprints_and_Issues.md`：235 行
- `docs/23_Repository_Codex_Workflow_and_Development_Standards.md`：140 行
- `docs/24_Testing_Data_Quality_and_Release_Gates.md`：142 行
- `docs/25_Risk_Register_and_Deferred_Items.md`：104 行
- `docs/26_Core_Entity_Data_Dictionary.md`：335 行
- `docs/27_Architecture_Freeze_and_Change_Control.md`：59 行
- `docs/28_AI_Gateway_Reference_Interfaces.md`：191 行
- `docs/29_Database_Schema_Reference.md`：228 行
- `docs/30_External_Review_Integration_Matrix.md`：73 行

## 关键需求覆盖检查

- [x] IBKR 只读投资终端、持仓、盈亏和实时/准实时行情
- [x] 东方财富导入、行情估算和后续真实校准
- [x] 南方/建信/华安/景顺长城/广发基金中心
- [x] 多币种 Currency/FXRate 和汇兑归因
- [x] Instrument/Listing/CorporateAction/PriceHistory
- [x] Transaction 真相源、Position 派生、成本法、TWR/MWR
- [x] Liability、Snapshot、Reconciliation、Confidence、Audit、Backup
- [x] 公司研究、Hypothesis、Evidence、Research Branch、版本化
- [x] 估值、安全边际、仓位纪律、机会规则
- [x] 买入/卖出复盘和投资会议
- [x] 市场观察台和六个自研网站
- [x] 每个 App 自有 AI Provider Framework，AI Hub 可选
- [x] DeepSeek/ChatGPT/Claude/Qwen 路由与 DeepSeek provisional 兜底
- [x] 模型版本、License、商用/门槛/SaaS 转售治理
- [x] AI Gateway Pipeline、重试、熔断、成本和 Trace
- [x] 账号登录、邀请制、多用户隔离、本地加密、事件同步
- [x] Cloudflare 免费部署边界
- [x] Windows 优先、macOS/Android 复用和移动端范围
- [x] OCR/CSV/Excel/PDF/JSON 导入与准确性校验
- [x] 完整路线、Issues、测试、发布门禁和 Codex Prompts

## 非权威参考

`references/` 保存用户提供的两份架构参考，仅用于追溯；Project Bible 和决策登记册才是当前权威。
