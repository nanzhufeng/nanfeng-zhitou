# G20 单次 HTTP 传输：loopback 限定收据

2026-10-02；MC-07/09/12/13；Native ai_provider_http负责单次HTTP边界，既有ai_workflow/identity_ai仍负责任务、冻结、预算、候选与事实。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、本聊天01a0fb4c-33bd-75a3-af79-ce09a86b2bda SQLite实际均gpt-6.1-sol/medium；805起始WIP全保，单编码链无子代理/新worktree。

**已实现并验证此前缺失的传输适配器；尚未接入同任务发送/结果保存，G15/G20用户闭环与G01–G24均未完成。** 下一必须业务接入，不能停在孤立transport绿灯。主线本轮明确授权自有loopback合同，所有测试只有唯一自有数字127.0.0.1端口，非真实provider或真实资料；没有使用系统凭据。

## 源码和行为

- `apps/desktop-mobile/src-tauri/src/ai_provider_http.rs`：单次非流式chat/completions POST，精确model_id/request_id/schema、调用方提供的必要input、JSON mode/0.2；复用既有reqwest与CandidateResult，无新依赖。
- 普通配置仅HTTPS，测试二进制额外允许数字loopback HTTP；拒绝userinfo/query/fragment/错误路径、空model/key、header注入与输入超限。没有产品IPC或环境变量放行HTTP，没有公开在线按钮。
- 明确redirect none/retry never，连接10秒/总30秒；正文按读取最多1MiB+1字节拒绝超限，不能读完后才判或裁成候选。send后timeout/断连/正文中断结果未知；不重发。
- 精确返回model必需；单choice/index0/assistant/stop，无refusal/tool/function_call；严格CandidateResult结构与schema。这里只是结构候选，空引用合成fixture故意没有领域真实性，必须后续ai_workflow验owner/scope/role/证据/数值/预算；不当任务完成。
- 使用固定Status，错误不返回provider body/header/URL/key/原文。Key参数Zeroizing且Authorization标记sensitive，没有Debug/Serialize或持久化；不保证HTTP库所有内部内存副本零化。
- 合法u64 token总和/缓存约束才Reported；缺失/负数/溢出/不一致Unknown。所有结果金额CostStatus::Unknown，不把token或HTTP成功当零费用/价格来源。
- 功能审阅AI原行同步“适配器开发中、尚未接任务发送保存”，原正常界面仍本地合成，无常驻按键。边界详见 [ADR](ADR_G20_PROVIDER_TRANSPORT_BOUNDARY_20261002.md)。

## 本轮实际验证

首轮原缺传输stub只返回InvalidConfiguration，`.runtime/g20-provider-http-red.log`：5/5失败、零ignored，20.02秒；编译53.69秒。红灯包括实际POST、模型身份、固定HTTP失败、拒绝候选与redirect/大小。不是Windows凭据/系统失败。

实现并补足危险边界后 `.runtime/g20-provider-http-green.log`：**9/9、0失败、0ignored，0.61秒**；编译20.06秒。自有TcpListener有4秒accept期限、read期限、单请求和join清理；没有外部端点、临时服务进程或永久监听。

1. 实际POST请求方法/路径、合成Bearer、model/stream/JSON mode/input匹配；响应仅结构候选和11/7 token，cost未知。
2. 错模型与缺模型均ModelMismatch，不返回候选。
3. 401/403鉴权、429限流、503失败固定码，第三方错误原文不外显，费用未知。
4. 截断finish_reason、refusal、tools、坏JSON、错schema全部无候选。
5. 307重定向拒绝；第二listener无连接；已声明超限响应拒绝。
6. 无Content-Length的大流按读取上限拒绝，无部分候选。
7. 带query/fragment/userinfo、空model/key、header注入、过大input均零请求；非loopbackHTTP/localhost别名/非HTTP协议/错误path静态拒绝。
8. 缺usage/负token/u64溢出/总和错误/缓存大于输入保持Unknown/None；不造零或Reported。
9. timeout及提前断流ResultUnknown，各无第二请求，无候选，费用未知。

普通配置 `.runtime/g20-provider-http-ordinary-check.log`：`scripts/cargo.ps1 check -j1 -p nanfeng-zhitou --lib` exit0，55.81秒；37 warnings保留，含新适配器尚无生产caller的dead_code，不称零警告。测试配置额外HTTP分支不能当普通运行验收。

功能审阅TypeScript `.runtime/g20-feature-review-tsc.log` exit0。Rust临时CARGO_BUILD_JOBS1/RUST_MIN_STACK8388608、Node临时2048，finally恢复；既有D固定cache、C86.34GB/D477.58GB构建前可用，不生成第二cache。没有App Release重建、Native旅程、安装包更新、安装或外发；普通8AE0CAAA/AFF890BE仍前任构建，不含本适配器。

## 下一唯一主要目标

按照 [G24当前对齐](G24_CURRENT_MAIN_CAPABILITY_ALIGNMENT_20261002.md) 与本ADR，把同冻结任务实际发送→未知结果/人工处理→候选领域校验/确认保存连起来。需先核旧FrozenTask local_only与绑定、attempt/reservation/权限、credential引用/owner/版本；新配置仅作用新任务，旧任务不静默联网，恢复不采用当前设置替换冻结端点/模型。真实provider完整响应/错误不能沿FinishAttempt.raw_response进入业务DB/备份；仅安全调用元数据及已校验候选，各自负责链保存。

G01/G03 Windows安全存储P0仍未解决，不能因此采用明文或Sessionfallback；可用纯内存合成KeyRepository与自有loopback先验合同。真实Endpoint/模型/费用、生产身份/服务、金融来源、OS鼠键/多DPI/安装升级/多端/长期仍未放行。不重跑本文九个绿合同、已绿G04/G07/G11/G12/G13/G19及通知/基金/恢复边角来替代下一接入。

动态入口更新前快照`.runtime/g20-provider-http-doc-before`。回滚仅本轮两个新Rust文件/lib模块行/AI审阅原行和本轮文档，不覆盖全部WIP、A/B或正式资料；未读写正式DB、真实凭据、设备、全局规则或记忆。
