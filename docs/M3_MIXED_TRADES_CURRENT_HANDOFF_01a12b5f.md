# M3 混合交易月档：当前工程状态与资源阻断

## 2026-10-12 最新：混合交易 Runtime/cold 真 DTO 与正常消费者限定通过

仅修共用fixture：原公开费用预览/取消/明确确认/重复回执/cold链建立账户关系，生产mapping、金额/FX/SQL/serde不改。来源审阅前后完整财务快照精确相同（Native仅排除外层读取时钟）；独立Fee来源明确确认后现金1000→1000.25、唯一1条cash event、0条未知交易入账，不称来源审阅自动写账。

最终tag m3-mixed-trade-fixture-final-native-01a12b5f：exit0/9.5978215秒/Rust8.02秒，监控complete/sourceStable/monitorDependenciesStable均true，stopReason=null/cleanupErrors=[]/残留空；33样本，最低GMS8844886016B，rustc观察private峰2621997056B/OS峰2967244800B。原阈值/profile/features/cache保持。真实parsed→覆盖partial/NAV明确unknown→释放独占锁→cold parsed与NAV receipt精确成立。EXE62826496B/SHA2a6e0200aa2863fe4959a6bf931e74dae1d547e4e6dc4cac7e4a318a91bd444e；完整DTO SHA4adfcaa5fda30b2bda580132388d03ac8b06b120c7d4084b5398b34aca7c6057。final-binding JSON核当前23声明输入/7监控依赖、exe/DTO/cold/快照/独立费用与最终前台测试hash；非全deps图。

前台14/14、0skip/4.6147399秒，m3-mixed-trade-real-dto-ui-final-01a12b5f.log。STANDARD/MIXED仍指旧持仓真实DTO；新增MIXED_TRADES独立指上述新完整DTO。新单独消费测试核cold exact、原快照/费用唯一0.25、未知行/字段/默认折叠/无写按钮及覆盖/NAV的partial/unknown中文gap。生产Core/TS没变，原9项Core/TS不重演，不用旧/纯UI fixture冒新证据。

本轮red保留：共用辅助函数漏局部F类型别名，4.9511165秒/exit101/监控complete，未进入Runtime；参数显式crate::ledger::Request后得正向，不是资源刷绿。UI首轮误期待Native已排除的as_of_ms；改为明确字段缺省、两完整归一化快照精确及费用后真实时钟安全整数，原red日志保留。编排wd缺失发生在派发前，无测试执行。契约文件由e37a0df7…→dc8d62cc…→最终参数修正SHA，分别见fixture-change与fixture-syntax-change JSON及final Native源hash；不再声称最终函数全程字节未改。此前harness分割的未改hash事实仅属其原阶段。

只放行本合成工程Runtime/coldDTO/组件层；不是GUI/Android IPC、手机/当前QA App/真实Query/基金类别/发行签名/完整M3或MASTER完成。原Raw、备份、所有resource/functional/syntax/UI失败保留。1778WIP全保；最终原JS WARN62.05%/effective495049（context>=60%），fullguard一致/workflow HARD_ERRORS none。最低正向链已闭合，不再扩scope；本writer停止源码/测试/构建，官方terminal交ROOT完整主线。以下全部历史，不能覆盖本首段。

## 2026-10-12 最新窄 harness 收口：编译通过，公开确认前提仍缺

ROOT续派仅拆测试编译面并允许一次必要验证。新增同包mobile-mixed-trade-source-contract，全部Production Runtime/SDK/Vault/金融模块、foundation-probe+默认windows-app和原profile保持；只不编译本场景无依赖的dividend/order-review/PDF/market/system-clock QA断言模块。原source_assertions整文件/契约函数未改。原身份/OS fixture原样提取共用文件，综合bin仍保留全部入口；重组fixture回原综合源后SHA与前轮原文件精确相同，未复制业务/测试逻辑。App manifest只增加同名QA入口required-features=foundation-probe，避免自动发现的新QA bin进入普通App默认构建；未构建App，profile/default features无改动。

唯一tag m3-mixed-trade-narrow-native-01a12b5f，Rust编译17.67秒、总18.914061秒；监控complete=true/sourceStable=true/monitorDependenciesStable=true、stopReason=null、cleanupErrors=[]、残留空。实际公开契约exit101，失败于Coverage的BROKER_POSITION_CONFIRMED_ACCOUNT_MAPPING_MISMATCH；监控完整不代表业务通过。本run未触资源停止线，64样本，GMS最小7117078528B；开始9968828416/9980862464/10045448192B。rustc观察private峰2780913664B/OS peakCommit2798493696B，link峰2006343680B/OS峰2020769792B，归属总private最大2919624704B。相比上一原入口停止前rustc观测3525226496B，此次较低且编译完成；起始系统余量也不同，不能把差异全归因于harness或宣称已修内存泄漏。旧两个资源失败原JSON/log不改。

新EXE固定D debug/mobile-mixed-trade-source-contract.exe，62856192B、SHA C5F326FD1DD06707634DED671A970678260CEE423A7A3434656F3F9F3A5535FF。新实物DTO仅含raw/parsed/financial_before/financial_after/isolated_synthetic_only，SHA997c645e18974a527d83f6492c626da93ddc8d5b8ea1ea3cb33cf93c9411b41b；真实Runtime重建source-v3/unsupported交易1行及原财务快照断言前段成立。没有mixed_coverage/cold_parsed/cold_nav，不称完整cold正向DTO，不用它执行需完整DTO的13前台或伪补字段。23声明production/harness/manifest输入＋7监控依赖绑定，非全deps图；绑定小收据m3-mixed-trade-narrow-binding-01a12b5f.json保存实际exe/partialDTO SHA、契约函数未变及综合fixture重组一致事实。

已只读核确失败前提：broker_position_comparison.rs:114–115要求activity_cash_mapping(source.account,scope.currency)==scope.account；当前mixed-trade分支在原正常费用链前调用mixed_month_gap_readback。原费用正常确认链的broker_economic_confirm沿原ensure_activity_cash_mapping建立关系，其他模式原链仍保留。产品拒绝正确；不是新版交易解析Bug，不能放宽此校验或预置关系/数据库行。

ROOT下一最小增量建议：让本mixed-trade场景沿原公开费用预览/取消/明确确认/重复回执链建立合成USD账户关系，再到coverage/NAV/cold；复用既有契约逻辑，严格Stock文件投影仍拒绝未知交易。费用确认后原快照现金1000.25/唯一0.25事件与无交易需独立断言，不能保留不符前提的1000期待或删assert。本writer没有实施该修正或再次运行。后续取得完整真cold DTO再切换两个前台fixture变量，Core/UI/TS业务源码没变不重全部旧绿链。

当前1778WIP（1776原有加共用fixture和窄bin2项）保留；最终原JS OK54.31%/effective449542，fullguard一致；完整M3/MASTER、手机/QA App/正式签名仍未放行。本轮唯一验证已完成，无live编译/contract；停止源码/测试/构建，官方terminal交ROOT唯一后续派发，以下均保留历史阶段事实。

## 2026-10-12 最新续派收口：唯一有观测 Native attempt 仍阻断

ROOT新派发仅允许补观测后一次受控run。新增mixed_trade_resource_receipt与小mock（1/1、0.007秒）；AppBuildMonitor只附加已证明实例的observedPeakCommit字段，canonical归属/清理/complete判定不变。原3采样6.5GiB启动、3.5GiB停止、600秒、profiles/debug0/codegen64、固定D/offline/jobs1/栈8MiB保持；没有业务Rust/UI修改或并行编辑。

新唯一tag `m3-mixed-trade-observed-native-01a12b5f`：exit1、25.489150秒、commit-low、complete=false、sourceStable=true、monitorDependenciesStable=true、observationsError=null、ownership归属确定、残留空。原cleanupErrors三条instance-not-safely-stopped保持，不将残留空改成complete。87次有界resourceCheck、0丢弃、22声明Rust/manifest输入与6监控依赖完整哈希落盘；不是完整依赖图。无新DTO，未运行新实物前台消费；Core9/9/UI13/13/TS未改变且不重演，旧Core监控依赖另属原时点，不把新监控SHA追认到旧收据。

开始GMS三样本8683356160/8647823360/8644726784B。停止实际UTC2026-10-12T00:00:06.126438Z，阶段compiling-nanfeng-runtime-contracts：GMS3712229376B，比原线3758096384B低45867008B。独立GetPerformanceInfo为commit100361875456B/limit104077897728B/available3716022272B；与GMS差3792896B为不同调用时点观测，不能替代或放松GMS停止判据。

本run核验rustc实例187376:134362367821855110，观察private峰3525226496B、所读OS peakCommit3600150528B；归属总private最大样本3657580544B。首次到停止processSample的global commit增长4881702912B、归属private增长3632963584B，差1248739328B只标记未归因的观察差额（不同采样/指标口径，含外树及系统可能变化），不是可扣除预算或已证外树进程原因。此前96.37秒run无这些历史指标，原JSON不回补；新事实不反推旧峰值。

可证伪的最小判断：阻断发生于Runtime合同编译的已观察内存增长叠加系统commit增长，现基线不能维持原停止余量；没有编译错误或内存泄漏证据。下一仅建议ROOT核验测试驱动是否编译无关旁支及其可分割性，保持同一公共生产Runtime/断言/profile/缓存；或另行处理环境资源可执行性，不重试/fishing、不调整已经debug0/codegen64的设置、不停外树/增页文件。本writer没有执行该优化。当前cargo/rustc/contract进程计数0、exec已terminal，没有空等或第二run。

当前执行与完整M3仍Active；本交易工程闭环未放行，手机/QA包/发行签名未验。1776WIP全保，无AVD/ADB/真实资料凭据/全局/消息ROOT/新任务。最终原JS OK48.86%/effective405480，fullguard一致；此续派收口后继续官方terminal等待ROOT唯一派发，以下保留原实现阶段事实与失败。

2026-10-12；ROOT01a08ba0只读协调，唯一writer01a12b5f。开始1769WIP全部保留；HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY。完整总控范围持续Active，本交易纵向增量未完成，不转M4/M5，不执行继承G03。

## 当前实现与可定位事实

版本决策归ADR_M3_MIXED_MONTH_PARTIAL_TRADES_20261012.md。已新增StandardMonth source-v3/交易partial-review-v2，保留原严格Stock preview/project。未知交易独立保存身份/类别及经通用结构校验的原字段，不解释数量价格金融单位；所有行先统一计数/校验/跨类别去重。原账户、金额/币种/日期、重复属性/身份、Raw/总行数门禁保持。Native覆盖报告说明未核交易行数；NAV保存unsupported_source_trades且Unknown，冷审计要求该缺口和状态一致。

正常BrokerMonthParsedSource新增默认折叠、有界分页的未知交易来源，Raw切换卸载；NAV中文缺口、原功能审阅条目同步。原5底部/11模块/权限与金融写入口不变。当前QA APK只包含上一持仓增量，没有本交易增量构建/安装，不借旧包证明新源码。

## 已运行证据

- 真正公共Runtime red：m3-mixed-trade-red-01a12b5f.log/json；原本人Archive→ParsedRebuild返回BROKER_MONTH_STANDARD_SCHEMA:Trade(UnsupportedSchema)，exit101、21.3067187秒、监控complete=true/sourceStable=true/归属确定/残留空。
- 首轮Native green编译已terminal：m3-mixed-trade-green-01a12b5f.log/json，exit1、96.3695245秒、stopReason=commit-low、complete=false、sourceStable=false、ownershipUncertain=false、ownResidual为空。cleanupErrors三条instance-not-safely-stopped保留，不能把残留空改写成complete；没有新正向DTO，不回补或覆盖失败。
- 窄Core **9/9、0 ignored**：normalize合同5项（含新混合行校验与旧strict拒绝）、statement合同4项（含旧Native v1及v2实物source/hash精确）。m3-mixed-trade-core-01a12b5f.log/json；exit0、22.8457133秒，Rust22.11秒，原监控complete=true/sourceStable=true/残留空。未知行大量负例触原Raw/总行约束，不单独声称达到10000行分支。
- 前台最终 **13/13、0 skip，4.2960211秒**，m3-mixed-trade-ui-final-01a12b5f.log；新交易正常月档展示/折叠/无写按钮/Raw清空/字段身份检查/41行分页使用明确UI-only fixture。两fixture环境变量指向上一真实m3-mixed-month-audited-native-01a12b2a-dto.json，仅证明旧持仓相邻消费，不是新交易Native DTO。初轮UI重复key警告已以独立前缀修正；最终同key警告0。
- TS exit0：App自身node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit，m3-mixed-trade-ts-01a12b5f.log。
- 当前14份本轮声明源码/测试输入哈希绑定：m3-mixed-trade-current-source-01a12b5f.json，nativePositive=false/deviceUsed=false。不是全依赖图或App源码绑定。

## 资源与输入归因

Native green开始三次可用commit为10257973248/10223022080/10219339776B，均越过原6.5GiB门槛；日志已完成core/storage/market-data并到runtime-contracts编译，在第96.37秒原GlobalMemoryStatusEx可用commit小于3758096384B触stop。不能推定为Rust错误或产品失败。

原AppBuildMonitor在内存持有samples/peaks，但原混合月档wrapper只保存finish()结果与开始三采样，未将processMetrics/峰值/停止点global写盘；该已终止Popen无法恢复这些内存对象。已有持久收据不能量化归属内存峰值或global差额，明确为未记录，不用之后Get-Process快照冒充当时峰值。只读核当前cargo/rustc/本contract实例计数0，没有live exec/Popen句柄；已终止句柄未空等，没有Native重试、外树操作或分页文件变更。

sourceStable=false当前对比具体变化只有BrokerMonthParsedSource.tsx：Native编译期间加入前台字段身份校验，随后只在前台修正key前缀。green声明中的Rust输入当前仍精确匹配；不能虚改stable或为相同UI修改重编未变Rust。Core运行期间声明输入稳定；最终UI独立绑定上述当前源码receipt。

固定D缓存/offline/jobs1/临时子栈8MiB、Node每子2048，原6.5开始/3.5停止/600秒未改。C58.74GiB/D259.25GiB起始空间；core是窄不同seam，没有重试已停止的Native。ROOT先前AVD9.57<12.5资格事实沿用，未重新采样、不作本轮设备资格。

## ROOT下一安全动作与边界

先处理Native资源可执行性及持久指标缺口；依据实际资源事实由ROOT单独派发，不循环重建或门槛fishing。必要正向命令仍为原公开Runtime：

`python .runtime/android-identity-qa/m3-mixed-trade-01a12b5f-monitor.py <新的唯一tag>`

底层是scripts/cargo.ps1 run --profile test --offline -p nanfeng-runtime-contracts --bin mobile-broker-source-contract --features foundation-probe -- --mixed-trade-month。当前driver已在parsed/财务快照保真后新分支要求strict file投影拒绝，继而coverage/NAV→drop/cold parsed与NAV精确回读；尚未运行通过。不要因新交易存在再跑旧整套持仓、费用、恢复绿链。拿到真正新DTO后将两个UI fixture环境变量改为该DTO进行必要消费验证，不能拿旧v1或fakeDto代替。

正常公开Runtime正向/cold/newDTO及其前台消费均未验；新的NAV缺口冷审计未有正向收据或归档腐败负例。本scope完整M3仍Active，真实IBKR/Query、未知资产全部字段、基金真实类别/组、正常手机/两屏/8owner/折叠、发行签名与正式交付继续未验。未触AVD/ADB/connected/主设备/真实资料凭据/API外发/发布/浏览器编辑器黑窗；没有子代理/worktree/reset/clean/stash/fork/新任务/消息ROOT/全局或记忆改动。

状态更新前快照m3-mixed-trade-project-status-before-01a12b5f.md；workflow HARD_ERRORS none，长度软警告保留。fullguard ROOT/self sol/medium/never/disabled，fingerprint d12700b52885ce0aa254aa4a6878ffde0ed64de8349a4afbabb3bb2f7e865906；新回合actual turn_context双方sol/medium/never/danger-full-access精确一致。原JS真实父归档证明+UTC刷新，计数/阈值/安全/SQLite不改。writer收口后停止源码/测试/构建与目标运行，官方terminal交ROOT唯一后续派发，不自接续。

收口原JS **OK44.76% / effective370868**，最终fullguard仍一致；1773WIP（1769原有加新UI组件/旧v2来源实物fixture/ADR/本交接4项）全部保留。当前14声明输入与receipt再次只读核齐。源码摘要提取曾被截断导致JSON解析拒绝，补丁曾因同文件多操作/段落顺序校验拒绝；缩窄提取并合并/按顺序更新后成功，不据此伪造业务红灯或修改安全设置。此后停止源码/测试/构建，等待ROOT唯一派发。
