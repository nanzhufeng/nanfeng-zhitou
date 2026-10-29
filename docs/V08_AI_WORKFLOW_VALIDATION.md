# V08 本地 AI 主判断链验证

2026-09-03。对应 MC-07/13、ADR-041。本次实现持久化任务 → 固定角色阶段 → attempt → 校验候选/费用 → 人工候选审阅的本地最小闭环。**全部执行是合成生命周期模拟，没有真实 API 请求、密钥读取、网络、GUI、同步或 AI 正式写权限。**

## 路由与冻结

模型职责和顺序仍由 `core/ai_routing` 的 FrozenPlan/route 唯一拥有，权威需求是 AI_ROUTING_OVERRIDE_20260902.md。本轮不另建排名或 fallback 表，也不修改原路由 SQL。

- 可选 P0 是 DeepSeek V4 Flash，仅接受资料摘要/提取类型候选；结构化输入已准备时可明确省略 P0。
- AUTO 日常为 Pro，标准为 Pro → Sol；高风险触发使用 Sol → Opus，不强制重复 Pro。P0 不计为判断模型。
- 手动快速 Pro、标准 Sol、深度 Sol → Opus、极致 Opus → Fable；Fable 只能出现在手动极致。手动快速/标准带风险仍保留原付费链，但标明独立复核未完成，不能把其候选接受为已完成规定审阅。
- Sol 不可用保留 PreliminaryOnly/PendingCoreJudgment；Opus 不可用保留 PendingIndependentReview；极致复核不可用保留 PendingExtremeReview。不自动顶替、投票、平均或增加调用。

FrozenTask 固定 owner/catalog/entity、目的、模式/风险、政策版本、阶段 ID、实际 provider/endpoint/model_id 占位、Evidence ID/完整指纹与截止、Prompt/Schema/隐私/预算/价格版本、每阶段预留预算及总预算。旧 FrozenPlan 的供应商摘要须与新绑定一致；API 显示名不作为可调用凭证。

ProviderBinding 只有 Unconfigured/UnverifiedPlaceholder，两者都不表示可调用。测试端点使用保留的 example.invalid 域名、明确 synthetic provider 和占位 model_id；不存 Key 或凭据引用，不把 Codex 订阅当 API 权限。端点拒绝内嵌身份、查询串和控制字符。

输入冻结到同一实体的研究 Evidence/原报道；隐私范围只允许公共 Evidence 或显式允许的私人研究类别，`local_only` 必须为 true。本轮没有私人数据出站、脱敏适配器或原始账单输入接口。可选绑定已人工发布的确定性估值快照：重算验证、来源覆盖及存储中的正式版本一致才可接受。每阶段的输入指纹同时绑定完整冻结源、可选计算快照和此前成功候选，独立复核不以 Sol 摘要替代原始依据。

设置改变、新材料或模型目录更新不修改既有任务；新研究事实也不使冻结任务悄悄换输入。如需新资料，应创建新任务。原来源被篡改会使重放拒绝，不能重用旧缓存掩盖。

## attempt、阶段与恢复语义

开始 attempt 先持久化阶段、序号、独立请求 ID、绑定、预留预算、完整输入指纹和时间。本地开始回执不是供应商已收到请求或可以重复发送的证明。本模块没有网络 dispatcher，`real_api_called=false`。

未决开始记录在重启后显示 ResultUnknown，不能跳到下一角色、盲目新建请求或重跑全部阶段。相同开始命令只能读回既有 attempt。超时/结果不明先记录 ResultUnknown；重试需要所属 Human 明确接受可能重复计费，并使用新 request_id，但模型、角色、输入版本和预算仍受原任务约束。未核实费用仍阻止重试。

结束记录保存原始响应字节、实际回报绑定、状态、输入指纹、输入/输出/cache 用量、reported/estimated/unknown、耗时、费用与价格版本。结构错误、角色错误、未冻结引用或绑定不符会记录 InvalidOutput 和费用，不能丢掉收费记录后直接重试。

成功响应经确定性校验后，在**同一个事务**保存 AttemptFinished 和 StageResult；中间崩溃二者一起回滚，下一阶段只消费已持久化且可重放的 StageResult。若底层被篡改为只有成功完成记录却无候选，历史/审计/缓存读取均拒绝。

## 候选校验与人工边界

候选按冻结 Schema 解析，拒绝未知字段。P0/实时证据角色只允许 EvidenceSummary，Pro/Sol 为 Analysis，Opus/Fable 为独立 Review。分析候选须含反方观点和失效条件；引用须属于冻结输入，不能凭显示标题换一份来源。

Review 必须具有同意项、争议项、遗漏风险、数字修改建议、最终置信度解释五类字段。争议原样保存，没有自动消歧；置信度解释不宣称统计校准概率。结构化 NumericClaim 要有单位、引用和位于 Evidence 指定原文范围内的数字摘录；未定位的结构化数字校验失败。自由文本仍是未经语义事实核验的模型候选，不宣称已经通过 NLP 验真或投资有效性审查。

人工入口仅允许接受候选、拒绝或要求补证据。接受候选记录不创建正式 Thesis、估值版本或交易；`formal_write_allowed=false`。人工审阅绑定当前完整历史指纹，防止拿旧审阅覆盖新输入。AI actor 被存储入口拒绝。当前 actor 仍是本地可信用例输入，真实登录/权限集成尚未完成。

## 费用与预算

所有费用归同一任务预算。开始前检查已有已知费用加本阶段预留是否超限，预留不足返回 PausedBudget，不删必需阶段或换模型。失败、无效输出及重试费用同样累计。

Unknown 是独立费用状态，报告显示未知 attempt 清单和 `remaining_budget=null`；已知费用小计为零不代表未知费用为零。成功阶段费用未知时，候选保留，任务进入 CostUnknown。必须经 Human 根据明确来源补充 reported/estimated 费用后才可继续；该记录追加，不覆盖原 Unknown 记录。estimated 与 reported 分层保存，币种/价格版本须匹配冻结任务。测试费用均为合成回执，未核验供应商定价，也未实现实时 token 计价或日/月全局预算聚合。

## 存储、审计与实际验证

Schema 38 `ai_workflow_facts` 保存任务、开始、完成、阶段候选、重试授权、费用确认、候选审阅和取消事实；拒绝 UPDATE/DELETE/REPLACE、冲突 ID、请求或阶段去重键。Schema 39 保存可重放只读报告。完整源历史、规范字节、索引字段、哈希与程序重放同时校验；仅重算伪造数据自身哈希不足以通过。

audit v38/v39 与恢复门禁验证任务/attempt/候选引用及原子阶段；恢复写新目标，原始输入不覆盖。陈旧缓存/伪造报告/伪造候选在创建恢复目标前拒绝；可重建合法事实的缓存，不能拿缓存修复损坏事实。历史 SQL 1–37、Bible、AI 路由决策和总控正文不变，38/39 尚未加入产品壳层迁移。

| 验证面 | 实际范围 |
|---|---|
| 首个红灯 | 首个工作流生命周期合同因 ai_workflow 模块缺失编译失败，实现后通过 |
| core | 8 项：阶段先持久化、费用未知/预算、未决重试、Schema/角色/引用/数字、路由不可用、人工边界、冻结重放、手动极致五类审查 |
| storage | 5 项：真实临时 SQLCipher 库的完整链/幂等、未决禁止跳步、费用确认 actor、设置/新证据隔离、不可变与伪造拒绝 |
| 新增恢复 | 6 项：v38/v39 同审计恢复、未决尝试恢复禁止盲重试、陈旧缓存/伪造缓存/伪造候选拒绝 |
| 独立进程 | 1 项：241–251 覆盖任务/开始/完成与候选之间/事务提交前/人工审阅/缓存 INSERT 与 UPDATE 的回滚、读回及幂等 |
| 全回归与静态检查 | core/storage 默认特性离线 **252 项通过、0 失败、0 ignored**，新增 20 项包含在总数内；串行执行无 VirtualLock 告警。Clippy all-targets -D warnings、fmt、最终 diff 检查通过 |

证据位于忽略目录 `.runtime/validation/v08-ai-workflow/`；使用项目 `scripts/cargo.ps1` 离线运行 core/storage 默认特性测试、all-targets Clippy -D warnings、fmt 和 diff 检查。未启用 platform-credential-tests，不计入本次通过数。全局 context gate 缺少 codex_thread_token_audit.py 的阻断单独记录。

## 构建缓存空间事件

C 盘约剩 70 MB 时，MSVC 明确报 LNK1180 磁盘不足及相关 PDB 错误，属于构建环境阻断。用户随后授权只迁移本项目可重建 Rust 缓存。原 target 共 165,615 文件、106,506,051,987 字节，完整复制到 `D:\CodexBuildCache\nanfeng-zhitou-target`，文件数/总字节及抽样 SHA-256 一致。

`scripts/cargo.ps1` 读取可选的本机忽略配置 `.runtime/build-cache.json`，在未显式设置 CARGO_TARGET_DIR 时指向该项目专属目录，并在结束后恢复原进程环境。其他电脑无配置时保持原行为，不把 D 盘绝对路径提交成通用设置。源码、文档、.runtime 私有输入、凭据与用户数据均未迁移。

D 盘缓存已完成存储测试。随后删除原 target 的操作被自动审批审查以 `blocked by policy` 拒绝，**旧 C 盘缓存仍保留，未声称释放磁盘空间，也未绕过审批重试清理**。新缓存继续完成验证；后续清理须经允许的操作途径处理。复制、空间与验证证据见 cache-copy.json、cache-migration.json、storage.log；复制日志另在 D:\CodexBuildCache\nanfeng-zhitou-copy.log。

V08 整体仍未放行：真实 API ID/权限/端点/价格、供应商幂等与状态查询、真实登录、生产调度器/超时策略、出站隐私脱敏、必要模型质量评测、GUI 真实路径尚未实现。重试授权和已知费用不会证明供应商天然恰好一次；后续真实连接器必须另做授权与验收。
