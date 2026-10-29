# M3 持仓单条来源对账：当前限定闭环已验，完整 M3 未完成

2026-10-10；ROOT01a08ba0正式移交唯一writer给01a12446，ROOT仅只读协调。当前阶段结束后停止业务源码/构建/测试并结束idle，待ROOT核预算安排下一同类结果；不自建线程、不消息ROOT。完整MASTER/MC00–18/11模块/G01–24/M0–M5/MC17保持，完整M3前不转M4。旧G03任务不执行。

## 当前结果与依据

权威轻量收据：`.runtime/android-identity-qa/m3-position-01a12446-closure.json`。当前Native是`m3-position-01a12446-final-native.json`，**45.56秒、exit0、complete/sourceStable**；当前前台绑定是`m3-position-01a12446-final-frontend.json`：真实Native生成的DTO消费者 **5/5、0 skip**，邻近原持仓入口 **1/1、0 skip**，当前TS **exit0**。这只是原Runtime/原加密Ledger/实际DTO→组件的工程层，没有新普通App/ARM/设备或真实IBKR来源证明。

当前固定缓存Native EXE SHA **ea8741fcd8fa1866dd2ccd86c677e39034554833e944023d564d3affb6bf1b61**；DTO SHA **589cac1abd3e1eabaa64df331394e598ef52d3151d69fc0c39dcbb94c9d9a31d**；Native收据SHA **5a6b704d4e45b8e5e0f8b8022a9338b08f247cc501d78ecb3a5121296b172241**，前台收据SHA **befe8cbda52bd49ed9f1de3b88996ad8c5d67611543f0ac0a266120cd8ec29d8**。声明源码清单20项在最终回核零差异，不是完整依赖图，不把清单一致冒完整App源码验收。

前一成功轮29.04秒及前台5/5+1/1/TS是保留的历史证据：当时EXE SHA **5f76f3cb947e5db0f9ec9150fe0ecf9deaa2601ccf98cb9e98fe666024081ea3**，当前固定路径已被最终合法重建替换，不能再称该旧hash为最新产物。没有复制整套缓存。

## 实现与独立合同

原Schema68表此前未纳入恢复内容审计。本轮新增broker_position_comparison::audit_facts，接入backup_finance和financial_recovery::audit：核回执/hash、身份/账户/原币/时点、command输入、原Raw字节和历史parser/parsed/record映射、已存投影字段一致性。审计历史来源，不用最新Raw/当前投影重算旧结果；不改旧Frozen或已有恢复摘要序列化协议。旧库没有Schema68表时正常兼容。

原公开Runtime新增order1现金+1后，原现金799.25→800.25；旧比较local_basis_current=false而source_current=true，旧receipt完整内容不改写。正常同Raw/同parser重建与旧ParsedMonth完全相等，旧回执保持当前；Raw真实内容2→3数量变化仍拒绝旧来源新比较、标旧回执来源过期。

合成旧库迁移：只在本人独占临时库移除空Schema68表及其单条catalog记录，保留原1–67校验链、账户、原Cash/Trades/Raw与原公开生成的cash-only Frozen；随后按原Runtime正常重开迁移68，全部原内容保留。这是构造的独立加密Schema67夹具，不是用户旧库或旧包升级。

正常加密备份→隔离恢复后三份对账回执的完整六列（含原JSON字符串、SHA及输入hash）精确一致。原恢复库的公开broker读取仍拒绝；拒绝后Runtime正常锁定，驱动从已记录的独占恢复库位置只读核表，再重新获取本人主库授权。主库故意损坏一份回执SHA后，正常备份拒绝BROKER_POSITION_RECEIPT_INTEGRITY；仅恢复该合成SHA并重新授权。没有制作/验证“重新认证的恶意恢复包”，不得泛化该负例。

既有Frozen的完整JSON值在迁移、恢复、后续金融变化与Runtime cold后精确相等；不冒原SQLite文件字节逐字相同。原2股对来源2股matched、来源3股difference、缺本地投影Unknown/null而非0、wrong Conid/声明币种、owner/access/readonly、command冲突与重复/cold原合同仍通过。错误币种不是第二真实EUR账户映射演练。

现有ibkr_month_parsed_source审阅只同步上述已验/待验说明，原低频入口及无常驻导航保持。说明同步后的最后一轮Native/DTO/TS收据已与当前指纹绑定；此后按ROOT要求，说明文案修改不再重跑Native，生产Rust与受改前台范围分开记证据，遵守MC18.5。

## 红灯、资源与保护

本轮保留两个不同红灯：185.17秒编译E0433（Native驱动引用未声明rusqlite宏）→改用既有SQL参数数组、不新增依赖；83.08秒实际Native在预期只读拒绝后驱动继续使用旧grant，IDENTITY_MISMATCH→按原Runtime锁定语义修正自有恢复库核验/正常重新授权。不是产品权限放宽，不能把这两次称资源失败或隐藏掉。随后29.04秒通过，说明同步后45.56秒最终通过。

原commit-low根因未定位单一进程：预检物理可用34.6GB但系统提交已用95.4GB/限104.1GB；只读PrivateBytes与kernel池、事件2004显示提交压力，不能称物理不足。2026-10-08事件的XZDesktop64约22.18GB提交与当前不同PID约3.91GB是历史与当前不同快照，未因此关闭无关应用或断言当前单一泄漏。部分进程PrivateBytes合计不能覆盖全部系统提交。

新鲜连续3次提交余量均高于原启动线；最终最低7014977536，未触及原停止线3758096384。原start6979321856/stop3758096384/600秒/jobs1/Node每子2048保持；固定D缓存和原tmp保持，Rust栈只对子进程临时8388608。所有进程控制仅自身树；最终cargo/rustc/Native残留0、AVD0。无分页文件/安全调整，无关应用未关闭。

## 下一步与未验边界

本限定增量结束，不继续扩主线。ROOT核当前预算后安排下一个最小M3结果：真实parser版本升级的历史回执判别独立合同，或完整资产/Short/乘数/覆盖矩阵中的一个主能力，先据MASTER与实际缺口选择。成本、公司行为、完整账户范围和NAV不能用单条股票或现金替代；完整M3前不跳M4。

新ARM/App/隔离设备/正式签名包与实际验签、真实IBKR源、真正旧包/用户旧Schema迁移、长期恢复/异常包矩阵仍待合适批量验收。当前测试Native属foundation-probe工程合同，不是用户正式交付；旧QA包也不是本源码新包。

全WIP保留（收尾记录当前数量，不能用旧821/1701作未来事实）；真实Raw/Frozen/密钥不动。无主手机、connected*AndroidTest、AVD操作、外发、reset/clean/stash/commit/push/release、全局规则/记忆修改。回滚只能逐增量撤本轮audit调用/函数和驱动辅助/文案；不删真实Schema68表/数据、不清凭据或缓存。旧交接01a12402及其失败证据保留作历史，不覆盖当前结果。

收尾原编排门禁 **OK51.13% / 有效377516 / 2轮**；首请求费用/当前继承上下文不扣，70%/100万/25轮保持。该数是写closure前的真实审计快照，不伪装官方completed终态；ROOT随后核idle终态。父官方notLoaded/inactiveStatus+completed、只读归档streamSHA6faface8已核，旧证明保留。工作流审计HARD_ERRORS none，既有AGENTS长度软警告保留。收尾全WIP1702项，cargo/rustc/Native与AVD均0；此后仅回读收据，不继续源码/测试/构建。
