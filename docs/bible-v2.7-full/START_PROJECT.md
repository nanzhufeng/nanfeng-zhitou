# Codex 首次启动完整 Prompt

你现在负责开发 **南枫智投（Nanfeng Invest）**。

这是一个长期维护、金融数据正确性优先、本地优先的个人投资决策操作系统。请把本仓库视为正式产品项目，而不是一次性 Demo。

## 第一阶段：只理解，不修改

暂时不要写代码、不要初始化依赖、不要创建数据库、不要改文档。

请依次阅读：

1. `AGENTS.md`
2. `README.md`
3. `docs/00_Baseline_and_Decision_Register.md`
4. `docs/` 下其余全部文档
5. `templates/`、`prompts/`、`issues/` 和 `adr/`
6. 当前仓库已有代码、Git 状态、Migration 与测试（若存在）

然后输出一份 **《南枫智投项目理解与开工审查报告》**，至少包含：

### A. 产品理解

- 产品解决什么问题
- 核心用户是谁
- 第一版必须完成什么
- 明确不做什么
- 南枫记、南枫知识库、南枫 AI Hub 与本项目的边界

### B. 用户流程理解

- 资产/账户数据如何进入系统
- IBKR、东方财富、基金账户的差异
- 实时行情如何驱动持仓与盈亏
- 无实时账户如何估算并在后续校准
- 研究、估值、观察、交易决策与复盘如何形成闭环

### C. 金融数据模型理解

请重点解释：

- Instrument、Account、Transaction、Position、Snapshot、Reconciliation 的关系
- Currency/FXRate、CorporateAction、PriceHistory 的作用
- Position 为何必须由交易/校准派生
- 成本基准法、TWR、MWR/IRR、双时间和 append-only 的边界
- 如何避免金融系统的“静默错误”

### D. AI 架构理解

- 每个软件独立 AI Provider Framework 的含义
- 南枫 AI Hub 为什么只是可选增强层
- DeepSeek、ChatGPT、Claude、Qwen、本地模型和 Null Provider 的分工
- 自动路由、用户手动选择和 DeepSeek 兜底如何兼容
- 哪些高准确性任务不能无提示静默降级
- AI 为什么不能写入账务和正式估值

### E. 安全、账号、同步和部署理解

- 首次联网登录、之后离线使用
- 邀请制、多用户严格隔离、未来家庭/共享权限预留
- 本地加密、OS Keychain、敏感凭据边界
- 事件同步为什么不能等同于同步 SQLite 文件
- Cloudflare 免费部署在第一阶段的定位和局限

### F. 风险审查

按严重度列出：

- 数据正确性风险
- 技术选型风险
- 连接器/行情源风险
- AI 幻觉与降级风险
- 同步冲突与密钥丢失风险
- 长期维护成本

不得因为发现风险就擅自推翻已确认需求。必须区分：

- 已确认且必须保留
- 需要 PoC 验证
- 可以后期实现
- 与用户需求冲突、不能采用

### G. 第一阶段实施建议

给出 Phase 0 的最小、可验证实施计划，包括：

- 仓库和 Monorepo 初始化
- 技术 PoC（Tauri/SQLite 加密/Android 复用/行情）
- Financial Data Foundation
- Migration 和测试框架
- 第一批 ADR
- 第一批 Git Issues
- 明确暂不实现的模块

完成报告后停止，等待用户确认。不要修改任何文件。
