# 个人 AI Hub 架构设计方案

下面从总体架构、模块划分、数据库设计、API 层设计、扩展路线五个维度给出一套可落地的设计方案。设计目标聚焦于：**本地优先（Local-First）、多 Provider 可插拔、RAG 知识库能力、Agent 工作流引擎、Windows/Mac 双端一致体验**。

---

## 一、总体架构

### 1.1 技术选型总览

| 层级 | 选型 | 理由 |
|---|---|---|
| 桌面壁 (Shell) | **Tauri 2.0**（Rust Core + WebView） | 比 Electron 体积小 10倍+，原生性能，天然支持 Win/Mac/Linux，Rust 侧可直接做本地加密、文件 IO、SQLite 访问 |
| 前端 UI | React + TypeScript + Zustand + TailwindCSS | 生态成熟，组件库丰富，方便做对话流、工作流可视化编辑器（如 React Flow） |
| 核心引擎 | Rust（Tauri Commands）+ 可选 Sidecar（Python） | Rust 处理主流程与存储；embedding/reranker 等重 ML 逻辑可用 Python sidecar（onnxruntime / sentence-transformers）或直接调用本地推理服务 |
| 关系型存储 | **SQLite**（sqlx） | 单文件、零运维、本地优先的事实标准 |
| 向量存储 | **sqlite-vec** 或嵌入式 **LanceDB** | 无需额外进程，随应用打包，支持 ANN 检索 |
| 密钥/凭据 | OS Keychain（macOS Keychain / Windows Credential Manager）via `keyring` crate | API Key 绝不落地为明文 |
| 本地模型（可选） | Ollama / llama.cpp 集成 | 支持完全离线场景，作为 Provider 之一 |

### 1.2 架构分层图

```mermaid
graph TB
    subgraph "客户端 (Tauri App - Win/Mac)"
        UI[前端 UI 层<br/>Chat / KB / Agent Studio / Settings]
        IPC[Tauri IPC Bridge]
    end

    subgraph "本地核心引擎 (Rust Core)"
        APP[应用服务层<br/>ConversationService / KBService / AgentService]
        GW[Provider Gateway<br/>统一 LLM 调用抽象]
        RAG[RAG Pipeline<br/>切片/嵌入/检索/重排]
        WF[Workflow Engine<br/>DAG 执行器]
        TOOL[Tool/Plugin Runtime<br/>Function Calling 沙箱]
        SEC[Secret Manager<br/>OS Keychain]
    end

    subgraph "本地存储层"
        SQLITE[(SQLite<br/>会话/配置/元数据)]
        VEC[(Vector Store<br/>sqlite-vec/LanceDB)]
        FS[(本地文件系统<br/>原始文档/附件/日志)]
    end

    subgraph "外部 Provider（按需联网）"
        OR[OpenRouter]
        OAI[OpenAI]
        ANT[Anthropic]
        DS[DeepSeek]
        LOCAL[本地模型<br/>Ollama/llama.cpp]
    end

    UI --> IPC --> APP
    APP --> GW --> OR & OAI & ANT & DS & LOCAL
    APP --> RAG --> VEC
    APP --> WF --> GW
    WF --> TOOL
    APP --> SQLITE
    RAG --> FS
    SEC -.加密密钥.-> GW
```

### 1.3 核心设计原则

1. **本地优先**：默认所有数据（会话、知识库、Embedding）存储在本地，无网络也可查看历史/检索知识库；仅"生成回复"这一步依赖联网调用远程 Provider（本地模型模式下可完全离线）。
2. **Provider 无关（Provider-Agnostic）**：业务层只面向统一的 `ChatMessage`/`ChatCompletionRequest` 抽象，通过 Adapter 模式对接各家差异化 API。
3. **可组合（Composable）**：知识库检索、工具调用、多轮对话本质上都是 Agent Workflow 的节点，Chat 只是"单节点工作流"的特例，架构上复用同一套执行引擎。
4. **安全边界清晰**：密钥仅存 OS Keychain；Tool/Plugin 在受限的沙箱（如 WASM 或子进程 + 权限白名单）中执行，防止本地文件/命令被滥用。

---

## 二、模块划分

<details>
<summary><b>1. Provider Gateway（多模型接入层）—— 核心难点模块</b></summary>

**职责**：屏蔽 OpenAI / Anthropic / DeepSeek / OpenRouter 在请求体、流式协议、Function Calling 格式上的差异。

```
ProviderGateway
├── ProviderAdapter (trait/interface)
│   ├── OpenAIAdapter        // OpenAI + DeepSeek（大部分兼容 OpenAI 协议）
│   ├── AnthropicAdapter     // messages API，system 独立字段，tool_use 格式不同
│   ├── OpenRouterAdapter    // OpenAI 协议 + 路由/费用头信息
│   └── LocalModelAdapter    // Ollama REST / llama.cpp server
├── UnifiedRequest / UnifiedResponse   // 内部统一 Schema
├── StreamNormalizer          // 把 SSE/NDJSON 统一转成内部事件流
├── RateLimiter / RetryPolicy
├── CostEstimator             // 按 token 单价估算费用（本地维护价目表）
└── ModelCapabilityRegistry   // 记录每个模型：上下文长度/是否支持视觉/工具调用/JSON Mode
```

**关键抽象接口示例**：

```typescript
interface ChatProviderAdapter {
  streamChat(req: UnifiedChatRequest): AsyncIterable<UnifiedChatChunk>;
  listModels(): Promise<ModelInfo[]>;
  supportsTools(modelId: string): boolean;
  countTokens(messages: UnifiedMessage[], modelId: string): number;
}
```

</details>

<details>
<summary><b>2. 会话管理模块（Conversation Module）</b></summary>

- 多会话、多分支（支持"重新生成/编辑消息后产生分支"，类似 Git 分叉）
- 上下文窗口管理：自动截断/摘要压缩策略（超出窗口时触发"滑动窗口 + 历史摘要"）
- 消息级元数据：所用模型、token 消耗、耗时、引用的知识库片段
</details>

<details>
<summary><b>3. 知识库模块（Knowledge Base / RAG）</b></summary>

```
KnowledgeBaseModule
├── DocumentIngestion
│   ├── Loaders: PDF / Markdown / Word /网页 / 代码库 / Notion导出
│   └── Chunker: 按语义/固定窗口/递归标题切分
├── EmbeddingService
│   ├── 远程 Embedding（OpenAI text-embedding-3 / Voyage）
│   └── 本地 Embedding（bge-small/gte 通过 ONNX Runtime，离线可用）
├── VectorIndex (sqlite-vec / LanceDB)
├── Retriever
│   ├── 向量检索（相似度）
│   ├── 关键词检索（BM25，用 SQLite FTS5）
│   └── Hybrid + Rerank（可选调用本地/远程 rerank 模型）
└── KBBinding：将某个知识库挂载到具体会话或 Agent
```

**设计要点**：Embedding 模型与知识库是**强绑定**关系（换 Embedding 模型必须重建索引），需在元数据中记录 `embedding_model_id` 以防混用导致检索失效。
</details>

<details>
<summary><b>4. Agent 工作流引擎（Workflow Engine）</b></summary>

采用 **DAG（有向无环图）+ 节点插件化** 设计，类似 LangGraph/n8n 思路，但本地执行：

```
节点类型：
- InputNode         用户输入/触发器（手动、定时、文件监听）
- LLMNode           调用 Provider Gateway
- RetrievalNode      调用 KB 检索
- ToolNode          调用外部工具（Web搜索、代码执行、文件读写、Shell）
- ConditionNode      基于表达式/LLM判断分支
- LoopNode           循环处理（如批量文档处理）
- HumanApprovalNode  需人工确认后继续（本地安全阀）
- OutputNode         结果落盘/回写会话
```

执行引擎负责：拓扑排序、并行调度、状态持久化（可中断续跑）、失败重试、执行日志追踪（每个节点的输入/输出快照，便于调试）。

**工作流定义采用 JSON/YAML（可导入导出、可版本控制）**，前端提供可视化编辑器（React Flow）。
</details>

<details>
<summary><b>5. 工具/插件运行时（Tool Runtime）</b></summary>

- 内置工具：Web 搜索、本地文件读写、Shell 命令（默认关闭，需用户显式授权）、代码执行（隔离的 Python/Node 子进程）
- 插件协议：基于 JSON Schema 描述 `name/description/parameters`，与 OpenAI/Anthropic Function Calling 格式对齐
- 沙箱策略：文件访问限定在用户指定目录白名单；Shell/代码执行默认走受限子进程 + 超时 + 资源限制
</details>

<details>
<summary><b>6. 配置与安全模块（Settings & Secret Manager）</b></summary>

- API Key 通过 OS Keychain 存取，SQLite 中只存"是否已配置"的标记和非敏感元数据
- 支持按 Provider/模型设置默认参数（temperature、max_tokens、系统提示词模板）
- 本地"预算护栏"：设置每日/每月费用上限，超限自动降级或提醒
</details>

<details>
<summary><b>7. 同步与备份模块（预留，Phase 5+）</b></summary>

- 本地优先前提下，提供可选的端到端加密备份到用户自己的云盘（iCloud/OneDrive目录）或自建 S3
- 采用 CRDT 或简单的"整库快照 + 增量 WAL"方案，避免设计成本过高的实时多端同步
</details>

---

## 三、数据库设计（SQLite 主库 + 向量库）

### 3.1 ER 关系概览

```mermaid
erDiagram
    PROVIDERS ||--o{ MODELS : has
    CONVERSATIONS ||--o{ MESSAGES : contains
    CONVERSATIONS }o--o{ KNOWLEDGE_BASES : binds
    KNOWLEDGE_BASES ||--o{ DOCUMENTS : contains
    DOCUMENTS ||--o{ DOCUMENT_CHUNKS : splits_into
    DOCUMENT_CHUNKS ||--|| VECTOR_INDEX : embeds_to
    AGENTS ||--o{ WORKFLOWS : defines
    WORKFLOWS ||--o{ WORKFLOW_NODES : composed_of
    WORKFLOWS ||--o{ WORKFLOW_RUNS : executes
    WORKFLOW_RUNS ||--o{ WORKFLOW_RUN_LOGS : logs
    MESSAGES }o--o{ DOCUMENT_CHUNKS : cites
```

### 3.2 核心表结构

<details>
<summary><b>基础对话相关表</b></summary>

```sql
-- Provider 配置（不存明文密钥，仅存元数据）
CREATE TABLE providers (
    id TEXT PRIMARY KEY,               -- 'openai' | 'anthropic' | 'deepseek' | 'openrouter' | 'local'
    display_name TEXT NOT NULL,
    base_url TEXT,                     -- 支持自定义/代理地址
    key_ref TEXT,                      -- OS Keychain 中的引用键，非密钥本身
    is_enabled BOOLEAN DEFAULT 1,
    extra_config JSON,                 -- 各Provider特有配置
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE models (
    id TEXT PRIMARY KEY,               -- 'gpt-4o' / 'claude-3-7-sonnet' / 'deepseek-chat'
    provider_id TEXT REFERENCES providers(id),
    context_window INTEGER,
    supports_tools BOOLEAN DEFAULT 0,
    supports_vision BOOLEAN DEFAULT 0,
    input_price_per_1k REAL,
    output_price_per_1k REAL,
    is_favorite BOOLEAN DEFAULT 0
);

CREATE TABLE conversations (
    id TEXT PRIMARY KEY,
    title TEXT,
    default_model_id TEXT REFERENCES models(id),
    system_prompt TEXT,
    kb_ids JSON,                       -- 绑定的知识库ID列表
    is_pinned BOOLEAN DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME
);

CREATE TABLE messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT REFERENCES conversations(id),
    parent_message_id TEXT,            -- 支持分支/编辑重新生成
    role TEXT CHECK(role IN ('system','user','assistant','tool')),
    content TEXT,
    model_id TEXT REFERENCES models(id),
    token_usage JSON,                  -- {prompt, completion, total}
    cited_chunk_ids JSON,              -- 引用的知识库片段ID
    tool_calls JSON,
    latency_ms INTEGER,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```
</details>

<details>
<summary><b>知识库相关表</b></summary>

```sql
CREATE TABLE knowledge_bases (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    embedding_model_id TEXT,           -- 强绑定，防止混用索引
    chunk_size INTEGER DEFAULT 512,
    chunk_overlap INTEGER DEFAULT 50,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE documents (
    id TEXT PRIMARY KEY,
    kb_id TEXT REFERENCES knowledge_bases(id),
    source_path TEXT,                  -- 原始文件本地路径
    source_type TEXT,                  -- pdf/markdown/web/code
    hash TEXT,                         -- 内容哈希，用于增量更新检测
    status TEXT CHECK(status IN ('pending','indexing','ready','failed')),
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE document_chunks (
    id TEXT PRIMARY KEY,
    document_id TEXT REFERENCES documents(id),
    kb_id TEXT REFERENCES knowledge_bases(id),
    chunk_index INTEGER,
    content TEXT,
    metadata JSON,                     -- 页码/标题层级等
    vector_row_id INTEGER              -- 关联向量库中的行
);

-- FTS5 全文索引，用于 Hybrid 检索的关键词部分
CREATE VIRTUAL TABLE document_chunks_fts USING fts5(content, content=document_chunks, content_rowid=rowid);
```

**向量库（sqlite-vec 扩展示例）**：
```sql
CREATE VIRTUAL TABLE vector_index USING vec0(
    embedding FLOAT[768]              -- 维度根据 embedding 模型确定
);
```
</details>

<details>
<summary><b>Agent 工作流相关表</b></summary>

```sql
CREATE TABLE agents (
    id TEXT PRIMARY KEY,
    name TEXT,
    description TEXT,
    default_workflow_id TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE workflows (
    id TEXT PRIMARY KEY,
    agent_id TEXT REFERENCES agents(id),
    version INTEGER DEFAULT 1,
    graph_json JSON NOT NULL,          -- 完整DAG定义：nodes + edges
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE workflow_runs (
    id TEXT PRIMARY KEY,
    workflow_id TEXT REFERENCES workflows(id),
    status TEXT CHECK(status IN ('running','success','failed','paused')),
    input_payload JSON,
    output_payload JSON,
    started_at DATETIME,
    finished_at DATETIME
);

CREATE TABLE workflow_run_logs (
    id TEXT PRIMARY KEY,
    run_id TEXT REFERENCES workflow_runs(id),
    node_id TEXT,
    input_snapshot JSON,
    output_snapshot JSON,
    error TEXT,
    duration_ms INTEGER,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE tools (
    id TEXT PRIMARY KEY,
    name TEXT,
    schema_json JSON,                  -- JSON Schema 描述参数
    handler_type TEXT,                 -- 'builtin' | 'shell' | 'wasm' | 'http'
    permission_scope JSON               -- 授权范围，如文件路径白名单
);
```
</details>

---

## 四、API 层设计

由于是本地优先的桌面应用，API 层实际上分为两层：**内部 IPC API（前端 ↔ Rust Core）** 与 **外部 Provider 调用协议适配**。同时预留 **本地 HTTP Server 模式**，为未来"局域网/多设备访问"打基础。

### 4.1 内部 IPC API（Tauri Commands）

采用命名空间化的 Command 设计，前端通过统一的 `invoke()` 调用：

```typescript
// 会话相关
invoke('conversation.create', { title, modelId, kbIds })
invoke('conversation.sendMessage', { conversationId, content, stream: true })
// 返回：Tauri Event 流 'chat://stream/{messageId}' 推送增量 token

// 知识库相关
invoke('kb.createKnowledgeBase', { name, embeddingModelId })
invoke('kb.ingestDocument', { kbId, filePath })
invoke('kb.query', { kbId, query, topK: 5, hybrid: true })

// Agent/工作流相关
invoke('workflow.create', { graphJson })
invoke('workflow.run', { workflowId, input })
invoke('workflow.getRunStatus', { runId })

// Provider/设置相关
invoke('provider.setApiKey', { providerId, apiKey })   // 内部写入 Keychain
invoke('provider.listModels', { providerId })
invoke('settings.setBudgetLimit', { monthlyLimitUsd })
```

**流式响应统一走事件通道**（而非命令返回值），前端订阅：

```typescript
listen(`chat://stream/${messageId}`, (event) => {
  // event.payload: { delta: string, done: boolean, usage?: TokenUsage }
});
```

### 4.2 统一的 Provider 调用协议（内部抽象层）

这是整个系统解耦的关键，所有上层模块（Chat/Agent/Workflow）都只面向这一份 Schema：

```typescript
interface UnifiedChatRequest {
  modelId: string;
  messages: { role: 'system'|'user'|'assistant'|'tool'; content: string | ContentPart[] }[];
  tools?: ToolDefinition[];
  temperature?: number;
  maxTokens?: number;
  stream: boolean;
}

interface UnifiedChatChunk {
  deltaContent?: string;
  toolCallDelta?: ToolCallDelta;
  finishReason?: 'stop' | 'tool_calls' | 'length' | 'error';
  usage?: { promptTokens: number; completionTokens: number };
}
```

各 Adapter 内部完成映射，例如：

| 差异点 | OpenAI/DeepSeek/OpenRouter | Anthropic |
|---|---|---|
| System 消息 | 放在 messages 数组里 | 独立的 `system` 顶层字段 |
| 流式协议 | SSE `data: {...}` | SSE 但事件类型更细（`content_block_delta` 等） |
| 工具调用返回 | `tool_calls` 数组 | `tool_use` content block |
| 多模态输入 | `image_url` | `image` + base64/`source` |

### 4.3 本地 HTTP Server 模式（可选，为扩展预留）

在设置中可选择性开启一个 `127.0.0.1:PORT` 的本地服务，暴露 **OpenAI 兼容的 REST API**，好处：

- 可让本地其他工具（如 VSCode 插件、Raycast、脚本）复用你配置好的多 Provider 网关
- 天然为未来"局域网内其他设备访问"打基础

```
POST /v1/chat/completions        # OpenAI 兼容格式，内部路由到实际选定的 Provider
GET  /v1/models
POST /v1/kb/{kbId}/query
POST /v1/workflows/{id}/run
```

默认只监听 localhost，不做公网暴露；如需局域网访问需用户显式开启并设置访问 Token。

---

## 五、后续扩展路线（Roadmap）

| 阶段 | 目标 | 关键交付 |
|---|---|---|
| **Phase 1（MVP）** | 打通多 Provider 聊天 | Tauri 客户端骨架、Provider Gateway（4家）、基础会话管理、Keychain 密钥管理 |
| **Phase 2** | 知识库/RAG | 文档导入、Chunking、本地+远程 Embedding、Hybrid 检索、引用高亮 |
| **Phase 3** | Agent 工作流 | DAG 执行引擎、可视化编辑器（React Flow）、内置工具（Web搜索/文件/代码执行） |
| **Phase 4** | 本地模型与离线能力 | Ollama/llama.cpp 集成作为 Provider、离线 Embedding 模型、完全断网可用模式 |
| **Phase 5** | 插件生态 | 开放 Tool/Plugin SDK（WASM 沙箱）、社区工具市场、Agent 模板市场 |
| **Phase 6** | 多端同步 | 端到端加密备份/同步（自建 S3 或用户云盘目录）、跨设备会话延续 |
| **Phase 7** | 协作与团队版 | 共享知识库、团队 Agent、自托管 Server 模式（把本地 Core 部署为团队内网服务） |
| **Phase 8** | 移动端伴侣应用 | iOS/Android 轻客户端，通过本地 HTTP Server 或加密同步访问桌面端数据 |

### 扩展设计上的前瞻考量

- **Provider Gateway 与 Workflow Engine 从第一天就解耦**，即使 MVP 阶段只做 Chat，也要按"Chat = 单节点 Workflow"的心智模型实现，避免 Phase 3 时推倒重来。
- **知识库的 Embedding 模型版本化**从 Phase 2 起就要做好（`embedding_model_id` 字段），否则后续升级 Embedding 模型会导致存量知识库全部失效。
- **本地优先 ≠ 拒绝云端**，架构上所有"云"能力（同步、协作、市场）都设计为**可选的增强层**，核心可用性永远不依赖它们。

---

如果需要，我可以针对某一模块（例如 **Provider Gateway 的具体 Rust trait 设计**，或 **Agent Workflow 的 DAG 执行器伪代码**，或 **知识库的 Hybrid Retrieval 打分算法**）进一步深入展开详细设计。