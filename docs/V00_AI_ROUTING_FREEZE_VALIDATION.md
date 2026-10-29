# V00 本地 AI 路由冻结验证

日期：2026-09-03。对应 MC-07、MC-09、MC-12、D-09。仅实现本地目录、确定性路由和 SQLCipher 冻结计划；没有 API Key、端点、provider adapter、网络、模型调用、GUI 或真实资料。

所有冻结计划先包含 P0：DeepSeek V4 Flash 批量完成新闻分类、公告/资料提取、去重和 Evidence 摘要/结构化 JSON 候选；P0 不能产出投资结论，也不改变用户可见模式的判断模型数。AUTO 快速为 DeepSeek V4 Pro；标准为 Pro→GPT-5.6 Sol；深度/高风险为 Sol→Claude Opus 5。高风险仅包含交易/仓位、估值/买点、重大财报/政策/逻辑变化、证据冲突及多公司/产业链。手动快速为 Pro、标准为 Sol、深度为 Sol→Opus、极致为 Opus→Claude Fable，实时舆情为 Grok 4.1 Fast 且仅 Evidence。没有平级竞争、自动排名降级或自动 Fable。Sol 不可用时，含 Pro 初判的标准任务只能停留在初判；Opus 不可用时，深度任务标记为待独立复核；两者均不会替换为别的模型。

显示名与 provider/model ID 分离；当前每一阶段的 ID 为空且 endpoint 未配置，不能作为实际可调用模型的声明。冻结计划同时记录 P0 准备阶段、请求模式与生效模式、路由政策、风险、证据截止、Prompt/Schema/隐私/预算/价格版本；AUTO 快速或标准一旦带有上述任一高风险，生效模式固定升级为深度。设置刷新不会改变已保存计划。

SQLCipher Schema 7 保存不可变计划 JSON 与 SHA-256，读取复核哈希；审计纳入恢复 v7。合同覆盖固定 P0 Flash 且禁止其投资结论、深度缺风险拒绝、固定阶段、SQL UPDATE 拒绝、绕过触发器并重算哈希后的冻结链路拒绝、重算哈希后将 P0 改成可给投资结论时的读取与恢复审计拒绝，以及独立进程退出95回滚和退出96提交后重开。实际 API ID/价格/权限、provider 状态、费用、attempt、结果、用户发送确认和模型输出均待 V08 接入阶段验证。
