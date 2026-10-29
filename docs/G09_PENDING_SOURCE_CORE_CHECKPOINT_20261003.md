# G09 待确认申购申请来源比较纯核心检查点

2026-10-03；唯一编码者 `01a1000f-a9e3-7ae0-9d59-e7227e5c0eff`。权威口径见 [ADR](ADR_G09_PENDING_APPLICATION_SOURCE_20261003.md)；此前现金有限链最新收据见 [现金风险与普通候选](G09_ACCOUNT_CASH_RISK_RELEASE_20261003.md)。**本轮仅纯核心，不是存储/Native/UI/恢复或完整在途完成；G09、G01–G24仍未完成。**

## 已实现与实际证据

新 `crates/core/src/fund_pending_source.rs`（`lib.rs`导出）比较独立原件明确口径 `pending_subscribe_requested_amount`。Source带本人profile/account/currency、原件ID/SHA、定位/映射理由、业务截止/采集时间；EvidenceSet带完整性、统一事实发布前缀knowledge_end、订单/确认/撤单事实及录入时间。复用lifecycle_at_known，只精确加总Pending Subscribe的requested_amount；不使用估算、不把赎回份额换算现金、不跨币种或方向净额抵销。缺金额/截止/完整事实/请求金额返回Unknown；scope/basis/时间错、重复序列/请求、溢出拒绝。

比较保留算法 `fund-pending-subscribe-source-v1`、双截止、发布上界、参与请求ID、完整输入指纹与本地请求减来源差额。指纹包含选中事实及其seq/recorded_ms，按seq规范排序。同毫秒后来发布请求/确认/撤单不能进入旧end；迟录早业务事实只改变新知识/前缀的当前比较，早业务截止也不提前应用后来确认/撤单。这里只是纯函数结果，旧对象不变不等于已持久化不可变历史。

`.runtime/g09-pending-source-final.log` exit0：6/6零ignored，0.00s，最后编译1.03s，固定D盘缓存、jobs1、8MiB栈、testthreads1。覆盖精确100 vs99.5差0.5/赎回无金额不估算；缺值/不完整Unknown；错scope/basis/future拒绝；迟录confirmation250 vsknown180/260；同毫秒seq10/11/12请求撤单和seq10/20确认；撤单/确认业务与知识截止；重复seq/order与加总溢出；列序变化完整输出/指纹稳定。`.runtime/g09-pending-source-evidence.json`绑定核心和测试SHA。

`g09-pending-source-red.log`包含首次夹具枚举拼写错误和缺新模块；修正枚举后`g09-pending-source-api-red.log`仅新公开API不存在的编译失败。它是新增工程API缺失基线，**不是产品运行时断言红灯**。first为4/4中间结果，final为当前6/6；不把它们混用。

现金6/6测试源码SHA仍不变。现金Release8F60D3D8/资源FF98840C与734生产源码配置的绑定证据仍是先前现金构建时快照；随后在途WIP新增核心文件并改变core/lib.rs，**该EXE不绑定新在途WIP**。不得为纯核心多做一次无必要全App构建，也不能冒称当前源码全已发布。正式包/业务GUI/真实格式样本/历史实际发行receipt仍待。

## 下一唯一存储闭环

沿独立来源→本人预览/明确确认→不可变当时知识/比较→当前差异→公开历史/精确查找→恢复只读，再接认证Native及正常FundPanel/订单父入口、功能审阅/DOM；不得退化为说明文案。来源口径严格限定待确认申购申请，其他在途类别及actual partial/split/merged到账后续沿FundSettlement负责人，不把申请金额计入可用现金或冒完整在途。

核心暂时检查输入合法性，**原件原文/SHA、身份归属、complete和knowledge_end的真实审计尚未由存储建立**；这些字段只能由可信存储产生，禁止接收UI伪造complete=true。`identity_fund_orders::fund_order_view(at)`当前读取全facts、lifecycle known=MAX_TIME_MS、termination/projection无限前缀，是当前页面视图，不能充当历史。应复用已有`audit_connection/read_prefix`、canonical订单/确认/撤单事实与发布rowid；同一个identity_fund_order_facts前缀映到核心fact_seq（源码约170–198的Fact::Candidate/Confirmed/Terminated已有recorded_ms）。不能用clock或core数组序号猜真实rowid；确认前重核来源、配置和全部事实变化；冻结之后按旧精确知识前缀审计，当前独立重算。

先在公开存储seam建立业务失败合同，覆盖迟录早确认/撤单、same-ms发布上界、缺映射/缺源/错币种/不完整、重复/取消/恢复；再实现精确来源/快照持久化。选择存储范围应复用Import/金融审计及既有来源负责人，不造第二账本、不改schema5/删表/覆旧协议。核心Source.account必须是订单账户，不能把cash account或来源account_reference默认等同；profile精确配置改变不能默默续用旧Preview。

跨Native/JS时必须对core当前u64 seq/end与i64时间建立字符串integer_text边界或严格安全整数拒绝，不能允许JS Number截断知识边界。核心纯Rust合同不证明该IPC边界，下一Native层单独建立公开极值/拒绝合同。

## 串行接续与保护

唯一local串行后继 `01a10028-735a-7a83-a63e-2cfe0621aecf` 已创建；派发前原主线实时读取model/thinking并显式两字段，目标真实ID回核exit0/targetVerified=true（本轮gpt-6.1-sol/medium）。主动wait确认active/inProgress/error=null，已开始真实checkout/模型/存储边界核验。前任已停止全部产品操作，仅完成此交接记录，禁止重复编码链。

context_gate57.46%后完成当前6/6并停止产品源码/测试/构建/GUI，仅文档与唯一串行接续。25protected SHA/bytes及四正式根330元信息零差，status1006/deleted0，全WIP保留。模型启动/阶段均真实ID重核主线`01a08ba0-6c5c-7be1-939c-23b22d970eac`，exit0/targetVerified=true；本轮gpt-6.1-sol/medium，接续仍动态读取，不固定默认。

真实checkout `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`，每命令显式workdir，父软件开发保存项目。禁父Git/subagent/并行coder/worktree/reset/clean/缓存整树复制；所有源码/测试/文档/临时脚本手工apply_patch。Rust唯一cargo.ps1固定D盘缓存，App唯一app.ps1 -Mode release；Node每子进程2048，单组串行；空间/EXE进程门禁。旧A/B、G01/G03KeyP0/G15本人GUI、schema5、四探针/910/凭据/正式数据/设备与永久connectedAndroidTest门禁保持。下次先窄读AGENTS/模型规则，以env真实ID验targetVerified=true，再继续本合同；原始主线只读协调，无需回复。
