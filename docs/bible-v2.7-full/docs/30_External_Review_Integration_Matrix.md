# 30｜外部审查吸收矩阵

## 1. 使用原则

外部审查和参考架构用于发现风险、补强实现，不拥有高于用户需求的优先级。吸收结果分为：已接受、调整后接受、预留/暂缓、不采用。

## 2. 个人 AI Hub 架构参考

### 已接受

- Provider Gateway/Adapter 抽象。
- Model Capability Registry。
- OS Keychain 和本地优先边界。
- Workflow 中 Human Approval 思想。
- Tool Runtime 使用 JSON Schema、权限白名单和沙箱。
- 版本化执行日志和可观测性。

### 调整后接受

- RAG：不在南枫智投复制一个通用知识库，只建立投资 Evidence/Research 检索和对南枫知识库的可选契约。
- Workflow：属于后期增强，不抢占 Core Ledger 和投资终端优先级。
- 本地模型：作为一等 Provider 类型，但第一版可仅有配置/Null 状态。

### 不采用

- 把南枫智投做成通用 Chat/Agent Studio。
- 让 AI Hub 成为所有软件基础依赖。
- App 和 Hub 共用数据库或内部类型。

## 3. OpenAI-Compatible Adapter 工程参考

### 已接受

- 中间件 Pipeline。
- Key 内重试与 Provider 间 Fallback 分离。
- Model Alias + Capability Router。
- Circuit Breaker。
- 错误分类、首个流式输出后的重试限制。
- Token、成本、预算、Trace 和契约测试。

### 调整后接受

- 多 Key 池：架构预留，第一版可单 Key。
- 自动 Fallback：普通任务可自动；高准确投资任务必须标 provisional 并显示实际模型。
- Hub Provider：可选候选，不是默认前置。

## 4. 金融架构风险审查

### 已接受

- Currency、FXRate、Instrument、CorporateAction、PriceHistory 一等实体。
- Decimal 精度规则。
- Transaction 真相源、Position 派生。
- 成本法显式化。
- TWR 与 MWR/IRR 区分。
- Liability 独立建模。
- 估值/研究版本化。
- append-only、冲销修正、双时间概念。
- 数据来源 Registry、缓存、降级和 `as_of`。
- Evidence/Provenance、AI 不写账务。
- 黄金测试、备份可读性、Migration 重放。

### 调整后接受

- 完整双时间通用框架：第一版在关键实体实现时间语义，不先搭建过度复杂的数据库框架。
- 复权因子版本：数据模型纳入，详细实现可在行情历史阶段完成。
- 跨市场财报标准化：美股优先，A股/港股后续扩展，不假设同一科目体系。

## 5. 用户需求优先的典型处理

- 审查建议高准确任务禁止静默降级；用户又要求 ChatGPT/Claude 不可用时 DeepSeek 兜底。最终设计：允许 DeepSeek 兜底，但结果标 `PROVISIONAL_FALLBACK`，不发布正式估值，并保留高级复核入口。
- 审查可能倾向所有账户实时 API；用户确认基金/东方财富现实上采用估算 + 周期校准，因此该策略是正式设计，不是缺陷。
- 审查可能建议统一 AI Hub；用户明确每个软件自有 Framework，因此 Hub 只保留可选增强。
