# G15 单次连接测试负责边界

2026-10-02；MC-07/09/12/13。延续项目已确定的隐私、版本冻结与未知费用合同，不改变模型职责或授权真实服务商请求。

本人保存的服务设置仅表示 Configured。连接测试是独立的诊断用例，不生成金融 AI task、candidate、账本事件或正式投资结论。普通入口置于现有逐职责配置中，功能审阅登记低频入口建议，不新增常驻按键。

测试仅发固定系统指令和 `Synthetic connection test only. Return exactly {"ok":true}.`，没有 owner/email/金融档案。界面展示第三方服务、实际 model ID、Endpoint、设置/凭据版本与可能费用；单次授权默认未勾选。请求附 `max_completion_tokens=32`、非流式 JSON 合同；这是请求约束，不是计费保证。服务不支持时固定失败，不删除参数盲重发。HTTPS、无重定向、无自动重试、连接10秒/总30秒、响应读取1MiB+1沿既有传输边界；HTTP numeric loopback 仅 Rust test binary。

身份私有工作区追加 schema5 的独立诊断表。每次可能外发前先持久化唯一 attempt、本人服务快照、settings revision、会话 lease SHA、时间及 ResultUnknown/Unknown 费用；各次记录追加保留，近期读取100条，按职责单独检查最新回执的重试门禁。未知前次同 binding 必须另外 `retry_ack`，新会话不能绕过；每次重试仍需新的单次授权。不保存 Key、原请求、原响应、供应商错误正文或会话令牌。

Native 锁内核 owner/key/access_id、本人工作区、非恢复只读、AI启用、配置完整版本/快照、不可变 credential 可读；持久化后释放锁进行单次I/O。返回再核同授权、AI启用、preferences revision、服务配置 revision/快照与凭据引用可读，以原 attempt/value CAS 保存；变更、锁定、换身份或迟到仅保留原 Unknown，不套用新配置。UI 同时用 generation、scope 与 mounted 拒绝迟到和开关往返后的旧回执。

成功只表示本次响应的实际 model ID 精确匹配、结构完整且返回唯一 `{"ok":true}`；不证明多模态、长期可调用性或现在的 Key 可读性。缺模型/模型不符、鉴权、402支付状态、限流、超时未知、格式、过大、重定向和服务端失败分层；有合法安全用量则保留 Reported，费用始终 Unknown。历史回执带时间、版本与当前会话标记，不把历史成功当当前连接状态。

迁移只追加新表，旧偏好和冻结任务不变。回滚源码不得删除新表或降级已迁移库；保留工作区与轻量证据，经兼容迁移/恢复合同处理。测试仅自有 loopback、纯内存 KeyRepository/ProviderKeyRepository 和隔离 SQLCipher；真实系统 Key 新写入与真实供应商仍禁止本轮执行。
