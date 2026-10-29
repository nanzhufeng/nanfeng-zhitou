# G15/G20 普通用户服务配置：客户端合同与普通 Release 收据

2026-10-02；MC-07/09/12/13。唯一checkout `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`，单编码链、820起始WIP全保，无子代理/reset/clean/整缓存复制。主线01a08ba0-6c5c-7be1-939c-23b22d970eac，本聊天01a0fb88-b6e6-7de2-ac09-af2d557396a8。启动SQLite actual双方sol/medium；阶段主线通过受支持工具调整后，双方actual回读均gpt-6.1-sol/high。此回合起始采样为medium，不断言历史采样已切换；后续接续须再次读主线actual并显式匹配。

**安全Key保存→逐职责实际配置→新冻结任务→单次外发/未知费用→候选审阅的客户端入口已接通，尚未通过完整普通Windows GUI旅程及真实系统凭据/供应商来源验收。G15/G20与G01–G24均未完成。**

## 负责点与边界

- Native专用 `identity_provider_key_save` 不走可Debug/Serialize的通用Request。String进入即Zeroizing；锁内复核key/access_id/身份、AI启用与恢复工作区只读门禁；owner由当前已验证PrivateWorkspace获取，随机新id/version1。不可变Windows Local存储完成写入、安全读回后才返回引用；失败不返回可用配置，不覆盖或删除旧凭据，没有明文/Session fallback。真实系统写入未执行；合同writer全部纯内存。
- `identity_ai_route` 返回领域固定阶段，界面不建立第二套路由算法。新配置逐职责填写本人核对的实际HTTPS Endpoint与model ID，不填假预设或价格。DeepSeek/Sol/Opus/手动Fable职责不变。`Configured`只是配置齐备，不是可调用性或真实来源证明。
- `AiServiceConfiguration` 默认隐藏Key；请求前清除表单secret，仅引用用于创建任务。换Key先清旧引用；换路由拒迟到回执；真正unmount拒旧保存回执；StrictMode setup恢复mounted。稳定setter避免effect循环。父busy fieldset禁止创建预览等待期间修改服务配置；变更模式/风险/配置/预算/输入后清原动作预览与勾选。
- `AiPanel` 外发任务不显示synthetic Begin、填写JSON、保存raw入口，仍提供未知结果登记、人工费用、显式可能重复收费的Retry和本人候选Review。新任务及外发授权均需另行确认；外发checkbox默认未选。任务切换/取消会清前端状态，并经 `AiSendCancel` 作废Native的send/create pending，不持久化新attempt。旧local_only保持本地。
- storage `prepare` 在任何新模板构造前严格检查冻结prompt/schema；不支持的历史版本明确未发送。external CostResolution使用 `provider-user-declaration`，Estimated仍为估算，UI不把总额都说成已核对账单。实际未知费用不能变零。功能审阅同步入口/保留建议与当前限制。

## 本轮新增验证

没有重复前轮绿5发送链、绿9传输链或其他已绿主能力。

- `.runtime/g20-user-interaction-closed.log`：4/4，零skip，1516.5331ms。涵盖StrictMode保存、换Key失效/错误不泄密、route迟到及unmount拒保存回执、普通UI取安全引用→实际配置→Create预览且没有发送。Create请求为deferred promise；等待时模式/目的与配置fieldset都禁用，释放回执后改变目的会作废旧创建预览。另测external合成入口隔离、勾选外发→切local→切回不复用授权、显式取消。
- `.runtime/g20-user-key-contract.log`：新2/2，1.10s。owner绑定/不可变新id、旧lease/非法secret零writer、系统失败不返回引用且业务事实不变。首命令因PowerShell包装传递`--`导致Cargo参数失败，未运行测试；改用临时RUST_TEST_THREADS1，没有扩大堆或重试内存故障。
- `.runtime/g20-user-cancel-contract.log`：新1/1，0.59s；cancel后原token拒绝，零transport/attempt。
- `.runtime/g20-user-session-closed.log`：新1/1，4.21s，含logout、新lease、另一owner三个分支。旧HTTP回执均拒存，原attempt未知且不能盲重发。注销后仍DEVICE_REVOKED；其原库重开使用独立、重新验证的纯内存authority grant，仅算storage重开证据。换身份后旧缓存授权也正确失效，先经合成verified session才重开原owner；没有删除denied或放宽生产Offline。
- `.runtime/g20-user-version-closed.log`：新1/1，0.19s；支持版本正例+未知prompt/schema两负例，history均未变。前两次红灯为夹具缺valuation schema及迁移catalog不完整；按身份发送快照真实前提补齐catalog，不能宣称产品版本守卫曾因它们失效。
- `.runtime/g20-user-cost-contract.log`：新1/1，0.70s；external人工estimated source正确且estimated_cost_included保持true。这是合成回执，不是实际收费。
- `.runtime/g20-user-native-check.log`：普通check exit0、12.62s、22warnings；最终App Release又编译了本轮普通入口。Node各单进程2048，Rust临时jobs1/stack8388608/testthreads1均finally恢复。

## 普通构建与尚缺证据

**主线末轮独立回核新增主要缺口**：当前服务配置仍只有React drafts/ref。模式改变、关闭页面或App会丢失尚未创建任务的安全凭据引用；这不是满足G15“保存/生效/回显”的长期设置。下一优先实现按owner持久化的provider/endpoint/actual model/逐职责配置（只引用，无Key/原请求）、重开回显及未配置/Configured/已验证状态；设置变更仅作用新任务，不从旧任务反推当前设置，不换旧冻结绑定。缺真实连接授权只阻断真实connection来源验收，不能阻断配置保存客户端代码。完整迟到ai_prepare/unmount合同仍需补；本轮deferred正例只验证等待时禁止用户编辑与返回后变更清预览，不冒称覆盖所有迟到情形。

`.runtime/g20-user-ordinary-release.log`：`scripts/app.ps1 -Mode release` exit0，编译1m59s；含Tauri前端TypeScript/Vite与资源暂存。构建前目标运行进程0，C79.54GiB/D441.37GiB可用，固定 `D:/CodexBuildCache/nanfeng-zhitou-target`。PDB输出碰撞和OpenSSL缺调试PDB/LNK4099等警告保留；lib23warnings，不把它们隐藏成零警告。

收据 `.runtime/windows-release-build.json` schema2/ordinary-windows-release：EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，SHA7BB38E5B709D9A1FA74231B3F2A11312540CA8E6FACCE1285F9DF079E9BD054D；resources SHAEDF0B4A27CCE3DCBDF56CF4398781AED86F0047FF5EEE4096EF1B0D155991377。它替代旧8AE0CAAA/AFF890BE作为最新构建事实；**本轮未启动EXE、未验证窗口标题/响应、普通GUI新配置/候选旅程、安装包或发布**。

Windows新身份安全写入error8仍P0，A gZQYlJ/data5962、B cac4112b及正式数据/真实凭据设备不动，不重跑四探针或采用fallback。缺真实Endpoint/模型权限只阻断来源验收，其他客户端代码继续；OS/多DPI/安装/生产身份/长期/多端/V10未放行。下一先以真实本轮构建核安全普通GUI入口，不能注入Memory Key当系统已修复；如身份凭据阻断，明确限制并继续G24选真正可闭合主能力，不能无限重复底层绿链。

动态三入口修改前快照 `.runtime/g20-user-entry-doc-before`，新段置首且旧字节后缀核验；回滚只撤本轮入口增量，全部前任WIP保留。
