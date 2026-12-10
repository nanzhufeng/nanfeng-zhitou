# AI 与服务：2026-11-02 预设目录

本文记录 2026-11-02 的发布核对。现行预设采用 [MC-17](MASTER_CONTROL_PLAN.md#mc-17)。

2026-11-02 按南烛枫“全部更新到最新模型”更新。MC-17职责和授权边界不变；下表覆盖原历史表中的型号，源码新任务路由与设置预设一致。核验是公开目录证据，没有发付费推理或读取私人Key。

| 职责 | 当时型号 | OpenRouter ID | 原厂 ID |
|---|---|---|---|
| 资料处理 | DeepSeek V4.1 Flash 1017 | `deepseek/deepseek-v4.1-flash-1017` | `deepseek-flash` |
| 初步分析 | DeepSeek V4 Pro 0813 | `deepseek/deepseek-v4-pro-0813` | `deepseek-v4-pro` |
| 核心判断 | GPT-6.1 Sol | `openai/gpt-6.1-sol` | `gpt-6.1-sol` |
| 独立复核 | Claude Opus 5.5 | `anthropic/claude-opus-5.5` | `claude-opus-5-5` |
| 手动极致审查 | Claude Fable 5.1 | `anthropic/claude-fable-5.1` | `claude-fable-5-1` |
| 实时证据角色 | Grok 4.7 | `x-ai/grok-4.7` | `grok-4.7` |

[OpenAI当前目录](https://developers.openai.com/api/docs/models)、[Sol6.1](https://developers.openai.com/api/docs/models/gpt-6.1-sol)、[Claude当前目录](https://platform.claude.com/docs/en/models/overview)、[DeepSeek当前目录](https://api-docs.deepseek.com/quick_start/pricing/)、[Grok当前目录](https://docs.x.ai/developers/models)、[OpenRouter公开目录](https://openrouter.ai/api/v1/models)。公开原始GET和支持参数冻结于 `.runtime/research-data-path-20261102/thread30/handoff31/ai-model-evidence-20261102/`。

GPT-6 Astra为当前旗舰，但不是Sol家族的新版本，本次按既有职责更新Sol为6.1；不改成Terra或新增模型职责。DeepSeek当前表为Flash1017及Pro0813，没有V4.1-Pro；旧新闻临时重定向不能覆盖当前目录。OpenRouter的Claude点号与原厂连字符ID分别使用。

2026-11-02 构建的新任务默认使用本表。旧保存配置、自定义接口/模型、密钥引用、历史任务和旧回执原样保留；打开设置不触发写入。旧内置预设可显式“使用最新预设”后保存，只替换当前职责，复用原凭据。旧冻结模型身份不被重标为新生成。

当时 App 使用 Chat Completions JSON 候选协议：不带tools或强制工具调用；当前Sol/Claude不发送temperature；DeepSeek直连、OpenRouter Pro0813和Grok连接探测用max_tokens。公开目录确认支持该协议不证明本人账号可调用。Grok型号更新不等于Web/X搜索已接通。没有索Key、自动测试、付费推理、自动替换已保存配置或金融写入。
