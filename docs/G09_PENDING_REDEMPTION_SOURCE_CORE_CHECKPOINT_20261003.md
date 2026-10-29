# G09 待确认赎回申请份额核心检查点

2026-10-03；唯一编码者 `01a100c9-1f7e-7ed3-88d9-f28200ee2361`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/05/09/10/12/13；[独立份额ADR](ADR_G09_PENDING_REDEMPTION_SHARES_SOURCE_20261003.md)、[已声明输入矩阵](G09_SUPPORTED_INPUT_EVIDENCE_MATRIX_20261003.md)。仅纯核心完成；持久化/Native/正常UI/恢复、完整在途、G09与G01–G24仍未完成。

## 当前事实

五平台为南方/建信/华安/景顺长城/广发，配置只代表本地授权，未接通或外部验证。原件/份额/NAV/成本/现金/申购来源已有分层历史收据，真实格式许可准确率、本人金融GUI、旧发行receipt原字节仍缺。最新裁决UI31SHA启动verify零差，不能将其Release或guest绑定新增赎回源码；本轮不重复构建/guest。

新增 `crates/core/src/fund_pending_redemption_source.rs`、公开测试及lib导出，旧申购核心与所有storage/Native/UI产品源码本轮未改。独立口径 `pending_redeem_requested_shares`、单位 `fund_shares`、精确catalog/fund/account/profile/currency。只精确相加仍Pending的Redeem.requested_shares，不合并不同基金/catalog，不把申请金额/估算/NAV/确认金额/实际结算换成份额或现金。确认退出待确认申请，不代表到账。

复用既有 `fund_pending_source::EvidenceSet` 的KnownOrder/Confirmation/Termination及FundOrder `lifecycle_at_known`，同时限定业务截止/录入知识时间/发布前缀。Source/Comparison新类型时间及前缀JSON用integer_text，拒Number/未知字段，Decimal字符串。输入指纹按真实传入fact_seq规范排序，包含原件、范围、完整性及知识边界；核心只检查形状，**不证明原件SHA真实性、身份归属或complete/rowid完整性**。这些必须由后续可信存储审计生成，不能接受UI伪造完整性。

缺份额/截止/请求份额/完整事实为Unknown，完整范围无待确认请求可派生0；目标基金reverses保守Unknown，不净额抵销。非法范围/单位/口径/时间/负份额、重复序列/订单、非法选中生命周期及精确算术不可表示拒绝。未完整证据也不能接受重复不可变订单ID。核心对象旧字节保留不是持久化或恢复证据。

## 本轮实跑

| 合同 | 实际证据（`.runtime/`） |
|---|---|
| 首公开核心red | `g09-redemption-core-public-red.log`：缺独立模块E0432，TEST_EXIT=101。不是目录/命令错误 |
| 首最小green | `g09-redemption-core-first-green.log`：1/1、零ignored、exit0；12.5份对12.25份差0.25，其他基金/catalog/申购/估算不进入 |
| 重复ID安全red→green | `g09-redemption-duplicate-public-red.log`：实际0/1 fail、exit101，complete=false漏拒重复请求；增加独立ID验证后 `g09-redemption-core-two-green.log` 2/2零ignored |
| 最终核心 | `g09-redemption-core-final-2.log`：**8/8、零ignored、0.01s、TEST_EXIT=0**；迟录确认/双截止/同毫秒请求和撤单/旧前缀/缺值/更正Unknown/精确范围/非法生命周期/指纹排序/integer_text。9007199254740993.125精确差0.005，1e-28差额保留，最大系数相加与最大数加1e-28拒丢精度 |
| 相邻 | `g09-redemption-core-adjacent.log`：旧申购 **6/6**、基金现金效应 **7/7**，零ignored、exit0。之后只在新增测试追加最大数+最小数断言并再跑最终8/8，相邻产品源码无后改 |

固定缓存 `D:/CodexBuildCache/nanfeng-zhitou-target` 经cargo.ps1，jobs1/RUST_MIN_STACK8388608/testthreads1、taskArgs真数组、LASTEXITCODE与finally恢复。启动C56.52GiB/D402.76GiB、App进程零；未构建App EXE。25protected/四正式根330metadata实核零差。启动/阶段模型自身真实env ID与主线均gpt-6.1-sol/medium且targetVerified=true；未来仍动态重读。

## 下一唯一纵向工作

本线程52.59%阶段切换后停止全部产品操作，仅文档/证据；唯一串行后继 `01a100da-5de7-7952-be43-2d23e5c1d5d6` 已创建。派发前实时读取原始主线model/thinking并显式传gpt-6.1-sol/medium；返回真实ID门禁exit0/targetVerified=true，主动wait已见active/inProgress/error=null与启动核验说明。后继独占存储及后续产品操作，前任不复跑核心、Release或GUI。新17SHA manifest零差；三动态入口原963013/135288/139949字节suffix全SHA保留，派发记录后再capture/verify。

最终当前Git实核status **1031/deleted0**（1026原WIP加5个新跟踪范围文件，`.runtime`脚本不增加Git状态项）。派发提示中预计1032不是实际收据，以本条和后继启动实核为准；没有删WIP。最终17SHA capture/verify与三入口suffix全部零差。

同G09赎回份额来源→本人预览/明确确认→不可变当时比较/独立当前差异→历史及恢复→认证Native真实DTO→正常FundPanel低频入口/父草稿/失联精确完整同内容/readonly30分页/功能审阅。不能将阶段拆成永久核心孤岛，也不再次复跑申购UI/旧guest拖延。

先查现有公开 `identity_workspace_contract` 测试入口与现有合成来源夹具，新增独立公开storage red。当前真实入口 `crates/storage/tests/identity_workspace_contract.rs` 第9行路由 `modules/fund_pending_source_contract.rs`；后者fixture约132行/request约238行。本轮只读这些片段，没有新增storage失败合同，也没有声称storage已绿。误猜 `identity_contract.rs` / `financial_audit.rs` 的只读文件不存在和PowerShell glob搜索错误不是业务red，下一不要沿误猜路径。

现有 `crates/storage/src/fund_pending_source.rs` source/boundary/evidence/prepare均私有；约104–152行已有账户原件/profile审计、真实facts/orders/confirmations/terminations rowid前缀、canonical与身份事实一致性及same-profile完整性。下一个实现应复用其已审计职责而保旧申购序列化/指纹，不复制第二套未经对齐的历史真相源。精确catalog/fund必须由本人选定的既有已审计基金声明/规范基金身份绑定，核对同账户/profile/currency与原件，不接受UI任意ID或按代码猜映射；无可证明范围仍Unknown/拒绝。

确认前事务复核所有真实发布前缀/原件/配置，同毫秒新增请求/确认/撤单也拒stale预览；已确认同ID完整内容重试幂等，失联仅complete精确对象读核对，不用第一页未找到判不存在。旧receipt/订单/结算/现金哨兵精确保留，新增独立记录不得修改旧Source/Receipt v1或schema5。恢复沿完整金融语义审计，重哈希/缩前缀仍拒；同Keys真实恢复重开只读可查/禁prepare-confirm。必要后续存储ADR明确表与兼容，不以本核心ADR冒已实现。

完成该本地闭环再依总审计完整G01–G24推进其他未闭合项；唯一采用取代仍须独立ADR及明确本人决定，不擅实现。真实资料/本人业务GUI/设备/正式数据/凭据/provider外发/发布及所有环境永久connectedAndroidTest门禁保持。所有源码/测试/文档/临时脚本手工apply_patch，每命令显式checkout或UI子目录workdir；禁父Git/subagent/并行coder/worktree/reset/clean/缓存复制，全部WIP保留。
