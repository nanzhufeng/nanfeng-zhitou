# M3 MarketFile 当前交接：01a1238e

2026-10-10。完整 MASTER MC-00–18、11模块、G01–G24、M0–M5及MC-17持续有效；完整M3后M4，不缩小范围。本owner为01a1238e-f174-7802-b620-94b5b10b8844；ROOT原主线01a08ba0-6c5c-7be1-939c-23b22d970eac只读协调。ROOT正式转移唯一写权后本轮执行；继承父G03全部只作历史，没有重跑或派发旧任务，没有自建线程或消息ROOT。

## 已完成的限定闭环

- 当前MarketFile原生+QA APK：固定D缓存、jobs1、Node每子2048、临时Rust stack8388608；普通构建exit0/59.56秒，真实Vite/Cargo、源码前后稳定。Native SHA f9332d6662d71efe179ef53caef5982733e7b5ccc95b3ad1f0e47821c639fb98。
- 初始APK332f0263/1,101,407,657B复发ZIP未引用空洞，未称旧Native残留。正常Gradle压实exit0/16.15秒，不手改ZIP、不重复Rust；条目集合和全部内容精确、Native及assets精确、QA实验签且与原包相同。最终APK **ec343c67bee173af7c5e40edaa058f2ff52d06328a6b16f8eb2622c1a0e549e4 / 562,083,838B**。QA证书0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，CN=Android Debug，不能称正式用户签名交付。
- 既有本项目QA辅助 `.runtime/android-identity-qa/m3-bound-qa-build.py` 已前移生成APK处理：旧包复制并验签/核SHA后仅移除精确生成Debug输出，正常Gradle从缺失输出包装；后置ZIP布局门禁拒绝大于1MiB未引用区。实际旧空洞包被拒绝、当前压实包通过，最大未引用区4096B。新前置辅助尚未再跑完整新Rust构建（按ROOT不重复Rust要求）；下一正常QA构建须验证自动路径，不冒称当前绿构建已走新辅助。
- 原AVD第一次启动门禁失败，未启动；当时数值未单独记录，不能推定具体低余量或探针错误。转做旧v2合同后，新的即时记录memoryProbeExit0/余量16,922,664,960B通过原13,420,441,600B门槛才启动。原D userdata、显式4096RAM/576heap、no-snapshot-load/save；正常SystemUI一次已有私有QA设备凭据，未输出。
- 原emulator-5580/NanfengZhitou_Fold_API35单次同QA签名保数据覆装，旧安装1793d279→当前ec343c67；首次安装时间仍2026-10-05 05:10:19。外屏412正常终端读取与本地行情证据文件入口通过；内屏842及正常App冷启动3189→3850读取通过，未导入新Raw/未金融写入/未请求外部供应商。窗口尺寸、overflow和Unknown诚实状态通过；3张截图仅私有证据，不称完整视觉QA。
- 系统资产挑战每次仅一次针对实际SystemUI的私有QA凭据输入。正常设置锁定后旧终端grant被ASSET_ACCESS_LOCKED拒绝、不返回金融资料；冷启动须重新正常身份和owner资产授权才读。没有内部授权注入或猜PIN。
- 覆装后及冷启动后 **8类owner / 17类金融集合**完整比较原01a12344-installed私有基线；所有未解释差异0。原始响应并非逐字完全相同：既有查询时钟/派生指纹/运行代次逐路径分类原样保留，AI仅accessId明确忽略。金融snapshot为3份账户投影，不把17集合称17账户。
- 原AVD已sync、正常私人锁定、正常exclusive emu kill，qemu168824退出；全部8owner及WebView本地存储保留在service私有基线。实际RAM/heap4096/576，静态config2G/228M未改；无快照/wipe/新userdata。
- 新 `crates/storage/tests/broker_month_legacy_metadata_contract.rs` 在独立加密测试库通过公开ManagedVault repository构造确实缺source_changed的旧v1/v2 metadata，再通过原Ledger冷读/真实加密备份prepare+confirm只读恢复。两个Raw字节/哈希/版次、原账户、Frozen精确，旧v2派生true、v1false，另一owner拒绝、readonly拒写、历史JSON没有改写。**1/1、零skip、0.86秒 / 总6.01秒**；相邻原standard_sources同样1/1零skip0.86秒/总6.51秒。只是隔离存储层，不称真实用户旧档案或Android实际旧metadata恢复。

## 事实与收据

权威总收据：`.runtime/android-identity-qa/m3-market-01a1238e-closure.json`。分项m3-bound-market-01a1238e、m3-market-compacted-01a1238e、m3-market-packaging-gate-01a1238e、m3-market-installed-01a1238e、m3-owner-classified-01a1238e-installed/cold-v2、m3-market-closed-01a1238e、m3-legacy-metadata-01a1238e-fixed-contract、m3-standard-source-neighbor-01a1238e-contract均保留。真实DTO/Raw/挑战XML/截图/详细错误仅service私有，不上传、外发或打印凭据。

最终当前生产声明768输入与构建0差；测试571→572仅新增旧metadata合同。声明不是完整依赖执行图；QA包装辅助在.runtime，单独SHA绑定。全部WIP保留，收口前现场1681项；没有reset/clean/stash/commit/push/release、安全/记忆配置修改、connected*AndroidTest或主手机操作。模型guard最终targetVerified/permissionsMatched，实际gpt-6.1-sol/medium/never/danger-full-access。原SELF门禁OK，上下文53.83%、有效291064；父官方终态/完整SHA及逐字段继承账自动合法刷新，首请求计费和原阈值未改变。

## 失败与实际修正

首压实驱动引用旧bound-terminal文件名失败，修正真实Market收据路径；首次storage命令PowerShell丢失--分隔符，改原-File公开入口并加原资源监控；首storage执行夹具USD账户按CNY查询缺FX→Unknown，改明确USD，不放宽规则。内屏两轮驱动失败：owner收集后组件仍挂载但隐藏，旧helper只判存在；只读诊断后改可见性+正常市场导航通过。锁定helper须先正常设置导航；冷启动socket已就绪但按钮尚未出现，等原7秒实际可见控件后正常输入。以上不是已定位产品Bug，失败与私有诊断保留；没有为了绿灯降低金融/授权/资源门槛。

## 未完成与下一步

当前限定闭环完成，完整M3/MASTER未完成：八对象完整跨Raw/实际月度时钟与失败链矩阵、真实官方IBKR源/首次对账、MC17实际服务、正式发行签名及用户交付仍待验。真实材料缺失只跳对应层；不要重跑已绿Market包/外屏/冷启动/旧metadata小枚举，也不要转M4冒称M3全绿。

下一先从当前MASTER与上述总收据核M3八对象/跨Raw/实际钟最大剩余断点，以现有Broker/Ledger公开seam贯通一个主能力；若需Native构建，原AVD已closed，继续原D缓存/资源门禁。不因真实IBKR材料缺失停其他安全开发，不向原AVD注入Raw或样本、改旧Frozen。下一正常QA打包验证前置APK处理与后置ZIP门禁。Root官方核本任务completed/idle后才决定接续或转移唯一写权；本轮阶段收口后不自派任务/消息、不并行编码。旧G03继承预算不能当SELF，原总控16.3入口与真实目标模型/权限仍必核。

### 下一条具体M3合同（不扩M4）

优先 **手动单月生产SystemClock→月份拒绝/上一完整月→原Ledger回调→Raw归档的实际钟合同**。已核当前 `apps/desktop-mobile/src-tauri/src/mobile_broker_month_contract.rs:19–20` 的 `mobile_month_real_ledger_callbacks_release_lock_for_http_and_backoff` 使用TestClock，utc_month固定返回2026-10；本轮Market设备只读/入口验收没有调用月下载命令，因此不证明生产月钟。不是泛称所有历史跨Raw合同不存在：现有trade-review合同已有8处archive相关调用，不再泛重复那一组。

实际接口：`apps/desktop-mobile/src-tauri/src/android_broker_month.rs:37` 的 `handle(Command::Download{request,source,confirmed})`，第60行真实调用 `broker_flex_http::single_month_journal` 与 `SystemClock::new()`；`broker_flex_http.rs:58–59` 以当前UTC月拒绝当月/未来，`:98–100` 是生产时钟；原公开Runtime账本回调在 `mobile_broker_month.rs`，Archive使用真实UTC毫秒。下一在独立隔离Native合同沿这条现有seam，用生产SystemClock（不换固定TestClock）、仅替换外部Transport边界，先断言实际当前月/未来月Configuration且无HTTP/Raw/正式金融写入，再上一完整月真实回调保原Raw/hash/owner/资金/Frozen，并检查source/owner过期拒绝；记录实际时间与来源，不模拟成官方IBKR。真实Token缺失仅官方源层待验，不新增M4持久调度或写原AVD样本。

本轮设备边界明确为 **Terminal正常读取 + 本地行情文件入口可见/权限前置**，`marketRawIngestion=false`；真正设备归档、官方行情/首次真实对账均未验证。旧v2缺字段合同已完成，不列下一待处理。ROOT已明确本轮按当前SELF最小收口，待官方completed/idle后决定唯一后继，期间无其他writer。

ROOT要求总收据后仍OK就直接推进SystemClock；刷新依次59.32%/59.89% OK，已只读核可复用Platform/Wire/原Runtime回调与Native bin入口。随后原SELF **WARN 60.22% / 有效354945 / context>=60%**，按ROOT明确规则只短交接结束；没有开始SystemClock源码/构建/测试，没有另建任务或消息ROOT。当前业务编码、构建、设备操作均停止，待ROOT官方核completed/idle再转移唯一writer。真正未覆盖合同就是上节生产SystemClock手动月链，当前TestClock及Wire月原文均固定2026-09/2026-10，后继须改为生产钟+独立月份事实，不复用固定钟冒真时钟。
