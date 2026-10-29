# V08 身份本地AI主判断链

状态：本地合成增量验收完成；基线 a9699cb；MC-07/06/12/13，ADR-068，模型职责以AI_ROUTING_OVERRIDE_20260902为唯一正文。

闭环：当前身份选正式本地估值（含精确已发布Thesis及财务证据）→冻结任务路由/角色/模式/风险/来源指纹/隐私/合成预算→可见预览与本人复选创建→逐阶段人工确认本地合成attempt/结果/失败或未知→费用/重试人工审阅→只读任务报告和恢复。

复用ai_routing和ai_workflow唯一事实与状态机。AUTO快速Pro、标准Pro→Sol、高风险Sol→Opus；手动极致Opus→Fable，Fable不自动，P0 Flash仅资料处理，Grok仅证据。显示名与API model_id分开；实际provider固定本地合成、无endpoint/model_id、未配置，结果实际模型未知，不冒充真实调用。

所有任务创建与人工阶段动作使用预览token、冻结命令/来源/历史/成本与隐私、独立复选；锁定/切换/过期/新增事实变化失效，取消预览不写，任务取消单独追加。未知结果不盲重试，未知费用不按零且暂停预算，Sol/Opus失败不降级。结果仅候选，显示schema/引用/原文/尝试/费用与角色；不得正式发布研究/估值/决策/金融事实。

身份catalog23只追加既有ai_workflow_facts，不建报告缓存。active/recovery纳入事实，空历史指纹兼容；恢复Ledger和Native只读，允许读报告，拒绝所有动作及预览取消入口。Native新增独立领域分发，避免继续膨胀共享栈帧。

验证：精确路由、无自动Fable、失败不降级、预算/未知费用、结果未知重试门禁、AI无正式写、身份/篡改/只读/恢复/原子回滚/Native令牌、真实Windows本地合成全链路、原现金基金研究估值不变、最终程序绑定。不接真实API/key/network/后台联网/Android/发布。本scope不宣称完整V08关闭；见 [验收报告](V08_IDENTITY_AI_VALIDATION.md)。
