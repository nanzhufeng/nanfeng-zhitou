# G20 单次 provider 传输边界

2026-10-02；MC-07/09/12/13，当前主线明确允许自有loopback合同开发。采用现有reqwest0.13.4的blocking客户端及既有CandidateResult；不改变冻结模型职责、核心金融算法、认证或加密设计，不新增库。

原行为：identity_ai任务固定local-synthetic且无provider传输。新增Native内部ai_provider_http单次非流式chat/completions适配器，生产代码仅允许HTTPS，无userinfo/query/fragment；Rust测试二进制另允许数字loopback HTTP，未给产品IPC/环境开关放行。请求是调用方提供的已选必要资料，不自动抓取/扩大隐私范围，不预置虚构API模型ID或价格。协议以[官方Chat Completions](https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create)及[JSON mode](https://developers.openai.com/api/docs/guides/structured-outputs)为形状参考，不声明任何智投指定模型实际可用。

所有重定向拒绝、reqwest协议重试明确never；连接最多10秒、整个请求最多30秒，输入128KiB、响应读取最多1MiB+1字节，超限拒绝，不裁成可用候选。配置/鉴权/限流/provider失败/未知结果/非法输出/模型身份不符使用固定码，不返回第三方错误、URL、headers、请求或响应正文。401/403/429/非成功状态仍费用未知，不能证明未扣费；发起send后timeout/网络失败/正文中断一律结果未知，不自动再付费。HeaderValue标记sensitive，Key仅调用内存参数，无Debug/Serialize、无存储；HTTP库内存复制不冒称全零化。

响应必须精确返回所请求model、单个index0/assistant/stop、无refusal/tools/function_call、CandidateResult固定结构和匹配schema。token元数据只在非负u64、总和无溢出且一致、缓存不超过输入时标Reported，否则Unknown；金额始终Unknown，没有价格来源就不估零。这里只给结构候选：引用、数值证据、角色、owner/scope及发布权限仍属于既有ai_workflow，禁止据此直接完成任务或写正式事实。

尚未接入任务发送入口。本层不拥有持久化begin、重试批准、授权、预算与结果事实，不能单独开放UI。下一增量必须先持久化同任务attempt并冻结服务/模型/数据范围/PromptSchema/预算，核本人发送授权，再执行一次；结果进入领域校验/未知状态与本人候选审阅。不能把旧local_only任务或旧合成binding静默改为联网任务。实际API密钥只能系统安全存储引用，不能加入业务备份；真实Windows写入阻断不能用明文或会话fallback绕过。

兼容/回滚：旧任务/Schema/持久化字节与普通Release不动，本轮无IPC新动作或常驻按钮。回滚仅删除新模块/合同文件、lib模块行及功能审阅增量，保留既有WIP。真实provider、普通GUI发送、任务持久化接入尚未验收，详见本轮G20收据。
