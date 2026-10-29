# 22｜MVP 路线、里程碑、Sprint 与 Git Issues

## 1. 总体策略

先证明账本和金融计算可信，再做漂亮 Dashboard 和 AI。开发顺序冻结为：

```text
工程与 PoC
→ Financial Data Foundation
→ Core Ledger
→ 投资终端
→ 基金中心
→ 研究与日志
→ 估值/纪律/机会
→ AI Provider Framework/Gateway
→ 市场观察和自动化
→ 云同步和 Android 完善
```

同步和移动端架构从第一天预留，但不应在单机数据模型未验证前抢先成为主线。

## 2. 版本里程碑

### v0.1 Foundation

- Monorepo、Tauri/React、基础 UI Shell
- SQLite、Migration、Repository、测试框架
- Decimal/时间/ID 规范
- Keychain 和数据库加密 PoC
- ADR 基线

### v0.2 Financial Data Foundation

- Currency、FXRate、Instrument、Listing
- PriceObservation、CorporateAction 基础模型
- Account、Transaction、Position 派生
- 成本法和黄金测试

### v0.3 Core Ledger & Import

- CSV/Excel/JSON 导入
- 原始存档、去重、预览和 Commit
- Snapshot、Reconciliation
- 备份/恢复最小闭环

### v0.4 Portfolio Terminal

- IBKR Connector 最小只读能力
- 东方财富导入/估算流程
- 账户、持仓、交易、盈亏和行情 UI
- 多币种汇总

### v0.5 Fund Center

- 五家基金平台账户配置
- 基金交易/份额/NAV/估算/校准
- 基金组合和直接持仓重叠基础

### v0.6 Research & Journal

- Company、Thesis、Assumption、Risk、Evidence
- Research Branch
- 决策日志、Buy/Sell Review、版本和快照

### v0.7 Valuation & Opportunity

- PE、FCF、DCF 基础引擎
- Bear/Base/Bull、敏感性和版本
- Watch/Opportunity、纪律检查和仓位规则

### v0.8 AI Framework

- App 自有 Provider Framework
- DeepSeek Adapter + Null Provider
- Model Registry、Trace、预算
- ChatGPT 复核包
- 高准确任务 provisional fallback

### v0.9 Market Observatory & Automation

- 自研网站 Registry/入口
- 财报日历/事件
- 每日简报、任务和提醒
- 关键公司自动跟踪模板

### v1.0 Personal Stable

- Windows 个人稳定版
- 真实数据导入/备份/恢复通过
- 核心财务黄金测试通过
- 数据质量和错误恢复可用
- 第一批真实账户/公司已长期试用

### v1.x / v2

- Cloudflare 邀请制同步
- macOS 适配
- Android 核心体验
- 本地模型、AI Hub 可选增强
- 家庭/只读分享预留能力逐步实现

## 3. Phase 0：开工前 PoC

### POC-001 Tauri 多平台

验证 Windows 构建、数据库、通知、文件和未来 Android 初始化。

### POC-002 SQLite 加密

验证 SQLCipher/候选方案：打包、Migration、备份、恢复、密钥轮换、Windows/Android 兼容。

### POC-003 Decimal

确定 Rust/TypeScript/SQLite 序列化和计算方式，避免精度在 IPC 中丢失。

### POC-004 IBKR

使用测试/真实只读环境确认授权、账户字段、历史、会话续期和限制。

### POC-005 行情

确认美股/A股/基金/FX 至少一个候选源的字段、延迟、许可和缓存；不要求最终全选型，但必须证明 Gateway 可行。

### POC-006 Android OCR

验证相机、图片权限、OCR Adapter 和确认流程，避免后期发现 Tauri Mobile 无法满足。

PoC 只产生最小代码、报告和 ADR，不进入业务主分支前先评审。

## 4. 第一批 Git Issues

### PROJECT

- PROJECT-001 初始化仓库、Monorepo、CI
- PROJECT-002 建立文档和 ADR 机制
- PROJECT-003 环境检查与一键开发脚本

### DATA FOUNDATION

- DATA-001 Decimal/金额规范
- DATA-002 Currency/FXRate
- DATA-003 Instrument/Listing/Symbol History
- DATA-004 PriceObservation
- DATA-005 CorporateAction

### LEDGER

- LEDGER-001 Account lifecycle
- LEDGER-002 Transaction event model
- LEDGER-003 Moving average cost engine
- LEDGER-004 Position projector/rebuild
- LEDGER-005 Liability
- LEDGER-006 Snapshot
- LEDGER-007 Reconciliation
- LEDGER-008 TWR/MWR calculation

### CONNECTORS

- CONNECTOR-001 Base interfaces and raw archive
- CONNECTOR-002 CSV/Excel importer
- CONNECTOR-003 IBKR read-only PoC/Adapter
- CONNECTOR-004 Eastmoney import templates
- CONNECTOR-005 Fund account templates
- CONNECTOR-006 OCR Adapter and validation

### UI

- UI-001 App shell/design tokens
- UI-002 Data status components
- UI-003 Portfolio Terminal
- UI-004 Fund Center
- UI-005 Research page
- UI-006 Journal page
- UI-007 Valuation/Opportunity page

### RESEARCH

- RESEARCH-001 Company/Thesis/Assumption/Risk
- RESEARCH-002 Evidence/Provenance
- RESEARCH-003 Version timeline
- RESEARCH-004 Branch comparison

### AI

- AI-001 App Provider Framework
- AI-002 Null Provider
- AI-003 DeepSeek Adapter
- AI-004 Model Registry/Governance
- AI-005 Routing/Fallback/Trace
- AI-006 ChatGPT review package

### SECURITY/SYNC

- SECURITY-001 Keychain
- SECURITY-002 Local database encryption
- SECURITY-003 Encrypted backup/restore
- SYNC-001 Event schema/outbox only（先预留，不接云）

## 5. Sprint 规则

每个 Sprint：

- 只有一个主要业务目标。
- 开始前有文档、Issue、验收和测试计划。
- 结束时必须有可运行版本，不保留长期破坏主分支的半成品。
- 大模块可用 Feature Flag 隐藏，但数据库变更必须正式 Migration。

## 6. 第一周建议

Day 1：仓库、文档、工具链、Git 基线。

Day 2：Tauri/React 最小窗口、CI 和测试。

Day 3：Decimal、ID、时间和错误模型 ADR。

Day 4：SQLite Migration/Repository PoC。

Day 5：Currency/Instrument/Account 最小模型。

Day 6：Transaction→Position 黄金测试，不做 UI。

Day 7：回顾、Tag `v0.1-foundation`、更新开发日志。

时间是顺序示意，不是承诺工期；若 PoC 发现风险，以修正地基优先。

## 7. v1.0 验收

- 可从真实导入建立账户和持仓。
- Position 可从交易/校准重算。
- IBKR/东方财富/基金账户能在统一终端查看实时/估算状态。
- 多币种资产和收益口径正确。
- 能记录公司研究、估值、机会和完整决策日志。
- 能生成月度投资会议草稿。
- AI 关闭时全部核心工作可完成。
- 数据可备份、恢复、导出和对账。
