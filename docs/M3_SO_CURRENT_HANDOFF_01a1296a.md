# M3 SO：单后继原 Runtime 公开链限定通过

2026-10-11 14:05 +08:00。ROOT01a08ba0正式移交本聊天01a1296a唯一writer；ROOT保持只读。本阶段完成后停止业务源码/构建/测试、idle交ROOT，不自建线程。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17保持，完整M3前不跳M4。摘要见PROJECT_STATUS，边界见ADR_M3_SPINOFF_SOURCE_APPLICATION_DELIVERY_20261011.md；前未完成现场仍保留M3_SO_CURRENT_HANDOFF_01a12930.md。

## 当前限定结果

仅单个明确同币股票后继：真实Runtime公开Finance wire从合成Flex来源、人工父/后继及腿/条款确认、原档案、原应用、独立成本分配、原前后继重放、本人实际数量/时点/证据、独立交付至原回执。原2股/成本201，前继2股/150.75、后继1股/50.25；现金799.25及原成交/现金事件不变。未交付权益保持未入仓，独立本人确认后才position_booked=true。

同日无关SO不污染、当前组遗漏拒绝、错后继/成本/实际数量、wrong owner/access、未确认/重复交付、待交付预览Raw变版拒绝且未写入、晚到Raw变版拒绝新交付而旧Frozen/应用/交付回执保持、冷读及本人恢复只读均通过。读取ActionReport的known_ms是原Runtime当前读取时钟；两个派生查询指纹随它变化。比较仅排除/request/known_ms、/input_fingerprint、/position/input_fingerprint，验证时钟非倒退及64位hex指纹，其余全部输入、字段和金融结果精确相同。原持久Frozen/应用/交付Saved仍全对象精确比较，不能将查询指纹归一化称为原响应逐字相同。

原Runtime任何该类写入拒绝会锁定私人资料；只读负例各自经原RecoveryPrepare/Confirm进入，拒绝后核profile=null/access_id为空/mode=locked，不用会重新进入原库的通用deny helper冒称仍只读。旧Native SD Body作为合成固定来源样例进入核心回归，body文件SHA d179d3b4c5f47fb377f45fb0c2e8f9a072a17c6371fef195be0352331ae6f633、原DTO SHA1d1fe0a07bfde7a88303b9a9ad7590edaeae4b0a56c965b5c23147ce83d34962；原input.raw hash及Body精确重放。

## 根因与修改

真实Native暴露完整SO Review1026字节，原reason普通文字1000字节上限拒绝。保留诊断红灯reason-diagnostic-native.log及独立reason-core-red.log；没有缩短证据。核心保持普通文字1000，超过该长度仅有效JSON对象可至4096，先限字节再解析；适用所有来源对象，不仅broker，具体Review/身份/Hash/腿/当前Raw等校验不变。回归包括普通1001、对象1026/4096/4097、畸形/数组/标量/控制字符及旧Frozen，11/11零skip。不新增金融模型/Schema；新大于1000档案在旧软件重放兼容仍待普通App/升级验收。

新增Windows开发专用nanfeng-runtime-contracts包，只binary，直接指向原合同源码及全部原Runtime/断言，未复制金融实现或削断言。依赖/features/Windows配置/源路径在监控入口先与原App严格校验，不一致即失败；直接Runtime模块无CARGO_MANIFEST_DIR，Fixture供自有临时资料根。普通App manifest/生产profile/签名不改；workspace仅添成员与其原test package配置。Cargo.lock仅新增该本地包，旧包条目完全不变。离线metadata初次全平台因未缓存async-broadcast失败，限定Windows平台后通过，未联网补包。

## 最终证据

- 核心：m3-so-01a1296a-reason-core-final.log，11/11，零skip。
- SO完整原Native：m3-so-01a1296a-binary-only-final3-native.json，complete=true/sourceStable=true，16.84秒/exit0；真实DTO为service/m3-so-01a1296a-binary-only-final3-dto.json，SHA c75528e97e886df517fb45e8ace24abc480df6a1053f6a1eab83812f44f726d0。
- 待交付Raw变版：m3-so-01a1296a-pending-raw-native.json，2.69秒/exit0/未写入/冷读原应用不变。
- 必要FS/RS/SD原Native相邻：m3-so-01a1296a-adjacent-fs-rs-sd-native.json，12.69秒/exit0；含原组、锚点/标识修订、异常腿、Raw、冷读恢复只读。三轮开发合同EXE同SHA e2a776faf55fcba1d5843ea331c11049c75aa048ae10aec6e77007243b28f390，均无残留。
- 真实SO DTO前台：m3-so-01a1296a-actual-dto-ui.log，1/1零skip，总2.1066562秒；来源/原应用/交付丢回执仍按原token重读，实际数量不自动填候选数量。
- 当前FS/RS/SD实际DTO消费者与交付未知状态：m3-so-01a1296a-adjacent-native-ui.log，10/10零skip，总5.9617232秒；TS final-ts.log exit0。Node每子2048、test-concurrency1串行。没有手工或旧SD DTO代替SO。
- 以上均在.runtime/android-identity-qa。Native收据绑定workspace/App/新包Cargo.toml、Cargo.lock、core/source/application/delivery/原ledger/mobile_identity/SDK、前台/驱动及31个明确输入，monitor单独SHA/sourceStable。**列表不是完整依赖图**；当前源码回核一致。

## 资源事实及全部红灯

原01a12930 dev60.26秒commit-low归属仍未定位。其04:54UTC日志只至编译，无Running；该时段未查到事件2004，历史10月6–8事件不能冒称本次原因。test profile第一次66.63秒是新增断言漏unwrap编译错，最低6.22GiB、自有峰3.46GiB；精确核PID/父PID后清理本轮vctip178948，未杀外树。修正后33.66秒达到实际1026reason红；诊断17.58秒再实核1026。core red→green完整证据保留。

core修改后原App test profile31.69秒再次commit-low：初始10921422848、最低3723264000、自有采样峰3328962560；不能把全部差额当自有或外树private，精确停自有树、无残留。改仅binary包后不再触发停止，先42.34秒曝露读取时钟全响应比较错误，后18.39/15.91秒曝露Raw变版先于恢复/通用deny离开只读以及拒绝后已锁仍读旧grant的驱动前提，按原正常公开路径修正，未放宽产品权限或计算；第一次DTO虽生成但Native未绿，最终只用final3。

最终SO轮初始10963447808、最低4587401216、自有private峰3043266560；同步GetPerformanceInfo及外树PID/创建时间/内存记录。本轮ChatGPT.exe174508（04:28:37UTC创建）采样private从2488688640升5927923712再回落，增3439235072；与自有/global同轮时间对齐，是当前新增压力观测，不证明泄漏，也不倒推原失败归属。完整采样见各Native收据，汇总resource-analysis.json。固定D缓存/jobs1/offline/start6.5GiB/stop3.5GiB/600秒保持；13.5估计不设永久门禁。Private、OS lifetime PeakCommit、采样峰/增量与系统Commit分别报告，不等价相加。没有扩大heap/分页、杀外树或无限等待。

早期PowerShell UTF-8路径读取/诊断脚本括号错误与root错误TS路径Get-Item均只读驱动问题，随后纠正；最终TS从App node_modules实际exit0。失败日志和收据均保留，不称产品Bug已凭全部失败定位。

## 余项与下一步

当前仅本工程单明确后继SO通过；多后继/跨币FX/零碎股或现金、同证券对同日独立事件歧义及完整修订、完整M3账户/资产成本与NAV/恢复负例保留。M0–M2普通手机App/ARM/连续性/完整视觉、真实IBKR与正式发行签名验签、长期试用仍未放行；actualAppIPC=false，不将开发EXE或happy-dom合同称App/设备交付。缺真实材料暂跳对应层，完整M3前不跳M4，MASTER全部范围不缩。

ROOT下一从上述真实余项择一个最小完整M3用户结果；启动前核当前源码/资源/原guard及forkAdapter真实证明。依赖镜像或manifest资源引用改变须先回核，不无故重跑本轮全部绿灯。本聊天完成文档后停止业务、idle交ROOT，不自建线程/外发。

回滚仅撤本轮reason对象边界、源共享开发包/测试配置与对应SDK/边界回归，保留所有原1726WIP、SO/SD前工作、Raw/Frozen、失败证据和真实金融资料；不得清库/reset/clean/stash/commit/push/release。正式签名交付规则不变，所有connected Android测试及主设备Debug永久禁用。

收口ROOT/self guard --verify-permissions仍targetVerified/model/permissionsMatched=true，sol/medium/never/disabled及完整指纹一致；实际writer turn01a1296f-776d-7260-b756-4e8d8e62033b的turn_context同模型/强度。原JS/forkAdapter真实证明已刷新并在600秒内复核，最终OK 54.38%、有效314861、2轮；原始累计仅诊断。workflow前后HARD_ERRORS none，既有AGENTS长度软告警保留；当前1731WIP、cargo/rustc/合同残留0、31个声明源及monitor回核一致。终态机器收据m3-so-01a1296a-closure.json。本限定阶段完成后停止所有业务操作，idle交ROOT；后续只读回核不授权新业务或自建线程。
