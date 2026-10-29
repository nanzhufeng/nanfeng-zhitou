# G09 待确认申购来源存储与认证 Native 检查点

2026-10-03；唯一编码者 `01a10028-735a-7a83-a63e-2cfe0621aecf`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。口径沿 [ADR](ADR_G09_PENDING_APPLICATION_SOURCE_20261003.md)，前层见 [纯核心检查点](G09_PENDING_SOURCE_CORE_CHECKPOINT_20261003.md)。**本阶段仅隔离存储与认证 Native；正常 UI、本人实际业务、完整在途、G09 与 G01–G24 均未完成。**

## 实现与证据

`crates/storage/src/fund_pending_source.rs` 通过 Ledger 公开 prepare/明确 confirm/page/byID，复用本人账户原件原文/SHA 审计、真实独立 FundAccount/Profile，不允许把现金账户或历史逻辑槽当订单账户。Source 的请求口径为 `pending_subscribe_requested_amount`；来源本人注释不等于程序验证过外部真实性或抄录准确。缺金额/业务截止保留 Unknown，不能补零；估算、赎回、actual 结算与现金账本各归既有负责人。

`identity_fund_orders::audited_sequence` 先审计 canonical 订单/确认/撤单与原有收据，再用实际统一事实 rowid/read_prefix 建立精确发布序列。来源预览冻结 reviewed_ms、统一 facts 及 canonical orders/confirmations/terminations 的真实 rowid 边界、配置 SHA、全冻结事实指纹和核心 comparison。确认在同一写事务重新核对来源/当前配置及完整当前事实范围；旧未确认预览遇新增事实拒绝。已确认同内容重试返回同收据；未明确确认不写。来源表按 append-only 触发器保存，不写订单、结算或现金事件。读历史复算冻结边界，当前另算；未绑定身份收据的规范订单返回 incomplete Unknown，不能以此宣布账户全范围已完成。另配置版本同账户范围不默默补零，仍需专项跨版本业务验收。

`.runtime/g09-pending-storage-six-final.log` exit0：6/6 零 ignored，7.42s；固定 D 盘缓存、jobs1、8MiB、testthreads1。覆盖 100 vs99.5 差0.5；同毫秒后来录入业务175的确认使 current 为0/-99.5，旧receipt/frozen保持；**独立未确认预览**遇同毫秒请求/确认/撤单均拒绝且无来源/现金写入；精确原件/映射/basis/币种格式/缺值/未来/配置变化；34条30/4分页、精确跨账户拒绝、实际同Keys加密恢复只读与重开；无身份收据 canonical→Unknown且旧历史不变；分别篡改 comparison 或 **facts_fingerprint**，重算 ID/body SHA 后 page/byID/backup 跨两次重开均拒绝，现金事件不变。没有把篡改分支误称 comparison.input_fingerprint，也没有证明重新认证加密后的恶意恢复包语义篡改。

相邻 storage 实际均 exit0：现金6/6 4.26s、来源成本1/1 1.27s、候选/独立确认1/1 1.33s、终止1/1 0.37s。API-red 是缺新增存储 API 的编译基线；其后私有错误类型、v4夹具成本字段、配置别名和新夹具错用字段均已修正，不把这些工程/夹具失败当产品业务断言红。

Native 新四请求及响应在 `ledger.rs`；`identity_client.rs` 接既有 narrow_finance 身份/会话/online核验/offline门禁，只读恢复白名单仅放行 Page/ById。新 DTO 的时间、可空业务截止、rowid/knowledge_end 均用 integer_text 字符串；u64核心边界经 checked i64 转换，不发送未经保护的 core Comparison。`.runtime/g09-pending-native-final.log` 最终 exit0：**--lib 实际1/1零ignored1.06s，显式8MiB子线程**；验证异身份/异会话、锁定拒绝、Offline后公开Page重新打开、取消/本人确认、精确历史与迟录current、9007199254740993/9223372036854775807字符串保精度后拒无效prefix、Number拒反序列化、同Keys实际恢复/readonly读与拒prepare/confirm/重开。首次误选bin仅发现0 tests，不能当验收；lib API-red缺新接口/响应，后续解锁夹具路由已按实际Offline+Page修正。相邻 Native现金/成本/原件各1/1，0.91/0.50/0.44s。

`.runtime/g09-pending-native-dto.json` 为最后真实合成 Native 返回的 preview/receipt/lookup/complete:true+item:null/page/original/profile；供下一 DOM 合同消费，不能手造业务预期替代真实 DTO。`.runtime/g09-pending-storage-native-evidence.json` 最新12文件SHA/bytes绑定存储/核心/测试/Native/DTO及两个实际日志；修改DTO导出后已经重新生成并须 verify 零差。25protected SHA/bytes与四正式根330元信息零差；status1008/deleted0，全WIP保留。

## 下一唯一正常界面闭环

正常 FundPanel 当前独立账户低频折叠入口，复用现有 FundAccountCash/useJournalDraft/父层dirty、lock、替换确认及 readonly历史模式；不能另起页面算法或新常驻按键。显示原件本人抄录、请求口径/来源币种/双截止、精确差额/Unknown原因、当时与当前指纹和参与请求ID，父入口进入既有 FundOrder 本人补录/撤单/正式确认流程，不自动消差、记账或猜申请金额。确认响应丢失时锁定精确preview ID，只有 complete=true 且完整同内容收据才清稿；完整不存在撤preview保输入且不自动重提，缺complete/错内容继续锁定。历史每页30、游标、精确查询、readonly无写表单；设置功能审阅同步列入口/去留建议/理由。先消费真实 DTO 做行为 DOM 合同，再TypeScript与相邻DOM；Native极值合同不替代JS实际解析与表单验证。重复冲突来源、跨配置版本、晚录早截止分页和损坏包语义专项仍需按存储负责者核验，不能隐瞒未验范围。

本阶段55.36% gate后已停止全部产品源码/测试/构建/GUI，只做文档和唯一串行接续。没有本轮新Release/guest；旧现金 EXE8F60D3D8/资源FF98840C只绑定此前现金734输入，不绑定本阶段源码。用户实际原件格式许可/准确率、本人业务GUI、旧实际发行receipt字节仍待。每条命令真实checkout workdir，父软件开发仅保存项目；禁止subagent/并行coder/worktree/reset/clean/整树缓存复制，所有源码/测试/文档/临时脚本手工apply_patch。App唯一app.ps1 -Mode release，Rust经cargo.ps1固定D盘缓存jobs1/8MiB/testthreads1，Node每子进程2048单组串行；全部schema5/旧A/B/G01/G03/G15/四探针/凭据/正式数据/设备/connectedAndroidTest永久门禁保持。

接续先 bytes/lines 窄读 AGENTS 与模型规则，以 env CODEX_THREAD_ID 真实自身ID检查原始主线动态 model/thinking，exit0且targetVerified=true再继续。不得固定默认或降级，不新建重复编码链；原始主线仅只读协调，无需回复。三动态入口只前置本检查点，旧全部字节须按 g09-pending-storage-entry-before/after SHA 校验保留。

唯一 local 串行后继 `01a10044-f060-7d72-8fde-e6a79bd5d809` 已创建，派发前实时读取原始主线并显式 model=gpt-6.1-sol/thinking=medium；真实目标回读 exit0、targetVerified=true。主动 wait 已见 inProgress 与启动模型/最新交接门禁评论。末 gate61.27% WARN仅文档/接续，产品操作此前55.36%已停；不存在第二编码者。三入口旧suffix955548/127468/133245B SHA preserved全true；最新12绑定与25protected/330正式零差实核均在创建后再次通过。
