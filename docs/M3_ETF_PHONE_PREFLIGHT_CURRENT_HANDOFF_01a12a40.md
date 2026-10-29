# 当前ETF QA App手机里程碑：资源预检未达，仅只读定位

2026-10-11；ROOT只读，01a12a40唯一owner。完整MASTER/M3仍Active。前阶段ETF工程/QA闭环保持，见[ETF交接](M3_ETF_POSITION_CURRENT_HANDOFF_01a12a40.md)；本次不修改其源码、包或原closure，不新建线程。

## 门禁与实际停止点

原完整guard ROOT/self模型及完整权限指纹一致；实际新turn_context01a12a62-c08f-7091-8f39-2ea2b46e1624为gpt-6.1-sol/medium/never/danger-full-access。原JS阶段门禁52.89%／有效309722／3轮／OK，未改安全配置。

唯一启动资格样本：**2026-10-11 17:54:52.067666 +08:00**，GlobalMemoryStatusEx可用commit **13003739136字节／12.11GiB**，原门槛 **13421772800字节／12.5GiB**，eligible=false。轻量收据 `.runtime/android-identity-qa/m3-etf-phone-01a12a40-preflight.json`。不复采刷阈值，不启动/重启AVD、不安装、不ADB、不截图、不读取owner或系统挑战材料，没有新样本/Raw/金融写入。qemu当前计数0。

原较早12.57/12.81GiB样本只代表此前，不能作为本次资格。只阻真实手机运行层，不暂停整个MASTER。

## 当前可靠包、原物与路由

当前x86 APK **f72d01eab2af48568b05961a0dfd166eff3fe8e83e43e09e53cfa5579cc3edce**、SO **fa0556e2ce0eb34af57af0a18ff89e56527f2bb37c425613cab92fcbcadc61ea**；ARM APK **db92cf4b80c27bdd6e8ff52529575577c156238e90c50e44ee29c8e27af73eb7**。两ABI实际编译depfile各3项dist绑定在原 `m3-etf-app-binding-01a12a40.json`，APK内库精确。实际签名Android Debug／SHA0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，不是正式发行；本轮没有重新构建或再验安装。

既有AVD NanfengZhitou_Fold_API35／emulator-5580／D:/CodexBuildCache/nanfeng-zhitou-avd，RAM4096／heap576，no-snapshot-load/save；原规则 `docs/ANDROID_QA_RUNTIME_POLICY.md`。原启动、preflight、单次启动/冷启/内外屏和8owner驱动路径已在ETF交接末段，不新写整套驱动。

原物最新手机历史读 `docs/M3_MARKET_CURRENT_HANDOFF_01a1238e.md` 与 `.runtime/android-identity-qa/m3-market-01a1238e-closure.json`。其旧ec343c67包及历史外屏/冷启证据不是当前f72d01ea包的证据。原8owner类别collections/finance/private/ordinary/broker/guest/ai/configuration，17金融集合与WebView基线在service私有；before/installed/cold按原分类器逐路径比对，不重造空基线。未打开私有基线内容或设备读取，保真状态仍未验。

## 只读确认与可执行M3建议

1. 当前 `mobile_identity.rs` Finance分支已接纳BrokerPositionCompare/Coverage/Receipt/RecoveredList，恢复列表仍必须本人恢复工作区；本轮仅核源码，没有实际Android IPC。当前正常月档/恢复组件存在，不能把路由存在当真实手机成功。
2. 未验仍为当前包412/842外内屏、五底部/头像设置登录、公用界面与资产锁边界、资产/图表入口、终端账户持仓/月档、恢复、锁/换owner/折叠/冷启和8owner/WebView连续性。无原Raw或ETF材料时只验正常空态/可达入口及真实读取，不向原AVD写新样本。
3. 真正可继续的M3候选是**可信Query配置/字段/过滤范围证明**：`broker_months.rs` Request/RawMetadata只有query_id等来源标记，没有Query配置原件或过滤证明；`CoverageScope`无证明引用，report仍固定source_scope_complete=false/partial。建议ROOT派发后在原来源档案→明确范围审阅→只读覆盖路径贯通可校验配置证据，保持owner/Query/Raw版本关系，缺失、过期或错范围维持partial；先核官方IBKR配置原文，不用bool旗标、symbol或空段充当完整认证。缺真实Query材料只阻真实认证层，工程不得伪造可信生产证明，不新增金融算法/账本/交易功能。此处只是建议，未实施。
4. 旧Market交接曾建议生产SystemClock主线，但已有 `M3_SYSTEM_CLOCK_CURRENT_HANDOFF_01a123be.md` 后续限定绿收据；不重跑该旧建议或ETF/覆盖绿大套。

原1747WIP保持，新增本交接1项；无reset/clean/stash/提交/发布/外发/真实数据或安全配置修改。短PROJECT_STATUS更新前保留本轮快照。后续ROOT可在新资格样本达标后续手机，或派发上述必要M3闭环；本次预检收口停止新业务，不自行开任务或触设备。

最终回核：1748WIP、PROJECT_STATUS6317字节；前阶段ETF Native声明输入仍全部匹配，没有新编译/源码修改。原JS门禁56.18%／有效331566／3轮／OK，workflow HARD_ERRORS none，cargo/rustc/合同EXE/qemu计数0。手机里程碑仅预检未执行，完成本次资源停止与只读建议交接，不宣称任何手机或8owner层通过。

### ROOT补充后续裁决：NAV衔接优先，本轮不实施

ROOT独立定位并由本writer只读核实：crates/storage/src/broker_nav_comparison.rs:100的原来源持仓映射仍限InstrumentKind::Stock；即使STK/Long/单位乘数和本人证券匹配，Etf仍产生source_position_mapping_or_asset_semantics_missing。因此此前ETF单条/覆盖绿不能代表原NAV支持已接通。下一候选收窄为“ETF → 原资产估值/净资产NAV → 月档对账正常入口”，由ROOT下一owner派发；实施前须明确版本审核并保原v2历史状态/金额/字节与恢复语义，不直接放宽旧审计。本轮仅更新路由，无代码/测试/构建或设备动作。

本裁决替代上面第3项中将Query证明作为优先主能力的建议。可信Query字段/过滤完整证据仍是实测缺口；query_id不能自证全过滤范围，不设计自认证旗标，不因无真实材料虚构完整认证。

路由补充后回读通过：PROJECT_STATUS6524字节，1748WIP保持；此前6317字节是补充前的预检收口快照。当前源码/包/原ETF与恢复证据未改，停止后续实施，交回ROOT安排。
