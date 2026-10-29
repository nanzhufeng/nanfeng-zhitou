# 28｜AI Gateway 参考接口与工程伪代码

> 本文用于表达契约和职责，不要求 Codex 原样复制。最终 Rust/TypeScript 类型应经 PoC 和 ADR 固定。

## 1. 统一任务请求

```rust
pub struct UnifiedAiTaskRequest {
    pub task_type: String,
    pub model_alias: String,
    pub quality_tier: QualityTier,
    pub privacy_level: PrivacyLevel,
    pub messages: Vec<UnifiedMessage>,
    pub tools: Option<Vec<ToolDefinition>>,
    pub required_output_schema: Option<serde_json::Value>,
    pub fallback_policy: FallbackPolicy,
    pub max_cost_usd: Option<Decimal>,
    pub trace_id: String,
}
```

## 2. Provider Adapter

```rust
#[async_trait]
pub trait AiProviderAdapter: Send + Sync {
    fn provider_id(&self) -> &str;
    fn capabilities(&self, model_id: &str) -> ModelCapabilities;
    async fn execute(
        &self,
        request: &UnifiedAiTaskRequest,
        credential: &CredentialHandle,
    ) -> Result<AiResponseStream, ProviderError>;
    fn normalize_error(&self, status: u16, body: &str) -> ProviderError;
    async fn health(&self, timeout_ms: u64) -> ProviderHealth;
}
```

## 3. Null Provider

```rust
pub struct NullProvider;

#[async_trait]
impl AiProviderAdapter for NullProvider {
    // 返回结构化 unavailable，而不是让账务/UI 主流程崩溃
}
```

## 4. 错误模型

```rust
pub enum ProviderError {
    RateLimited { retry_after_ms: Option<u64> },
    AuthError,
    InvalidRequest(String),
    ContextLengthExceeded { max: u32, actual: u32 },
    UnsupportedCapability(String),
    ServerError(u16),
    NetworkError(String),
    PrivacyPolicyRejected,
}
```

策略：

- 可重试和可 Fallback 分开判断。
- 已开始流式输出后不透明重试。
- 高准确任务只有策略允许时才 Fallback。

## 5. Model Registry

```rust
pub struct ModelRegistryEntry {
    pub provider_id: String,
    pub model_id: String,
    pub exact_version: String,
    pub release_date: Option<NaiveDate>,
    pub source: String,
    pub license_name: Option<String>,
    pub license_version: Option<String>,
    pub commercial_use: ComplianceStatus,
    pub revenue_or_user_thresholds: Option<String>,
    pub saas_resale: ComplianceStatus,
    pub capabilities: ModelCapabilities,
    pub pricing: PricingVersion,
    pub privacy: PrivacyMetadata,
    pub status: ModelStatus,
}
```

## 6. 路由伪代码

```rust
pub async fn execute_task(req: UnifiedAiTaskRequest) -> Result<AiCandidate, AiGatewayError> {
    privacy_guard.validate_and_redact(&mut req)?;
    budget_guard.check(&req)?;

    let candidates = router.resolve(&req)?;
    let mut attempts = Vec::new();

    for target in candidates {
        if !circuit_breaker.allow(&target) { continue; }
        let credential = key_manager.pick(&target.provider_id)?;

        match call_with_pre_stream_retry(&target, &req, &credential).await {
            Ok(response) => {
                let usage = usage_extractor.extract(&response);
                let cost = cost_calculator.compute(&target, &usage);
                return persist_candidate_and_trace(req, target, response, usage, cost, attempts).await;
            }
            Err(err) => {
                attempts.push(trace_attempt(&target, &err));
                circuit_breaker.record(&target, &err);
                if !router.may_fallback(&req, &target, &err) { return Err(err.into()); }
            }
        }
    }

    Ok(AiCandidate::unavailable_or_null(attempts))
}
```

## 7. Trace 表设计示意

```sql
CREATE TABLE ai_request_traces (
  trace_id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL,
  task_type TEXT NOT NULL,
  model_alias TEXT NOT NULL,
  requested_quality TEXT NOT NULL,
  privacy_level TEXT NOT NULL,
  attempts_json TEXT NOT NULL,
  final_provider TEXT,
  final_model TEXT,
  final_model_version TEXT,
  fallback_triggered INTEGER NOT NULL,
  provisional INTEGER NOT NULL,
  prompt_tokens INTEGER,
  completion_tokens INTEGER,
  usage_estimated INTEGER NOT NULL,
  cost_decimal TEXT,
  latency_ms INTEGER,
  prompt_version TEXT,
  input_snapshot_hash TEXT,
  status TEXT NOT NULL,
  recorded_at TEXT NOT NULL
);
```

## 8. App 与 Hub 契约

```typescript
interface OptionalHubClient {
  discover(timeoutMs: number): Promise<HubStatus>;
  execute(request: VersionedHubRequest): Promise<VersionedHubResponse>;
}
```

- 请求/响应包含 protocol version。
- 不传领域数据库对象，使用稳定 DTO。
- Hub 返回永远是 Candidate，不是账务命令。

## 9. MarketDataProvider 参考

```typescript
interface MarketDataProvider {
  id: string;
  capabilities(): MarketDataCapabilities;
  getQuote(req: QuoteRequest): Promise<NormalizedQuote>;
  getHistory(req: HistoryRequest): Promise<NormalizedBar[]>;
  getFx(req: FxRequest): Promise<NormalizedFxRate>;
  getFundNav?(req: FundNavRequest): Promise<NormalizedFundNav>;
  health(): Promise<ProviderHealth>;
}
```

## 10. Connector 参考

```typescript
interface AccountConnector {
  discover(input: ConnectorInput): Promise<DiscoveryResult>;
  fetch(input: FetchInput): Promise<RawArtifact[]>;
  parse(raw: RawArtifact): Promise<ParsedCandidate[]>;
  normalize(parsed: ParsedCandidate[]): Promise<LedgerCandidate[]>;
  validate(candidates: LedgerCandidate[]): Promise<ValidationReport>;
}
```

Connector 不暴露 `commit()` 直接写账本；Commit 由统一 Import Application Service 在用户确认后执行。
