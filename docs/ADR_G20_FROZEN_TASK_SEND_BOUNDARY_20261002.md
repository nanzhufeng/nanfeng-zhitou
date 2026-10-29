# G15/G20 冻结任务单次发送与安全结果边界

2026-10-02；MC-07/09/12/13。本轮唯一增量是把既有传输接入同冻结任务的身份、授权、attempt、候选校验和本人审阅负责链；不是改变 AI_ROUTING_OVERRIDE 的模型职责。

新任务可以选择外发配置：每个实际路由阶段冻结 provider/endpoint/model_id、独立系统凭据引用 owner/provider/id/version、预算与资料权限。Configured 仅表示配置齐备，不声明供应商已验证可用。Native 严格验证 HTTPS；只有 Rust 测试二进制允许数字 loopback HTTP。旧 local_only 任务不可添加外发引用、不可静默联网；设置只作用新任务。可选字段 default/skip_none 保持旧合成事实的规范序列化兼容。

API Key 使用独立 Windows Local 系统命名空间 `com.nanzhufeng.zhitou.provider-keys.v1`，按 owner/provider 摘要/id/version 定位。ProviderKeyRepository 是独立变长秘密职责，不改变 DatabaseKey/KeyRepository 的32字节合同。拒绝既有版本覆盖，不枚举或删除旧凭据；不存在、读回失败或系统存储错误均固定安全失败，不采用明文或 Session fallback。当前只实现内部库，普通用户的保存凭据/配置新任务入口还未接通，不称已具备用户闭环。

发送前展示服务、实际模型ID、端点、资料说明、预算占用、凭据版本和输入指纹；外发同意默认未勾选。PreparedSend 只在内存，无 Debug/Serialize 正文入口；SendSummary 只含安全摘要。预览复用真实 begin_attempt 的未完成/未知费用/预算/人工重试门禁，不能把 report.next_stage 当作发送许可。确认时重新核快照、有效期和同身份，先原子持久化 Attempt/reservation，再执行一次 HTTP；重复确认不能再次消费 pending token。

Native 在锁内完成会话/lease/账本/权限检查与 begin，释放身份 Mutex 后 I/O，回来再核同 key/access_id、撤销和账本所有者。锁定/注销/换身份后旧回执不能写入新会话；原 attempt 保留，不自动重发。普通异步入口复用既有8MiB命名线程栈；不能因 HTTP 阻塞整个身份操作。现有授权、成本、结果未知和 Retry 事实继续是唯一状态机。

确定性 Prompt 冻结为 provider-evidence-prompt-v1 / provider-candidate-v1：只构造选定定位摘录、程序计算/实际估值输入和此前已校验候选，不发送 owner/profile/email、完整账本或附件。给出当前 Role 的精确 JSON 输出模板、原 citation 对象及数字引用规则；独立复核同样收到原证据和计算输入。必要资料超128KiB则未发送。

外部 FinishAttempt 必须 raw_response 为空。只有通过既有 schema/role/引用/数值/owner 校验的 CandidateResult 才能进入 Finished/Stage；非法候选转固定 InvalidOutput，不持久化被拒正文或 provider error。已报告且独立校验有效的 token 用量保留，非法 usage 独立归 Unknown；全部金额 Unknown，不猜零价。响应、可能发出但未知、明确未发送分别记录 transport_status；仅 ResponseReceived 可使 legacy real_api_called 为 true，这表示收到HTTP响应，不等于真实供应商来源验收。仅持久化 Attempt 或人工恢复未知都不能声称已确认响应。

候选生成后继续由本人处理未知费用、审阅候选；Review 仍无正式发布、交易或覆盖事实权限。真实来源、普通用户配置/GUI、注销/跨身份完整路径、生产凭据及正式发布均未验。回滚只撤销本轮增量，不覆盖原WIP、A/B或任何正式资料；动态入口旧字节快照见 `.runtime/g20-task-provider-doc-before`。
