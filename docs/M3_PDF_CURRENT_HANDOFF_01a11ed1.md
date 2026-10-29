# M3 PDF 同一主要用户结果接续（2026-10-09）

唯一业务owner `01a11ed1-8382-7ba3-815b-5f9d8bc74229`；ROOT只读、前继01a11e7a已结束。最新 `m3-pdf-01a11ed1-budget-final.json` 为 **HANDOFF/70.28%/thread effective353244/2turns**，官方父证明自动刷新、非审批、安全设置未改。本轮停止新业务/测试/构建，仅安全交接；不self-fork/消息ROOT，待ROOT独立核验派发后才移写权。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17，完整M3后M4保持，不能缩成parser/renderer微任务。

## 当前主要结果与代码

收口源码检查点 `.runtime/android-identity-qa/m3-pdf-01a11ed1-source-checkpoint.json`：16项selected文件当前hash，Native最后已验证8项全部仍精确；不是fullWIP/dependencyGraph。全部未通过原始收据保留。

同一官方Activity PDF手动选择→识别账户/月→本人确认→原Ledger私有加密不可变月档→设置/资产档案→原页/文字查看。前继方案已实现，详情见 `M3_PDF_CURRENT_HANDOFF_01a11e7a.md`；lopdf0.45/defaultfalse、migration67、原Native四动作、真实Android broker_pdf文件种类、隔离SharedMemory原页service不重建。本轮未改Core/Storage算法或Android安全策略。

本轮真实UI断点：原Ledger的PDF内层虽声明settings/portfolio可达，却嵌在仅settings的外层WorkspacePanel，资产页实际没有PDF节点。已把**同一个**BrokerPdfArchive挂载点移到外层settings区域之外，仍只在原settings/portfolio且身份解锁时显示，不另建页面、按钮或导航。先前“提前返回”判断已证不准确，准确原因是外层可见性。BrokerPdfArchive分类码改中文展示，业务码未变。

新增 `src-tauri/src/mobile_broker_pdf_assertions.rs`，由原development-only `mobile-broker-source-contract` 的 `--pdf-archive` 调用；真实Runtime/原Ledger，仅身份服务/凭据不稳定边界使用隔离mock。使用原8MiB worker，不全局增栈。完整Native DTO只写 `.runtime/android-identity-qa/service/m3-pdf-native-01a11ed1.json`，全为合成，未授权App/server身份、不改原AVD数据。

新增 `src/BrokerPdfArchive.interaction.mjs`：原组件真实Android chooser种类/read、取消、明确确认、原页invoke、未知保存先读同Hash、readonly；原Ledger settings/portfolio真实挂载读档案。桥接OS/IPC为mock，消费这次Native完整档案/Raw/inspection及原确认回执Snapshot，不冒实际Android选择器、renderer或运行App。默认月份断言当前仅与实际函数一致；ROOT已有独立TZ三日期函数验证，**实际组件固定日期/TZ独立合同仍待纳入**。scope迟到返回安全边界未在本轮完整验证。

## 实际验证和失败分层

- `m3-pdf-01a11ed1-core-current.json` **1pass/12.01s/min7865532416B**：消费前继后改源码，Account尾字母/SubAccount、正文日期不冒月份、错账户/月、未知、安全提取/hash、真实性false。
- `storage-current.json` **1pass/66.05s/min7870230528B**：真实存在本地账户/四态、archive_only true/financially_submitted null、同Hash幂等/v2保v1、加密备份readonly全部metadata+Raw、不改原账户现金成交。两项input-binding before/after精确；不是全dependencyGraph。
- Native首轮 `native-current.json` compile101，AccountInfo无PartialEq是新夹具编译错误，未进入业务断言；改为整对象serde Value，没改生产AccountInfo。`native-complete.json` 在readonly判断处失败：夹具误要求中文“只读”，实际原SDK结构化码。源码确认 `broker_month_writable` 后精确要求 `BROKER_READONLY_WORKSPACE`，不降成任意error。
- `native-final.json` **exit0/9.51s/min7219707904B**：真实PDF bytes经过原公开facade/wireDeserialize→inspect未写→未确认拒写/重新验证→明确归档/同Hash完整回执→不可变v2/Raw元数据→Runtime drop/reopen完整冷读→备份预览取消/新readonly恢复→完整原件和档案→精确拒写→重新开已有readonly/返回原库→错身份key拒绝。所有账户/cash/trades/来源对象保持；未进行真实App系统资产授权。
- UI `ui-first.json` 因Tauri global marker/初始账户read mock缺Snapshot失败，辅助夹具问题。`ui-second.json` 原组件链通过，原Ledger资产入口失败；`ui-mounted-diagnostic.json` 定位settings已通过、portfolio缺节点。生产挂载最小修复后 `ui-final.json` **2pass/4.91s/Node2048/未超时**，测试/失败日志只在service，不打印金融DTO。未重跑旧零账户失控测试。
- app本地 `node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit` 当前exit0。
- `kotlin.json` **未进入源码编译**：Gradle JVM loopback启动失败。沿既有JVM startup `jdk.net.unixdomain.tmpdir` 原则使用既有D缓存短目录、只子进程环境；`kotlin-platform.json` 排除该启动问题后被AGP非ASCII工程路径拒绝，仍未进入Kotlin。未改gradle.properties来关闭检查、未全局改网络或Java配置。下一必须复用 `scripts/android-build-alias.psm1` / 原android-build的ASCII别名入口，Gradle单worker/offline/固定缓存，Kotlin-only可排除重复Rust staging，不把旧JNI/5506当新App。没有新ARM、QA包、嵌入、安装、实际原页或正式交付证据。

## 下一同一主线

先核当前checkpoint及门禁，在同一PDF主要结果内完成原ASCII入口Kotlin编译，真实API/SharedMemory可seek FD、single-done/close/隔离UID退出/PNG父验证的必要辨识边界；随后原ARM离线、预算允许的一次当前QA/source/动态codegen完整dist JS/CSS压缩和HTML转换引用绑定。实际设备层仅fresh原17owner基线与原AVD资源门槛允许后；缺真实官方PDF只缺真实来源层，不索用户材料、不暂停安全代码。

Core本轮核实际lopdf PageTreeIter已有对象数iter_limit和256深度上限，非递归无限page tree；**没有穷举恶意PDF**。加载前嵌套/font/ToUnicode资源限额、active内容辨识合同、PNG完整结构/动画chunks仍按前继风险处理，别用普通提取通过宣称全恶意PDF安全。renderer API27+原页，低版本保冻结文字层，禁止明文fallback或改minSdk承诺。

永久边界：原AVD emulator5580仍closed，原RAM4096/heap576/Duserdata/no snapshots/start freeCommit13420441600B/fresh17owner全基线，不注synthetic金融Raw。所有connected*AndroidTest禁止；OPPO不Debug/部署/卸载/清数据。固定Dtarget/jobs1、Native6.5GiB/UI5.5/stop3.5、Node每子2048串行；C/D已核约27.85/330.61GB，下次大型操作fresh再核。旧5506/70b7/4e69/627全部保护，本轮无新包，AndroidDebug非formal issuer。全部WIP保留，无reset/stash/commit/push/release、无改Codex DB/config或记忆。M3八对象/crossRaw/普通负股息/实钟expiry/MC17/M4M5/MASTER仍未完成。
