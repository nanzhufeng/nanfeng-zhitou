# M3 持仓单条来源只读对账：资源停止，未完整放行

2026-10-10；ROOT01a08ba0只读协调，唯一writer01a12402。完整MASTER/MC00–18/11模块/G01–24/M0–M5/MC17保持，完整M3前不转M4。旧G03指令作废，未自建线程或消息ROOT。

## 已实现与证据边界

原ReconcileFile是CashCheck，不能当positions/NAV接口。新增MC13最小ADR（ADR_M3_POSITION_SOURCE_COMPARISON_20261010.md），复用原Ledger.read_at→LocalLedgerView.positions；新增broker_position_compare/receipt公开Finance接口、原Mobile Runtime允许列表及source/owner/access门禁，Schema68独立加密不可变回执表。没有另造投影/数量公式、校准事件或NAV。

原月档卡新增低频持仓对账：本人明确源Conid→完整稳定listing、本地原币账户、报告日期的本地时刻/UTC偏移、已交收或交易日数量口径、single_record覆盖和依据，独立勾选。缺mapping/时间/口径时待补。原 Stock/Long/乘数1来源可比较该单条原数量；本地投影缺失或未覆盖资产语义为Unknown，不補零。成本、完整账户覆盖及NAV不冒称一致。来源与本地输入已变时UI标历史，不代表当前已对账；Unknown仍待补。

回执保存Raw/parsed/parser/hash、完整原记录/映射、原投影及输入basis、as_of/known时点。已有command id先核输入；不同mapping拒绝COMMAND_CONFLICT。同id同输入冷读不重算旧回执。源新版阻止旧Raw生成新对账；旧回执保持且source_current=false。local_basis_current按原Ledger.basis比较，真实金融变化的补充合同尚未跑绿。

入口行为red：1/1因正常parsed来源没有该入口失败；随后入口待补/禁默认映射与时点合同1/1通过。真正Native DTO消费测试已写（BrokerPositionNativeDto.interaction.mjs），**未执行**，不能把入口绿灯冒正常App旅程。

## 最后成功 Native

`.runtime/android-identity-qa/m3-position-01a12402-current-native.json`，**25.53秒、exit0/complete/sourceStable**，私有log SHA3482c2b81b52434d820ba449509868f77691e014cc0a23e8b0d197842e9e4992。14声明输入不是完整依赖图；随后仅新增Native assertion的真实本地金融变化合同，另有功能审阅文案同步，因此这个收据不是当前全部源码绿灯。

已核原公开Runtime/真实加密Ledger：原自有2股对来源2股matched；来源改3股对原2股difference且不校准；已定义证券却无本地投影为Unknown/null而非0。错Conid/声明证券币种EUR拒绝（不是第二真实EUR账户映射演练）、owner/access拒绝、同id改mapping冲突、重复/冷回执精确。Raw改版拒旧Raw新比较，旧receipt内容精确且source_current失效；只读恢复库经原broker上下文拒绝。比较阶段原Cash/Trades/旧Raw metadata保持；没有已存Frozen夹具，不冒其完整审计。

原合成现金独立常数799.25=1000+旧夹具0.25费用退款−2×100−1；前期错误799期待已纠正。修改真实夹具+1现金后的local_basis_current补充合同首次因order0不合法失败；已按原接口改order1，但随后资源停止，**未验证该新增分支**。不可将声明summary字段当已发生结果。

TypeScript最后exit0为`service/m3-position-01a12402-ts.log`，在历史/Unknown提示后续修改前；不冒当前最终TS。前一M3 cashflow/Interest绿证据仅各自阶段，未重复旧月钟、Interest14或Market设备，不冒新源码App/ARM/手机/签名包。

## 停止原因与失败保留

最新`m3-position-01a12402-closing-native.json`：exit1、stopReason=commit-low、complete=false、sourceStable=true，30.82秒；初始可用提交7157325824、最低3663065088，低于原停止线3758096384，保留原start6979321856/stop3758096384/600秒/jobs1/Node2048门槛。finally仅停止自身进程树；事后cargo/rustc/native合同残留0。没有重试、扩大内存、改分页文件或停止未知进程。

只读资源快照显示多个现有应用占用较高（XZDesktop、ChatGPT、codex、x264、抖音、Chrome）；它只能说明同时占用，未定位单一根因，未操作这些进程。最后编译中断，不执行依赖DTO消费者。

其他失败收据first/second/third/fourth/verified均保留：mutable database读取的&self签名不适用；合成XML误用quantity/LONG而原解析器要求position/Long；漏掉旧夹具0.25退款；遗漏Mobile操作允许列表；补充现金事件order0错误。均核原接口修正，未放宽parser/金融字段规则；没有用环境/编译失败伪造业务red。

## 必须继续的最小安全顺序

1. 先只读核资源占用与是否存在其他构建，定位commit-low原因；未解决前不重复构建/测试，也不靠降低门槛通过。当前全WIP和固定D缓存保留。
2. 在根因/足够资源已确认后，由唯一writer继续本增量：当前新增本地真实金融变化使local_basis_current=false、旧receipt不可改写的Native分支；源码/成功收据/私有DTO绑定后才跑真正前台消费、当前TS与必要相邻入口合同，不重复cashflow/Interest/月钟。
3. Schema67→68旧数据迁移、Schema68新增表backup/restore内容审计、已有Frozen保持仍未验证；需要补最小独立证据。当前只证明备份恢复的broker操作拒绝，不代表新表完整恢复审计。当前回执表未纳入financial_recovery特定audit_facts列表，需核恢复/审计协议与兼容，不宣称已完成。
4. 同parser/同Raw重建若字节完全相同，不应强行标过期；真正parser版本/内容变化的source_current失效仍待独立合同。完整资产、Short/乘数、覆盖缺口与NAV后续按MASTER继续。

原门禁最近SELF **WARN60.94% / 有效375725**；原父归档/真实官方终态/streamSHA和逐字段继承账核验，首请求费用/当前上下文不扣除，模型权限guard再次通过sol/medium/never/danger-full-access。停止源码/构建/测试，仅安全收据与短交接；终态门禁另存，不拿此数冒终态。

最终原SELF门禁 **WARN65.26% / 有效410804**；真实父证明自动刷新并保留旧证明，权限未改。最后成功current-native收据SHA4a4a22c1abe1988f2dfbb2869d275f4d9b1ae1f9a760e85eb46e34e10535b47e；14声明输入当前2差，分别新增Native断言与功能审阅文案，仍不代表完整依赖图。stop收据SHA3ea67559500ac79eddb9523d1a5b7d80281afcb8c682ed6977323a9facc5d3be；最新完整状态见m3-position-01a12402-closure.json。此后仅收据回读，不再源码/构建/测试/设备，交ROOT完成idle协调。

设置现有ibkr_month_parsed_source功能审阅已同步已验与待验边界，无常驻导航。全WIP/真实Raw/旧Frozen/密钥保留；AVDclosed、原D userdata未操作，无主手机/connectedAndroidTest/真实源或数据注入、安全/记忆改动、reset/clean/stash/commit/push/release。回滚必须逐增量评估，已建Schema68不能删真实表/数据；不清凭据/缓存来掩盖停止。完整持仓、M3、MASTER均未完成。
