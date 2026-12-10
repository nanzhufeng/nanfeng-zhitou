# G15 单次连接测试负责边界

2026-10-02；MC-07/09/12/13。延续项目已确定的隐私、版本冻结与未知费用合同，不改变模型职责或授权真实服务商请求。

2026-12-10 更新。连接测试是独立用例，仅保存测试回执。内置的 OpenRouter 与 DeepSeek 模型可复用对应服务商的本机 Key。选中模型后点「测试连接」即授权单次请求，模型线路无需预先保存。既有精确保存线路继续兼容。

测试仅发固定系统指令和 `Synthetic connection test only. Return exactly {"ok":true}.`，没有 owner/email/金融档案。测试入口直接执行，同一次点击只请求一次。上次结果未知时，入口显示「确认重试（可能重复收费）」。请求附 `max_completion_tokens=32`、非流式 JSON 合同；这是请求约束，不是计费保证。服务不支持时固定失败，不删除参数盲重发。HTTPS、无重定向、无自动重试、连接10秒/总30秒、响应读取1MiB+1沿既有传输边界；HTTP numeric loopback 仅 Rust test binary。

身份私有工作区追加 schema5 的独立诊断表。每次可能外发前先持久化唯一 attempt、本人服务快照、settings revision、会话 lease SHA、时间及 ResultUnknown/Unknown 费用；各次记录追加保留，近期读取100条，按职责、模型、服务商、接口与凭据版本匹配最新回执。未知前次同服务配置必须另带 `retry_ack`，新会话不能绕过；每次重试仍需新的单次授权。不保存 Key、原请求、原响应、供应商错误正文或会话令牌。

Native 锁内核 owner/key/access_id、本人工作区、非恢复只读、AI启用、设置版本一致、模型是已保存的精确配置或匹配同服务商已授权 Key 的官方预设、凭据可读；持久化后释放锁进行单次I/O。返回再核同授权、AI启用、preferences revision、服务配置 revision/快照与凭据引用可读，以原 attempt/value CAS 保存；变更、锁定、换身份或迟到仅保留原 Unknown，不套用新配置。UI 同时用 generation、scope 与 mounted 拒绝迟到和开关往返后的旧回执。

成功只表示本次响应的实际 model ID 精确匹配、结构完整且返回唯一 `{"ok":true}`；不证明多模态、长期可调用性或现在的 Key 可读性。缺模型/模型不符、鉴权、402支付状态、限流、超时未知、格式、过大、重定向和服务端失败分层；有合法安全用量则保留 Reported，费用始终 Unknown。历史回执带时间、版本与当前会话标记，不把历史成功当当前连接状态。

迁移只追加新表，旧偏好和冻结任务不变。回滚源码不得删除新表或降级已迁移库；保留工作区与轻量证据，经兼容迁移/恢复合同处理。测试仅自有 loopback、纯内存 KeyRepository/ProviderKeyRepository 和隔离 SQLCipher；真实系统 Key 新写入与真实供应商仍禁止本轮执行。
