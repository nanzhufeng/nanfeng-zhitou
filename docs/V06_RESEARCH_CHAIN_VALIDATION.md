# V06 本地研究证据链验证

2026-09-03。对应 MC-06/12/13、ADR-039。本次完成 Evidence → Thesis 候选 → 人工正式版本 → 决策快照的本地最小闭环。只用合成原文、临时 SQLCipher 库和独立本地进程；没有网络/API/AI 调用/GUI、真实资料或账本写入，未做 V07 估值和 V08 路由执行。

## 所有权与数据合同

| 入口 | 唯一所有者 | 本轮结果 |
|---|---|---|
| 原报道与 Evidence | core/research；storage::{save_original,save_evidence,load_fact} | 原文、来源、时间、实体、定位与哈希不可变 |
| Thesis 候选 | core::ThesisCandidate；storage::save_candidate | AI/Human 作者区分，Evidence ID/指纹冻结 |
| 人工正式版本 | core::prepare_publication；storage::publish | Human owner、候选/审阅指纹、当前正式父版本门禁 |
| 决策快照 | storage::save_decision | Human owner，Plan/Decision/ExecutionFact 分开，固定正式版本引用 |
| 只读研究报告 | storage::{refresh_report,load_report} | 确定版本、证据分类/独立来源数、待评估和快照；完整输入重放 |
| 审计/备份恢复 | events::audit_cash_store + VerifiedCashBackup | v34/v35 历史重放、恢复一致与创建目标前拒绝 |

OriginalReport 保存声明的原报道 URL/原始档案引用、发布日期、采集时间、完整字节与 SHA-256。ResearchEvidence 另保留转载/摘取来源、标题、作者、发布日期、采集时间、适用起止、owner/catalog/entity、原文标注及有效字节范围、完整原件哈希、提取方式和可选模型/Prompt 版本。ModelInference 或 ModelExtraction 必须带模型来源信息；PublicFact、AuthorOpinion、ModelInference 不混同。原件和研究记录只在本地保存，URI 不触发联网或打开外部文件。

转载必须引用已经保存的 OriginalReport；独立报道按其 canonical_source 分组。原报道字节相同，不能通过换 ID/URL 再建一个独立根。黄金例为同根的三个来源：公共事实支持、作者观点反证、模型推断中性，保存 3 条链接，但只有 1 个独立报道。该关联来自明确的合成/人工来源声明，本次没有核实真实报道归属或事实真伪。

support/counter/neutral 由 ThesisEvidence 关联保存，不作为 Evidence 固有立场。候选必含标题/正文/时间范围、价值驱动、假设、风险、失效条件、催化剂、监测指标和有序唯一的 Evidence 完整指纹。正式发布复制候选并冻结 Evidence 与原报道集合的指纹，保存确认人、理由、时间和分支版本号。

## 发布与追加规则

- AI 可形成带模型/Prompt 版本的候选；publish 和 save_decision 的独立 Actor 参数必须为对应 owner 的 Human。不能把 AI 候选直接保存成正式发布；当前是本地可信调用边界，未声称完成真实登录/UI 认证。
- 发布命令同时绑定候选指纹、当前全部审阅输入指纹及当前分支正式父版本。新信息或其他研究事实到达后旧审阅失效；正式父版本变化后旧候选不能再发布为当前下一版。
- 每个分支的正式版本单调递增；完整等价发布命令重试返回原记录。新版本保留旧版本，旧决策继续引用原版本。不同分支不自动合并。
- Evidence 纠错通过新的 supersedes 引用追加；新证据或新修订只进入最新正式版本之外的待评估列表，不修改已发布理由。候选尚未发布、证据尚未采纳的状态都保留。
- 研究记录按作用域追加顺序重放，记录时间不倒退；来源发布日期和适用区间保持独立。审计回放当时的发布输入，后续事实不反向使旧发布变成另一版本。
- 决策快照区分计划、决定、执行事实声明，保存理由、声明背景、正式 Thesis ID/指纹和记录者；ExecutionFact 另需同实体 PublicFact Evidence 绑定。它不创建交易或证明交收完成，当前未对接交易仓库核验；背景为声明原文，不伪造当时持仓/估值。

## 存储与报告

Schema 34 的 research_facts 以 seq 记录五种不可变事实：Original/Evidence/Candidate/Publication/Decision。ID、作用域和类型内去重键受唯一约束；UPDATE/DELETE/REPLACE（包括 seq/ID 冲突）拒绝。读取校验索引字段、原文/事实哈希、规范 JSON、证券身份和整条前置引用链。

Schema 35 的 research_report_cache 是可重建数据，绑定完整请求、当前作用域全部研究事实、身份目录和算法版本。load 校验请求键/原字节、报告哈希/规范编码以及完整重算结果；新证据即使不改变正式 Thesis，也会使旧缓存失效。refresh 在一个 IMMEDIATE 事务内读取与写缓存；读取在单个只读事务内完成。缓存刷新只写一条缓存，不写交易、持仓或现金。

报告保留所有确定的正式版本、最新正式版本、尚未发布候选、待评估 Evidence、证据三类性质和独立来源数、按确定版本绑定的决策。显式 as_of 截点支持读取当时可见的记录；报告最新版本不代表自动验证了投资假设或失效条件。

audit v34 保存全部研究事实的顺序与审阅链，v35 加入重算验证后的报告。恢复只发布审计与冻结来源一致的新目标；陈旧缓存、伪造报告及即使重新计算哈希的原报道元数据篡改，均在创建目标前拒绝。合法事实上的陈旧/伪造缓存可显式 refresh 重建；损坏原始事实不能用缓存修复。

## 实际验证

| 验证面 | 结果 |
|---|---|
| 红灯 | 首个 AI 不可发布/新证据不改正式版本合同因 core 模块缺失编译失败；落地后同合同通过 |
| core/research_contract | 7 项通过：来源/定位/时间/哈希/模型字段、转载计数/三类性质与倾向、AI 门禁、过期审阅/版本保真、三个决策阶段、历史截点及冻结输入篡改 |
| storage/research_contract | 5 项通过：真实 SQLCipher 临时库、不可变/幂等、人工发布与决策门禁、缓存失效、原文元数据/锚点/规范编码/报告伪造拒绝、零金融事实写入 |
| cash_recovery_contract 新增部分 | 5 项通过：v34 研究事实和 v35 报告完整恢复；陈旧报告、重算哈希伪造、原报道元数据篡改在新目标前拒绝 |
| research_process_contract | 1 项通过，多次独立进程：Evidence 221/222、发布 223/224、缓存 225/226、决策 227/228 的提交前回滚/提交后读回；已有缓存 UPDATE 回滚和事实重试幂等亦通过 |
| 完整 core/storage 默认特性回归 | **214 项通过、0 失败、0 ignored**；新增 18 项包含在该总数内。未启用 platform-credential-tests，受特性门禁的测试不计入本次 |
| 最终修订回归 | 同原文只更正标题的追加修订曾返回 Conflict；修订去重键绑定 supersedes 父版本后，core 与 SQLCipher 合同通过，并重新完成完整回归 |
| 编译与静态检查 | storage 离线 check、core/storage 测试和 probe 编译通过；Clippy all-targets -D warnings、cargo fmt --all --check 通过 |
| 文档/范围 | Git diff --check、文档引用/断言、历史 SQL/Bible/总控不变检查；没有 V07/V08 或产品构建/设备/发布证据 |

最终完整回归串行运行，没有 SQLCipher VirtualLock 告警。未关闭加密/HMAC/密码内存保护。

## 复跑与证据

继续使用项目唯一 target 缓存：

```powershell
$env:RUST_TEST_THREADS = '1'
& ./scripts/cargo.ps1 @('test', '--offline', '-p', 'nanfeng-core', '-p', 'nanfeng-storage')
& ./scripts/cargo.ps1 @('clippy', '--offline', '-p', 'nanfeng-core', '-p', 'nanfeng-storage', '--all-targets', '--', '-D', 'warnings')
cargo fmt --all --check
```

本地日志在 `.runtime/validation/v06-research-chain/`：tests.log、targeted-final.log、recovery-final.log、clippy-initial.log、clippy.log、fmt.log、context-gate.log、evidence.json。它们是忽略产物；不提交临时数据库或凭据。固定测试密钥仅用于随机临时目录的合成库，不读取用户凭据。初次实现提交 8951803；恢复/进程与最终收口提交见 Git。

## 兼容、回滚与剩余范围

历史 SQL 1–33、Bible 与总控正文不变。34/35 仅在合成目录迁移/恢复中验证，产品壳层未激活这些迁移。回退代码时不能降级打开新库；从原备份恢复到新目标，不覆盖用户原库。派生缓存可重算，已发布事实只追加。

本次最小闭环已完成；V06 整体仍未放行。真实来源适配/原报道归属核验、完整 Evidence 采纳/忽略工作流、投资假设有效性审阅、完整分支比较、持仓/估值上下文集成、买卖复盘/月会和 GUI/真实用户路径尚未完成。没有顺带开始 V07 或 V08。

context_gate.py 已尝试但仍缺 `~/.codex/bin/codex_thread_token_audit.py`，该全局闸门未通过；本轮未修改全局工具或记忆。
