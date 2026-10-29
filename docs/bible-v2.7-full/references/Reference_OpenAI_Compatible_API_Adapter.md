# OpenAI-Compatible API Adapter 工程级设计

这是整个 AI Hub 里"承重墙"级别的模块。下面给出一套可直接落地的工程方案，采用 **责任链/中间件模式（Pipeline）** 组织六大能力：Key 管理、模型切换、Token 统计、成本统计、错误重试、Provider Fallback。

---

## 一、整体设计思路：请求处理管道

把一次 Chat 请求视为流经一系列"中间件"的过程，而不是把六个能力揉在一个函数里，这样每个能力可以独立测试、独立开关：

```mermaid
graph LR
    A[UnifiedChatRequest] --> B[BudgetGuard<br/>预算护栏]
    B --> C[ModelResolver<br/>别名→候选Provider链]
    C --> D[CircuitBreaker<br/>跳过已熔断Provider]
    D --> E[KeySelector<br/>选取可用Key]
    E --> F[Adapter.send<br/>实际HTTP调用]
    F -->|失败可重试| E
    F -->|失败不可重试/超过重试次数| G[Fallback到下一Provider]
    G --> D
    F -->|成功| H[UsageExtractor<br/>解析token用量]
    H --> I[CostCalculator]
    I --> J[Persist + 返回给上层]
```

核心原则：**Key 轮询是 Provider 内部的小循环，Fallback 是 Provider 之间的大循环**，两者不要混在一起处理，否则重试逻辑会变得难以推理。

---

## 二、核心数据结构与抽象

### 2.1 统一请求/错误模型

```rust
pub struct UnifiedChatRequest {
    pub model_alias: String,       // 用户看到的是别名，如 "default-chat"
    pub messages: Vec<UnifiedMessage>,
    pub tools: Option<Vec<ToolDefinition>>,
    pub temperature: f32,
    pub stream: bool,
    pub trace_id: String,          // 全链路追踪ID
}

#[derive(Debug, Clone)]
pub enum ProviderError {
    RateLimited { retry_after: Option<Duration> },   // 429
    AuthError,                                        // 401/403，Key可能失效
    InvalidRequest(String),                           // 400，不重试
    ContextLengthExceeded { max: u32, actual: u32 },   // 不重试，需上层截断
    ServerError(u16),                                  // 5xx，可重试
    NetworkError(String),                              // 超时/连接失败，可重试
}

impl ProviderError {
    /// 是否值得在“同一个Provider内”重试
    pub fn is_retryable_inline(&self) -> bool {
        matches!(self, Self::RateLimited{..} | Self::ServerError(_) | Self::NetworkError(_))
    }
    /// 是否应该触发“换Provider”而不是死等
    pub fn should_fallback(&self) -> bool {
        matches!(self, Self::AuthError | Self::ServerError(_) | Self::RateLimited{..})
    }
}
```

### 2.2 Provider Adapter 接口

```rust
#[async_trait]
pub trait ProviderAdapter: Send + Sync {
    fn provider_id(&self) -> &str;
    async fn chat_completion(
        &self,
        req: &UnifiedChatRequest,
        key: &ApiKeyHandle,
    ) -> Result<ChatResponseStream, ProviderError>;

    /// 各家返回的错误体格式不同，在此归一化
    fn parse_http_error(&self, status: u16, body: &str) -> ProviderError;
}
```

四个 Provider 只需各自实现这一个 trait，差异全部封装在实现内部（OpenAI/DeepSeek/OpenRouter 基本共用同一套 OpenAI 协议解析代码，Anthropic 单独实现 `system` 字段分离、`tool_use` 映射等）。

---

## 三、六大能力详细设计

### 3.1 API Key 管理

**设计要点**：Key 不是"一个"，而是"一个池"——同一 Provider 可配置多个 Key（应对限流、分摊费用、多账号），需要健康度跟踪与轮询策略。

```rust
pub struct ApiKeyHandle {
    pub id: String,
    pub provider_id: String,
    pub keychain_ref: String,     // 只存OS Keychain引用，SQLite不落明文
    pub weight: u32,               // 加权轮询权重
    error_count: AtomicU32,
    rate_limited_until: RwLock<Option<Instant>>,
    disabled: AtomicBool,
}

pub struct KeyManager {
    pools: DashMap<String, Vec<ApiKeyHandle>>,  // provider_id -> keys
}

impl KeyManager {
    /// 加权轮询 + 过滤不可用Key
    pub fn pick(&self, provider_id: &str) -> Result<ApiKeyHandle, HubError> {
        let pool = self.pools.get(provider_id).ok_or(HubError::NoKeyConfigured)?;
        let now = Instant::now();
        let usable: Vec<_> = pool.iter()
            .filter(|k| !k.disabled.load(Ordering::Relaxed))
            .filter(|k| k.rate_limited_until.read().map(|t| t < now).unwrap_or(true))
            .collect();
        weighted_random_pick(&usable).ok_or(HubError::AllKeysUnavailable)
    }

    pub fn mark_rate_limited(&self, key: &ApiKeyHandle, retry_after: Duration) {
        *key.rate_limited_until.write().unwrap() = Some(Instant::now() + retry_after);
    }

    pub fn mark_error(&self, key: &ApiKeyHandle) {
        let n = key.error_count.fetch_add(1, Ordering::Relaxed);
        if n + 1 >= 5 {
            key.disabled.store(true, Ordering::Relaxed);
            // 发事件到前端：“Key xxx 已自动禁用，请检查”
        }
    }
}
```

**安全要求**：Key 明文只在“从 Keychain 读出 → 拼进 HTTP Header → 发出请求”这一瞬间存在于内存，用完立即 `zeroize`；日志/trace 中永远只记录 Key 的哈希前缀（如 `sk-...ab12`）。

### 3.2 模型切换：别名 + 能力矩阵

**核心思路**：用户/上层业务代码从不直接写死某个具体模型 ID，而是引用一个**逻辑别名**，别名映射到"候选模型链"——这一设计让"模型切换"和"Fallback"共用同一套机制。

```yaml
model_aliases:
  default-chat:
    - { provider: openai, model: gpt-4o }
    - { provider: anthropic, model: claude-3-7-sonnet }   # fallback候选
  cheap-fast:
    - { provider: deepseek, model: deepseek-chat }
  coding:
    - { provider: anthropic, model: claude-opus-4 }
```

```rust
pub struct ModelRegistry {
    capabilities: HashMap<String, ModelCapability>,  // "openai/gpt-4o" -> {...}
    aliases: HashMap<String, Vec<ModelRef>>,
}

pub struct ModelCapability {
    pub context_window: u32,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub pricing: Pricing,
}

impl ModelRegistry {
    /// 用户切换模型 = 修改会话的 model_alias，无需改任何调用代码
    pub fn resolve_chain(&self, alias: &str) -> Vec<ModelRef> {
        self.aliases.get(alias).cloned().unwrap_or_default()
    }
}
```

切换模型时前端只需 `PATCH conversation.model_alias`，Provider Gateway 自动按新链路解析，且**请求构造阶段会根据目标模型的 `ModelCapability` 做兼容性降级**（比如目标模型不支持 `tools`，就自动把 tool 定义从请求体剔除并转成 prompt 提示，而不是直接报错）。

### 3.3 Token 统计

**难点**：不同 Provider 返回 usage 的时机和字段不同，且流式响应下并非所有厂商都会带 usage。

| Provider | Usage 返回方式 |
|---|---|
| OpenAI/DeepSeek/OpenRouter | 需显式传 `stream_options:{include_usage:true}`，usage 出现在最后一个 chunk |
| Anthropic | `message_delta` 事件里累积返回，`message_stop` 前拿到最终值 |
| 无 usage 返回的边缘情况 | 本地兜底：用 tokenizer（tiktoken-rs / 近似BPE）离线估算 prompt tokens，completion tokens 按累计字符数/4 估算并标记 `is_estimated=true` |

```rust
pub struct UsageExtractor;

impl UsageExtractor {
    pub fn extract(&self, resp: &ChatResponseStream, provider: &str) -> TokenUsage {
        if let Some(u) = resp.reported_usage() {
            return TokenUsage { prompt: u.prompt, completion: u.completion, estimated: false };
        }
        // fallback：本地估算
        TokenUsage {
            prompt: self.local_tokenizer.count(&resp.original_messages),
            completion: self.local_tokenizer.count_text(&resp.full_text()),
            estimated: true,
        }
    }
}
```

统计落地采用**双层存储**：
- `messages.token_usage`：单条消息明细（用于会话详情展示）
- `usage_daily_rollup(date, provider_id, model_id, prompt_tokens, completion_tokens, cost_usd)`：每日聚合表，避免统计报表要扫全表 `messages`

### 3.4 成本统计

```rust
pub struct CostCalculator {
    registry: Arc<ModelRegistry>,
}

impl CostCalculator {
    pub fn compute(&self, model_id: &str, usage: &TokenUsage) -> f64 {
        let p = self.registry.pricing(model_id);
        (usage.prompt as f64 / 1000.0) * p.input_per_1k
            + (usage.completion as f64 / 1000.0) * p.output_per_1k
    }
}
```

**价目表维护**：本地维护一份 `pricing_table.json`，OpenRouter 可通过其 `/models` 接口动态拉取实时价格并覆盖本地表（OpenRouter 同一模型的价格可能与官方原价不同）；其余厂商价格变动频率低，靠版本更新 + 每月定时校验。

**预算护栏（Budget Guard）作为管道最前置的中间件**：

```rust
pub struct BudgetGuard {
    daily_limit: Option<f64>,
    monthly_limit: Option<f64>,
    spend_tracker: Arc<SpendTracker>,   // 从 usage_daily_rollup 聚合读取
}

impl BudgetGuard {
    pub fn check(&self) -> Result<(), HubError> {
        if let Some(l) = self.daily_limit {
            if self.spend_tracker.today() >= l {
                return Err(HubError::BudgetExceeded { scope: "daily" });
            }
        }
        Ok(())
    }
}
```

超限行为可配置：`block`（硬拦截）/ `warn_only`（仅提醒）/ `downgrade`（自动切到 `cheap-fast` 别名继续）。

### 3.5 错误重试

**分类先于重试**——不区分错误类型盲目重试是最常见的工程错误（比如对 400 参数错误重试三次毫无意义，还浪费额度）。

| 错误类型 | 是否重试 | 策略 |
|---|---|---|
| 429 RateLimited | ✅ | 遵循响应头 `Retry-After`，若无则指数退避 |
| 5xx ServerError | ✅ | 指数退避 + jitter |
| 网络超时/连接失败 | ✅ | 指数退避 + jitter，同时换一次 Key（可能是网络而非Key问题，但换Key无害） |
| 401/403 AuthError | ⚠️条件重试 | 标记该 Key unhealthy，换池内其他 Key 重试一次；池内Key全失效则直接 Fallback到下一Provider |
| 400 InvalidRequest | ❌ | 直接抛出给上层（通常是参数问题，重试无意义） |
| ContextLengthExceeded | ❌ | 交给上层做"历史裁剪/摘要"后重新构造请求，而非底层重试 |

```rust
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
}

impl RetryPolicy {
    pub fn backoff(&self, attempt: u32, err: &ProviderError) -> Duration {
        if let ProviderError::RateLimited { retry_after: Some(d) } = err {
            return *d;   // 优先信任服务端指示的等待时间
        }
        let exp = self.base_delay * 2u32.pow(attempt.min(6));
        let jitter = rand::thread_rng().gen_range(0..100);
        (exp + Duration::from_millis(jitter)).min(self.max_delay)
    }
}
```

**流式请求的重试陷阱**：一旦已经向前端推送了第一个 token，**绝不在底层做“透明重试”**（否则用户会看到内容突然从头重来、重复、错乱）。工程约定：
- 重试仅发生在 **首个 chunk 到达之前**；
- 一旦开始流式输出后连接中断，直接把已生成内容标记为 `incomplete`，交给前端展示"生成中断，点击继续/重新生成"按钮，由用户决定，而不是自动重试。

### 3.6 Provider Fallback（熔断器模式）

Fallback 不应该是"失败了就换下一个"这么简单——如果一个 Provider 已经挂了，应该在一段时间内**直接跳过**它，而不是每次都重新试一遍浪费延迟。这就是熔断器（Circuit Breaker）存在的意义。

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: 连续失败≥阈值
    Open --> HalfOpen: cooldown时间到
    HalfOpen --> Closed: 试探请求成功
    HalfOpen --> Open: 试探请求仍失败
```

```rust
pub struct CircuitBreaker {
    state: RwLock<CbState>,
    failure_count: AtomicU32,
    opened_at: RwLock<Option<Instant>>,
    failure_threshold: u32,
    cooldown: Duration,
}

enum CbState { Closed, Open, HalfOpen }

impl CircuitBreaker {
    pub fn allow_request(&self) -> bool {
        match *self.state.read().unwrap() {
            CbState::Closed => true,
            CbState::Open => {
                if self.opened_at.read().unwrap().unwrap().elapsed() > self.cooldown {
                    *self.state.write().unwrap() = CbState::HalfOpen;
                    true   // 放一个试探请求
                } else { false }
            }
            CbState::HalfOpen => true, // 只放行调用方控制的“单次试探”
        }
    }

    pub fn record_result(&self, success: bool) {
        if success {
            self.failure_count.store(0, Ordering::Relaxed);
            *self.state.write().unwrap() = CbState::Closed;
        } else {
            let n = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
            if n >= self.failure_threshold {
                *self.state.write().unwrap() = CbState::Open;
                *self.opened_at.write().unwrap() = Some(Instant::now());
            }
        }
    }
}
```

**总编排器（把六大能力串起来）**：

```rust
pub async fn execute(&self, req: UnifiedChatRequest) -> Result<ChatResponseStream, HubError> {
    self.budget_guard.check()?;                       // ① 预算护栏
    let chain = self.model_registry.resolve_chain(&req.model_alias);  // ② 别名解析出候选链

    let mut last_err = None;
    for target in chain {
        let cb = self.circuit_breakers.entry(target.provider_id()).or_default();
        if !cb.allow_request() { continue; }           // ③ 熔断跳过

        match self.try_provider_with_retry(&target, &req).await {
            Ok(resp) => {
                cb.record_result(true);
                let usage = self.usage_extractor.extract(&resp, &target.provider_id());
                let cost = self.cost_calculator.compute(&target.model_id(), &usage);
                self.persist_and_track(&req, &usage, cost).await;  // ⑤⑥ Token/成本统计落地
                return Ok(resp);
            }
            Err(e) if e.should_fallback() => {          // ⑦ Fallback决策
                cb.record_result(false);
                last_err = Some(e);
                continue;  // 换下一个候选 Provider
            }
            Err(e) => return Err(e.into()),              // 不可重试类错误，直接向上抛
        }
    }
    Err(last_err.map(Into::into).unwrap_or(HubError::AllProvidersFailed))
}

async fn try_provider_with_retry(&self, target: &ModelRef, req: &UnifiedChatRequest)
    -> Result<ChatResponseStream, ProviderError>
{
    for attempt in 0..self.retry_policy.max_attempts {
        let key = self.key_manager.pick(&target.provider_id())?;   // ④ Key选择
        match target.adapter.chat_completion(req, &key).await {
            Ok(r) => return Ok(r),
            Err(e) if matches!(e, ProviderError::RateLimited{..}) => {
                self.key_manager.mark_rate_limited(&key, /*retry_after*/ Duration::from_secs(5));
            }
            Err(ProviderError::AuthError) => self.key_manager.mark_error(&key),
            Err(e) if !e.is_retryable_inline() => return Err(e),
            Err(_) => {}
        }
        tokio::time::sleep(self.retry_policy.backoff(attempt, &ProviderError::ServerError(500))).await;
    }
    Err(ProviderError::ServerError(0)) // 用尽重试次数
}
```

---

## 四、可观测性设计（工程落地不可省）

每次请求需要记录一条 **Trace**，用于问题排查和成本审计：

```sql
CREATE TABLE request_traces (
    trace_id TEXT PRIMARY KEY,
    conversation_id TEXT,
    model_alias TEXT,
    attempts JSON,          -- [{provider, model, key_id_hash, error, latency_ms}, ...]
    final_provider TEXT,
    final_model TEXT,
    fallback_triggered BOOLEAN,
    total_latency_ms INTEGER,
    prompt_tokens INTEGER,
    completion_tokens INTEGER,
    cost_usd REAL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

前端"设置 → 用量与费用"页面直接基于 `request_traces` + `usage_daily_rollup` 渲染，同时可以展示"某次对话为什么切换到了备用模型"这类调试信息，提升用户对 Fallback 行为的信任度。

---

## 五、测试策略

<details>
<summary>展开测试要点</summary>

1. **Mock Adapter**：实现一个可编程的假 Adapter，能按脚本注入 429/500/超时/正常响应序列，用于单测重试与熔断逻辑，不依赖真实网络。
2. **契约测试（Contract Test）**：针对四个真实 Provider 录制标准请求/响应（类似 VCR/cassette 模式），定期重放校验协议是否变化（厂商偶尔会悄悄改字段）。
3. **混沌测试**：模拟"Key 池全部失效""Primary Provider 持续 5xx""预算刚好在请求中途超限"等边界场景，验证 Fallback 链和 Budget Guard 行为符合预期。
4. **并发测试**：多个会话同时高频请求同一 Provider，验证 KeyManager 的加权轮询与熔断器状态在并发下线程安全（Rust 下用 `loom` 做并发正确性验证）。

</details>

---

## 六、小结：六大能力的关系图

```mermaid
graph TD
    KM[Key管理] -->|提供可用Key| SEND[发起请求]
    MR[模型切换/别名] -->|解析候选链| SEND
    SEND -->|失败可重试| RETRY[错误重试]
    RETRY -->|重试仍失败| CB[熔断器]
    CB -->|该Provider不可用| FB[Fallback到下一候选]
    FB --> SEND
    SEND -->|成功| USAGE[Token统计]
    USAGE --> COST[成本统计]
    COST --> BUDGET[预算护栏]
    BUDGET -.反向约束.-> SEND
```

这套设计的核心价值在于：**六个能力彼此独立又通过统一管道协作**——换一个新 Provider只需实现 `ProviderAdapter` trait，不需要触碰重试/熔断/统计逻辑；调整重试策略或熔断阈值也不影响 Key 管理和成本计算。这是保证系统能长期演进（比如未来接入更多 Provider 或本地模型）而不腐化的关键。