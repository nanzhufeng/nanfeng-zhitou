# M3 成本历史关系与本人恢复审阅：限定工程闭环已绿，旧v1库实物仍缺

2026-10-11 16:32 +08:00；ROOT01a08ba0只读协调，writer01a129ec唯一业务执行。预检与本轮actual turn_context01a129f2-9519-7561-bf89-8768a75a23fe均sol/medium/never/danger-full-access；ROOT/self完整guard通过。完整MASTER MC00–18、11模块、G01–24、M0–M5、MC17保持，M3前不跳M4。原1731及成本WIP全保，无reset/clean/stash/commit/push/release/外发/设备操作。

## 用户结果与现代码

治理见ADR_M3_POSITION_COST_HISTORY_INTEGRITY_20261011。原v2回执只用自身confirmed_account重算数学，伪造A→同币同数量同成本B、重算receipt SHA/input SHA仍通过Backup，公开Native业务red已证明。新增独立原Trade/Cash关系审核，共用FileReader、原现金/经济事件及旧Raw/parser，既有回执冷读、Backup和认证恢复审核均拒绝该B伪造。

原合同不保证毫秒严格递增。新增可缺省confirmation_prefix只冻结原现金账户日志through_seq/前缀Hash及原已确认文件ID成员，无Schema/映射系统/金融模型新增。原历史回执按原成员和知悉边界读取，后来合法确认不会把原Unknown升级；时间恰好落在后来事件recorded_ms的碰撞候选仍由原序列排除。此候选是独占合成库的回执副本，非GUI同毫秒实录；不改原事件时间，不靠sleep，不校准原金融数据。旧v2缺prefix的Unknown保持Unknown；旧v2已声称确认的关系有原时间锚定，不能冒称拥有新增序列级因果证明。

同一闭环还修复正常恢复只读无法读持仓回执的问题：原Mobile Runtime活跃broker source句柄以及Storage写权限门禁均曾拒读。仅本人已认证恢复工作区的BrokerPositionReceipt不要求live provider；Storage读仍强制原human identity域、owner、Hash与关系。全部生成/解析/写入门禁保持。

正常RecoveryPanel增加低频“恢复库已归档持仓回执”折叠区。BrokerPositionRecoveredList只允许readonly恢复库，先原audit_facts，再按id升序最多100条/稳定next；没有source/网络/写入参数。用户无需记住Raw/Receipt ID即可列出/展开原记录。主内容为数量、成本、状态和历史范围，技术原JSON放默认折叠的次级详情，不删原件。普通活动库不能借该列表绕过来源核验；wrong owner/access、注销旧grant、资产Close后均拒读。Ledger只在unlocked且readonly时传candidate；owner/candidate变化与卸载清空内容、丢弃晚到回复。原功能审阅ibkr_month_parsed_source已同步入口、建议与理由，无常驻导航。

## 真实旧v1证据边界

原件service/m3-position-01a12446-final-dto.json，35,359字节，SHA589cac1abd3e1eabaa64df331394e598ef52d3151d69fc0c39dcbb94c9d9a31d，与原Native收据独立匹配；三条回执原字段没有cost_proof，原parser包含ibkr-flex-position-source-v1。没有改此文件或制造None回执。最终直接用三个原DTO证明历史数量标签，不称成本已比较。

原Native Fixture用TempDir与内存Keys，成功退出释放原库/恢复包。当前已核旧DTO不含数据库原行JSON/Hash/原Raw文件或可用认证包；known QA service中两份nfzpublic仅2026-10-06元信息，未与本旧v1收据绑定，不用它们冒充该库历史。真实旧v1库原行/Raw/旧parser冷读及原认证包恢复仍未验，不能从字段default/skip-none或DTO消费泛化实物恢复。材料层缺口保留，不索要真实金融资料。

## 最终证据

轻量总收据：.runtime/android-identity-qa/m3-position-integrity-01a129ec-published-closure.json。

- 原Runtime source-shared开发binary，非App/ARM/手机IPC：m3-position-integrity-01a129ec-published-native.json，exit0/complete/sourceStableDuringRun，**6.46秒**（前完整编译绿28.83秒，目录final-native-native.json）。原9条v2回执恢复原行字节完全相同；逐条恢复只读读回、原现金/成交/Raw/Frozen不校准；序列碰撞、伪造B备份/冷读/认证恢复拒绝、列表/权限与普通source拒绝均通过。旧summary matched1/difference1只指原基础子集，不当九样例总数。
- 35项声明输入核对；实际EXE SHA **d7edc92288ab070f1af923baea4f619fe3854aa61fc296e31f0edcca90f163f8**。最终DTO service/m3-position-integrity-01a129ec-published-dto.json，SHA **567dc9f0ed1fcfd8297d4f37a84248e312ccfb8121eece1447d73ca71c357f32**；九条恢复页及完整readonly/location元数据来自实际Native响应，不手造Finance DTO。
- ROOT随后要求原JSON次级默认折叠，只改RecoveredPositionReceipts.tsx与前台断言；按ROOT指令未重跑未改变的Rust，也未重建App。当前Native35项中仅此TSX与运行时绑定不同，全部Rust/原EXE/DTO独立仍匹配；当前前台六文件Hash另绑定在published-closure。不能把35项当前全匹配或原Native包含该最后前台修改说成事实。
- 当前published DTO消费者 **14/14零skip，4.3517874秒**（新11+真实旧v1三条）；正常RecoveryPanel实际DTO入口/负例/epoch/技术默认折叠 **4/4零skip，1.6478124秒**；相邻原月档入口 **1/1零skip，3.3090362秒**在final.log；最终TS **exit0**。Node逐子进程2048、test-concurrency1、串行。
- 已认证损坏关系包由原ManagedVault.create_recovery_backup真实加密认证产生，原Runtime RecoveryPrepare的FinancialRecovery领域门禁拒绝。不是坏SHA/坏密码/手工DTO替代。financial_migrations仅开放原Schema目录只读访问，低层传输永不代替领域审核。

## 红灯与诊断留存

所有日志/收据在.runtime/android-identity-qa及service：red首轮rusqlite依赖编译失败3.84秒；red2真实B伪造业务红20.98秒；green1拒绝后驱动未reopen，旧grant导致IDENTITY_MISMATCH；green2首次关系审核及认证恢复绿30.56秒；green3 restored未声明mut编译失败；green4直接打开Runtime仍持锁的恢复库InUse，后正常Close再独立读；restored-read-red25.92秒真实CancelledOrStale；green5先修Runtime仍因Storage写门禁拒读，diagnostic明确BROKER_READONLY_WORKSPACE；green6序列与九条SDK恢复绿30.49秒；inventory-green57.66秒完成正常列表原链；final-native28.83秒；published6.46秒。

前台初轮13/14：旧v1第三条属修订Raw，却驱动一律使用顶层旧parsed；改为原entry.parsed，未改原DTO或产品校验，最终14/14。所有失败留存，不算成功层。没有触及资源停止阈值，也未扩heap/分页/杀外树或改安全设置。

## 资源、未放行与下一步

固定D:/CodexBuildCache/nanfeng-zhitou-target，jobs1/offline；原Native门槛6.5GiB启动/3.5停止/600秒不变。最终published最低可用commit12,275,892,224字节（11.433GiB），自有树峰132,349,952字节，ownResidualPids=[]；前完整轮最低7.415GiB，峰3,142,598,656。只控制监控器自有树，无AVD/设备/connected/黑窗/editor/browser操作。35项非完整依赖图，构建特征/原共享bin依旧由原monitor校验。

现旧APK7227acab/e80ede87仍为成本修改前证据，不用作当前App或手机。未做当前App/ARM、真实手机GUI/8owner/折叠、真实IBKR、服务端真实设备撤销、正式发行身份验签/交付或长期试用。库关闭与注销旧grant负例不是服务端设备撤销实测。

下一由ROOT安排唯一owner：先回核本当前源码、Rust与前台分层绑定及状态，保留旧v1实物缺口；如有可靠历史包再按原认证/只读入口验原JSON/Hash/Raw，缺材料暂跳。同一用户恢复界面手机层与完整账户/基金/Short/乘数/NAV/公司行为等MASTER余项保持，不反复重跑当前绿枚举，不直接跳M4。资产关闭/恢复区显示已静态与组件契约验证，实际手机入口仍未验；普通活动库的离线历史入口未扩大，不声称新增恢复列表覆盖它。

回滚只撤本历史校验/可缺省前缀/只读列表与相关前台增量；保留原1731及全部成本WIP、原Raw、金融事件、旧包和失败收据。源码/构建/测试至此停止，仅文档与只读门禁回核，最终completedidle交ROOT；不自建任务，不外发。

最终回核：guard ROOT/self sol/medium/never/disabled完整匹配；预算WARN **61.14% / 有效358024 / 2轮**，原JS官方终态与全流SHA自动刷新父证明成功，未改安全配置。现场1738WIP；workflow HARD_ERRORS none，AGENTS长度软警告保留。GlobalMemoryStatusEx可用commit11.511GiB、physical32.386GiB，C66.703GiB/D260.805GiB，Java0、固定缓存存在；仍不达AVD12.5，不启动。根协调者等待本轮官方completed/idle后移交，不将文档里的idle声明当工具状态。
