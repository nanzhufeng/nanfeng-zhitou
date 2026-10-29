# M3 ETF NAV 最小工程闭环交接

2026-10-11；当前短状态唯一入口[PROJECT_STATUS](PROJECT_STATUS.md)，协议正文[ETF NAV ADR](ADR_M3_ETF_NAV_PROTOCOL_20261011.md)。完整MASTER MC00–18/11模块/G01–24/M0–M5保持Active，完整M3前不转M4/M5。ROOT01a08ba0只读，本writer01a12a6d唯一编码；没有新任务、子代理、设备或外发。开始1748WIP保留，旧G03接续不执行。

## 已实现与事实源

`crates/storage/src/broker_nav_comparison.rs`：新ETF显式etf-v3、PositionLink可选Conid（None省略）；ETF绑定本人已登记Etf/来源Conid/币种/有效时点，原股票继续mode-v2。实际估值/净资产沿原Ledger、PositionProjection、报价、严格FX、债务和原Trade/Cash账户映射，不扩parser、不新增Schema/金融模型或校准。新协议审核/当前标识与未知协议冷读拒绝同步；旧None/v1/v2语义与原幂等分支保持。

`mobile_identity.rs`：仅本人已认证恢复workspace的BrokerNavReceipt仅读取免live来源门禁；Storage恢复只读路径仅用原read_identity。普通来源和所有写入门禁保留。不是所有请求绕过liveSource，已知归档回执Native读通不等于恢复GUI已提供NAV发现列表。

`BrokerMonthNavSource.tsx`：本人选择已登记ETF时携带原来源Conid，明确原v2 ETF旧策略未覆盖提示；未知协议/错owner拒绝，身份锁定晚结果不回填。原featureReviewCatalog同一ibkr_month_parsed_source条目同步，无新永久导航。

## 正常公开Native与实际DTO

最初真实red **25.83秒/101**：原ETF与现金/报价/明确债务历史齐全仍unknown≠matched。在生产修改前用原Runtime正常生成原v2 ETF Unknown、原Backup/RevealRecovery；私有合成目录 `.runtime/android-identity-qa/service/m3-etf-nav-legacy-01a12a6d` 的old.nfz、recovery.txt与old.json只为隔离夹具，绝不上传或输出恢复材料。没有内部预置会话/手造旧DTO/重写旧包。

- ETF首绿green **77.08秒/complete**；最终final4 **25.81秒/exit0/sourceStable/complete**。独立原现金799.25+2份ETF×100=资产999.25，期初1000；报价105形成真实+10差异；原债务25使净974.25而资产仍999.25。缺报价、过期、错Conid保持Unknown；独立EUR10的外部账户/缺FX复合负例保持资产Unknown，不把该复合例称为单独FX因果隔离。未知协议重算SHA的自有损坏负例经实际冷读拒绝，随后只修复本轮自有夹具；不是伪造历史。owner/access拒绝、同命令冷读原回执精确。完整Statement/账户/Query认证均false。
- 当前Stock邻例adjacent **2.79秒/complete**：原mode-v2仍current、同原报价/债务预期与外部账户/FX Unknown，只执行前段窄例，不泛跑全套NAV。
- 原旧v2恢复restore-final4 **21.51秒/complete**：原RecoveryPrepare/Confirm/Open冷读、3条原JSON/SHA精确、旧Unknown及金额不变、写入拒绝。原真实v1库/旧可写库升级同命令未实测；新v3同命令已实测，原幂等分支未改。
- 最新同EXErestore-bound **2.68秒/业务exit0/sourceStable**，同样旧3条原字节/只读证明及实际DTO。但原监控器误归外任务VBCSCompiler/conhost而complete=false；保留PARTIAL，不改旧收据或靠重跑刷绿。此前restore-final4与当前13项声明生产Rust全部一致；它的EXE49159ee7不是最新测试驱动EXE，不偷称同EXE。
- 当前最终/adjacent/restore-bound EXE **0c305464d13a1acca274a995a58b445393ccb0f91ae956e02ee57368988e27c2**；ETF final4 DTO **e4527918c500c20cc05f47b6b81046f021432e9283d4483d4c1cc3e4b9cd213a**。全部为原源码共享Runtime CLI/合成依赖边界，非实际App/Android IPC。
- ui-bound实际消费者 **8/8、零skip、4.8212972秒**：当前ETF正常/差异/债务、真实旧恢复DTO、旧ETF提示、未知协议/owner拒绝及身份锁定晚回复。旧恢复使用自身原Accounts/Securities/SummaryScope DTO，不能把另一个合成库的scope拼成真实旧结果；输入来源Raw/Parsed SHA与当前原件相同，旧receipt原样消费，bridge仍受控。
- None/v1旧邻例仅复用01a1248e原实际DTO的legacy-0/1，**2/2、零skip、2.5635195秒**；没有新造None/v1或宣称真实v1恢复。月档正常入口 **1/1、零skip、3.6077602秒**；TS最终exit0。Node子进程2048，全部串行。

证据均在 `.runtime/android-identity-qa/m3-etf-nav-01a12a6d-*`；Native原监控6.5GiB开始/3.5停止/600秒、offline/jobs1/D固定缓存、8MiB栈保持。最终正常/相邻完整轮自有残留[]；minimumFreeCommit分别4527837184/7677210624，未触stop；不是AVD资格采样。

## 失败和监控停止点

恢复真实red为live源CancelledOrStale、随后BROKER_READONLY_WORKSPACE，才做上述限定读取修复。两轮debug驱动STATUS_STACK_OVERFLOW：先移出恢复分支，补FX/邻例后再次叠加大型原NAV函数导致溢出；最后ETF/恢复独立作用域在原8MiB下通过，不扩栈/heap/pagefile。最终仍有原quick_xml及驱动unused警告，未为警告重编译。

DTO初轮错误将cwd下相对路径当根；纠正后7/8，旧库scope误取新合成库导致失败，改用原恢复实际Accounts/Securities/Scope后8/8。补旧DTO元数据时故意只读拒写已锁定Native会话，错误继续读取导致IDENTITY_MISMATCH；重新本人授权/原RecoveryOpen后通过。首次TS路径指向根node_modules而模块缺失，最终使用该App自身typescript/bin/tsc通过。失败日志均保留，不冒称产品计算故障。

最新绑定监控startedUtc **2026-10-11T10:48:18.008519+00:00**。其记录“自有”PID156104实际上为另一项目NanfengPCManager的VBCSCompiler，PID126104为其conhost，两者创建时间**18:43:21 +08:00**早于本轮18:48:18；ParentProcessId90172与本轮rootPID碰撞，不能据此归属。原ParentPID-only监控会混入重用PID下旧子树。没有Stop/Kill这些外树进程；资源归属缺口留ROOT处理，不修改安全配置或complete布尔。实际业务exit0及DTO保真不等于原监控完整通过。

## ROOT后续与未验

优先修正原监控的创建时间/根进程实例归属，保留本轮不可变完整/部分收据；本writer收口后不再源码/测试/构建，等待ROOT安排唯一owner。当前手机原预检12.11GiB未达12.5，不复采刷AVD资格，不启动/安装/截图/ADB或读8owner。上一db92cf4b/f72d01ea两QA APK为本次NAV修改前证据；没有新App/ABI构建，更没有正式签名交付。

恢复GUI的NAV发现/列表、手机正常月档/实际Android IPC、两屏/8owner/服务端撤销、真实IBKR/完整Query、旧真实v1实物/旧可写库升级同命令、全多资产NAV/长期试用仍未完成。只读恢复归属与13项生产输入绑定不声称完整依赖图。

状态修改前快照 `m3-etf-nav-01a12a6d-project-status-before.md`；协议/回滚见ADR。HEAD53fa319+dirty、分支codex/v00-foundation；未reset/clean/stash/commit/push/发布/改密钥/主设备/connected测试/外树控制。最终WIP及原JS预算/guard以closure收口字段为准。
