# 18｜AI Gateway 工程化、路由与模型治理

## 1. 请求 Pipeline

```text
UnifiedTaskRequest
→ Privacy/Redaction Guard
→ Budget Guard
→ Task Policy Resolver
→ Model Alias Resolver
→ Capability Filter
→ Circuit Breaker
→ Key Selector
→ Provider Adapter
→ Retry（首个输出前）
→ Provider Fallback
→ Usage Extractor
→ Cost Calculator
→ Trace & Provenance Persist
→ Candidate Result
```

Key 轮询是 Provider 内部循环；Fallback 是 Provider 之间的外部循环，不混写。

## 2. Unified Task

业务不只传聊天消息，还应声明：

- task_type：news_summary/earnings_analysis/valuation_challenge 等
- required_capabilities：vision/tools/json/context
- quality_tier：economy/standard/expert
- privacy_level
- max_cost/latency
- fallback_policy
- required_output_schema
- input evidence references

## 3. Provider Adapter

支持：

- DeepSeek
- OpenAI/ChatGPT API（用户可配置时）
- Anthropic/Claude
- Qwen
- OpenRouter
- Local Model
- Optional Hub
- Null Provider

Adapter 负责协议、流式事件、工具调用、错误体和用量字段归一化。

## 4. Model Alias

业务引用逻辑别名，例如：

```yaml
transaction-classify:
  quality: economy
  candidates: [deepseek_fast, qwen_fast, local_small]

earnings-extract:
  quality: standard
  candidates: [deepseek_reasoning, qwen_long, gpt_standard]

investment-thesis-challenge:
  quality: expert
  candidates: [gpt_high, claude_high, deepseek_provisional]
```

模型升级只修改 Registry/Policy，不修改公司研究业务代码。

## 5. 用户模式

### 经济

优先 DeepSeek/Qwen/本地低成本模型。

### 自动

按任务、能力、隐私、预算和可用性路由。

### 专家

允许手动指定 Provider/模型和是否允许兜底。

单次任务可覆盖全局设置。

## 6. DeepSeek 兜底规则

用户明确需要在 ChatGPT/Claude 不可用或价格过高时使用 DeepSeek。因此：

- 允许 DeepSeek 生成完整候选分析。
- 对高准确任务，结果状态设为 `PROVISIONAL_FALLBACK`。
- UI 显示原计划模型、实际模型、降级原因。
- 不自动发布正式 Thesis/Valuation。
- 提供稍后重新用高级模型复核和生成 ChatGPT 手工复核包。

这样兼顾可用性和准确性，不与用户需求冲突。

## 7. 错误分类与重试

- 429：遵守 Retry-After 或指数退避。
- 5xx/网络：首个 chunk 前有限重试。
- 401/403：Key 标 unhealthy，尝试同 Provider 其他 Key，再决定 Fallback。
- 400：不盲目重试。
- Context 超限：交给上层压缩/裁剪，不在 Adapter 死循环。

一旦流式输出已经开始，中断时标记 incomplete，让用户继续/重试，避免透明重试造成重复内容。

## 8. Circuit Breaker

状态：Closed/Open/HalfOpen。连续失败达到阈值后短期跳过 Provider，冷却后只放试探请求。

高准确任务即使 Fallback，也必须遵守其允许的候选链；不能任意落到便宜模型。

## 9. Key Manager

架构支持同一 Provider 多 Key：

- Keychain 引用，不在 SQLite 存明文
- 健康、限流、错误和禁用状态
- 日志只显示脱敏标识
- 内存中明文最短生命周期

第一版可只支持单 Key，但接口不要写死。

## 10. Budget Guard

用户可设置：

- 每日/月度预算
- Provider/任务预算
- 超限策略：warn/block/downgrade

高价值任务可要求用户确认预算，不因达到预算自动换低能力模型并冒充正式结果。

## 11. Token 与成本

保存单次用量和每日/月度聚合：

- prompt/input tokens
- output tokens
- reported/estimated
- cache tokens（Provider 支持时）
- cost
- latency

价格表必须带生效日期和来源；历史成本用当时价格版本，不用今天价格倒算。

## 12. Request Trace

每次任务保存：

- trace_id、task_type、model_alias
- 候选和尝试过程
- Provider/模型/版本
- 错误、重试、Fallback
- Key 脱敏 ID
- Token、成本、延迟
- 输入快照哈希、Prompt 版本
- 最终状态和用户确认状态

## 13. Model Registry

每个模型必须记录：

- Provider、模型名、精确版本/快照
- 发布日期和停用日期
- 官方调用/下载来源
- License 名称与版本
- 商用许可
- 收入、融资、用户量或设备量门槛
- 是否允许 SaaS/API 转售和第三方服务
- 是否要求署名或输出标识
- 隐私、数据训练、存储区域
- 上下文、视觉、工具、JSON、流式等能力
- 输入/输出/缓存价格和限流
- 基准测试、适用任务、禁用任务
- 当前状态

不确定的许可项必须为 `UNKNOWN_REQUIRES_REVIEW`，不能默认为允许。

## 14. 模型升级

```text
新增 Registry 记录
→ 契约测试
→ 南枫智投固定评测集
→ 成本/速度/稳定性比较
→ 灰度路由
→ 用户确认/ADR
→ 切换默认别名
→ 旧版本保留可追溯
```

## 15. 评测集

至少覆盖：

- 财务数字提取准确率
- GAAP/non-GAAP 混淆
- 风险和反证识别
- 估值假设稳定性
- JSON Schema 成功率
- 引用完整性
- 同题重复偏差
- 成本、速度和失败率

模型营销参数不能替代本项目任务实测。
