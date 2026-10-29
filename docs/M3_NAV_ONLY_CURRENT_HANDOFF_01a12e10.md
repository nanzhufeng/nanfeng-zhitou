# M3 NAV-only：已编译、完整业务未通过

收口：1796WIP（1793原有加独立entry/待跑消费者/本交接）全保。实际CompilerDepfile核11原生产模块、完整NAV场景及public helper在场，mixed/EUR断言不在该编译面；depfile hash纳入当前小绑定，声明清单仍不称全deps图。fullguard匹配，实际ROOT turn01a12e2f与本turn01a12e2c同sol/medium/never/danger-full-access；原JS结束OK/context51.72%/effective272620，workflow前后HARD_ERRORS none，AGENTS软警告保留。此后仅官方terminal，停止源码/测试/构建。

2026-10-12；ROOT01a08ba0只读，唯一writer01a12e10。持续目标是101份真实公开NAV→公开备份恢复→cold→100+1+空页→真实DTO正常UI，**本轮未完成**。已停止运行，官方terminal交ROOT。开始1793WIP全保；前轮失败详见[M3分页交接](M3_NAV_RECOVERY_PAGES_CURRENT_HANDOFF_01a12e10.md)，不修改旧收据/4项cleanup错误。

## 当前源码与编译面

新mobile-nav-recovery-pages-contract为同nanfeng-runtime-contracts package的imports+同run调用；复用原11生产Runtime模块、common identity/OS与public_source_fixture。Cargo runtime及Tauri均显式[[bin]]/required-features foundation-probe，普通nanfeng-zhitou-app入口不变。原mixed/EUR入口文本未改，不编译source_assertions30656B/EUR9076B共39732B无关QA。生产Runtime/金融/schema/分页上限/profile/features/资源门槛未改。

完整101场景仍保留；原14449B场景hash **ed98fd81…** → 增只读持久核对 **d68166e4…** → 修正正常首笔Fee调用 **435ab304…**，不能称全文unchanged。新persisted helper只从当前本人临时加密Vault读owner/id/raw_id/input_sha/receipt字节/sha，并调用原months::read_raw/metadata，比较实际Raw/版本/source_changed/完整性false；先正常Close释放财务锁，读完drop Vault后重授权并显式RecoveryOpen原选择，不默认重开丢候选。无SQL写/伪关系/旧Vault/假归档。完整cold/持久断言仍未完成执行证明。

公开前提red定位：BrokerCashOrderReviewPrepare仅允许已有同一时点legacy事件集；新库没有该集，原BROKER_CASH_ORDER_REVIEW_COMPLETE_SET_REQUIRED拒绝正确，不是分页bug。已改成原正常BrokerEconomicPreview→确认Fee +0.25，期初1000、预期基线1000.25；之后101个同2026-09月修订及NAV比较不写金融事实，Source complete仍false/Unknown，不冒101个月份。未弱化complete-set guard或制造历史Journal。

## 实际运行与资源

原Job监控新小适配m3-nav-only-monitor-01a12e10.py；同6.5GiB三采样启动/3.5GiB停止/600秒，固定D/offline/jobs1/8MiB/Node2048不变。

- m3-nav-only-native-01a12e10：编译30.89秒完成，整轮31.9113513秒/exit101；kernel-job complete=true、uncertain=false、source/monitor稳定、minGMS10152558592B、无stop/cleanup/残留。真实Runtime在上述首笔Fee前提拒绝，尚未到完整分页；首次EXE hash保留于m3-nav-only-first-attempt-01a12e10.json。
- 修正前提后writer多运行了一轮，未守住本阶段“一次Native”限制；ROOT新停止指令到达前该轮已结束。明确承认并停止，不继续以诊断名义运行。
- m3-nav-only-normal-fee-native-01a12e10：编译10.91秒完成并进入Native；整轮22.5158301秒/exit1，**native-contract阶段commit-low停止**，available3638382592B低于3758096384B。kernel-job/uncertain=false、source/monitor稳定、excluded/Win32空；4项instance-not-safely-stopped、最终残留空、complete=false全部保留。不能据空残留推断parent链终态。

第二轮启动available8139190272/7787044864/8180944896B；停止时ownedPrivate仅135528448B，完整过程rustc private峰2668216320B/link2099970048B；首次完整编译rustc峰2973945856B。机器初始全局余量不同，完整与被停止峰也不能直接比较，**未证明降低内存或全局下降均由Rust/具体外部应用导致**。不杀外部应用、不扩堆/分页文件/阈值，不再采资格/盲重试。

无成功Native DTO，101实际创建进度/备份/cold/分页完结未证，不用旧3份或复制101行替代。Native通过数0；UI未启动。新增RecoveredNavPagesNativeDto.interaction.mjs仅待运行消费者，强制真实完整DTO、真实100→1逐页替换/累计101唯一ID；原持久receipt_bytes参与hash，避免DTO对象键排序冒充原字节。此文件未做语法/行为验证；不是UI绿灯或Android/手机IPC证据。

## 指纹与保留

实际当前绑定.runtime/android-identity-qa/m3-nav-only-current-binding-01a12e10.json：24声明源/9监控依赖与当前0diff，非全deps图；另绑Tauri注册、未执行相邻QA调用者及新UI消费者。新独立入口源码b3cc79f5…；当前场景435ab304…；当前已编译NAV EXE **7b6da06dd6e5dd95ebc14133b11c5851162480005cf9b6b3a9e0ffbca3c171db**，场景未通过。

原mixed QA EXE606fd0bb…仍精确未覆盖，原保护副本及旧2a6证明保留；76ef APK/1125 SO/原QA签名未写/重建，未重复旧资产审计。无App/ABI、AVD/ADB/设备/真实IBKR/发行/newthread/subagents，真实凭据/源码外发/SQLite/globalconfig/记忆不改。

## ROOT下一步与回滚

仅ROOT再明确派发后决定解锁；不要自动重试。原Fee夹具误用已静态定位修正，当前类型编译通过，但正常前提/全部101/持久核对/冷开/owner负例/正常UI仍需真实完成；public_source_fixture原调用者修改的mixed/EUR必要回归也未执行，不能靠编译面缩小宣称兼容。当前编译减冗余独立变更已成立，不等于完整业务成立。

状态改前快照.runtime/android-identity-qa/m3-nav-only-before-doc-01a12e10；只回滚新NAV-only bin/Cargo QA注册、持久核对与前提修正/待跑UI消费者/小适配及状态增量，不撤旧1793WIP或删除失败证据/旧包/固定缓存。总控/M3全范围Active。详细数据与Raw/恢复材料不输出/Git/外发。
