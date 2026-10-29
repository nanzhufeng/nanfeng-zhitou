# 17｜南枫智投自有 AI Provider Framework 与 AI Hub 边界

## 1. 不可协商原则

| 原则 | 说明 |
|---|---|
| 自足性 | 南枫智投内置完整 Provider Framework，可无 Hub 独立配置和使用 AI |
| Hub 可选 | 南枫 AI Hub 只提供增强，缺席不影响核心或本地 AI |
| 单向依赖 | 只能 App 主动调用 Hub；Hub 不要求 App 改造领域核心 |
| AI 可为零 | AI 完全关闭时账本、持仓、估值记录、研究档案等 100% 可用 |
| 契约而非耦合 | App 与 Hub 只经版本化 API；不共享数据库、进程和内部类型 |
| 真相源在 App | Hub 不持有业务数据主副本，不写账务和正式投资判断 |

## 2. App 内最小 Provider 契约

至少提供：

```text
capabilities()
chat()/complete()
stream()
health()
embed()（可选）
```

必备 Provider 类型：

1. 至少一个云端 Provider Adapter。
2. 本地 Provider Adapter（Ollama/llama.cpp 等，第一版可处于未配置状态）。
3. Null Provider：合法终点，返回 unavailable，不抛破坏业务主流程的异常。
4. Optional Hub Provider：探测成功且协议兼容时才加入候选链。

## 3. 本地配置

- endpoint/base URL
- 模型/逻辑别名
- Keychain 引用
- 超时与重试
- 预算上限
- 数据隐私级别
- 是否允许 Fallback
- 高准确任务是否允许低端模型兜底

## 4. 降级链

建议不是全局固定，而按任务策略生成。默认发现顺序：

```text
显式 Hub 配置
→ 300ms 内本地发现（可关闭）
→ App 本地云 Provider
→ App 本地模型
→ Null Provider
```

Hub API 版本不兼容直接视为不可用；不要持续弹窗骚扰。

## 5. Hub 允许的增强

- 跨软件成本和配额聚合
- 更复杂的智能路由
- 共享版本化 Prompt 模板
- 跨软件语义检索
- 缓存/去重
- 统一可观测性

这些能力随时可以关闭或替换。

## 6. Hub 禁止行为

- 直接写 Position/Transaction/Valuation/Thesis。
- 把密钥只放 Hub 导致 App 无法独立调用。
- 要求 App 使用 Hub 内部数据库表或类型。
- 将跨软件共享记忆作为打开智投的前置条件。
- Hub 故障阻塞账务、导入或 UI。

## 7. 异步原则

AI 任务默认异步：

- 用户操作先写入本地正式非 AI 数据。
- AI 分析进入任务队列。
- 完成后通知并显示候选。
- 失败/超时不回滚用户的账务和日志操作。

## 8. 与南枫记和南枫知识库

三者各自拥有 Provider Framework。未来可通过 Hub 做可选聚合，但不存在“共享一个 Framework 才能运行”的依赖。
