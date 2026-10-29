# M3 PDF 当前源码与 QA 绑定接续（2026-10-09）

唯一业务 owner `01a11ef6-35cb-7f02-b725-0f1f22f58852`，ROOT 只读，前继 ed1 已官方 idle/completed。完整 MASTER MC00–18 / 11模块 / G01–24 / M0–M5 / MC17，完整 M3 后 M4 保持；本轮始终推进同一手动 Activity PDF 归档及原页主要结果，不另造账本或入口。最新项目预算 `m3-pdf-01a11ef6-budget-final.json` 为 `WARN/68.65%/thread effective351465`，父证明由官方快照和只读归档哈希自动刷新，非审批，安全设置未改。当前结果收口，不开新分支、不 self-fork、不消息 ROOT；后续写权须 ROOT 独立核验派发。汇总收据 `m3-pdf-closure-01a11ef6.json`，当前编译/打包日志已另存轻量原件保护，后续不依赖会被构建覆盖的通用日志路径。

## 已完成的当前结果

前继 `M3_PDF_CURRENT_HANDOFF_01a11ed1.md`、`M3_PDF_CURRENT_HANDOFF_01a11e7a.md` 与 `ADR_M3_PDF_ARCHIVE_20261009.md` 保留。Core/Storage/原 Native 归档、不可变版本、完整 Raw 冷读及只读恢复的前继8项输入仍精确，本轮未改 Core/Storage/迁移或身份安全配置。

1. 复用 **原** `scripts/android-build-alias.psm1`，临时 N: ASCII 别名，真实所有权检查与 finally 回收。Kotlin-only 离线/单 worker/排除重复 Rust staging；使用当前 D SDK、D Gradle cache，JVM tmpdir 只在子进程设置。AGP 中文路径问题解决，没有关闭路径检查。`m3-pdf-01a11ef6-kotlin-alias.json` exit0/17.52s/min5518004224B，之后最终源码 `kotlin-fixed.json` exit0/15.52s/min7357149184B，非设备运行。
2. 原 `BrokerPdfArchive` 真实组件新增三组固定日期/TZ字面期望：上海2026-03-01→2026-02、UTC2026-02-28→2026-01、上海2026-01-01→2025-12，不再只对实际函数同算法断言。实际组件 scope 切换 red 证实旧券商账户输入残留；原 epoch 重置里清本地账户/券商账号/月份/提示，迟到档案读回拒绝。`m3-pdf-01a11ef6-ui-scope-green.json` **4pass/0fail/5.28s/Node2048**，原 Native 完整合成 fixture 复用；包含原系统 chooser IPC/取消/明确保存/未知回执先核/readonly/原 Ledger settings+portfolio挂载。只有桥接 mock，不冒真正选择器或原页。app 本地 tsc --noEmit 已 exit0，前端之后无变更。
3. 原页隔离 service 的 ParcelFileDescriptor 使用 use，初始化失败也关闭；运行时先实际 SEEK_END 对齐共享内存长度，再 SEEK_SET=0，失败保冻结文字层，不落明文 fallback、不改 minSdk。parent 新 `BrokerPdfPng` 验完整有界 chunk/CRC/IHDR/尺寸/非动画/IEND/EOF，仅接受 renderer 所需 RGB/RGBA8 PNG；拒 APNG、截断、CRC错、尾随、重复头、缺IDAT、溢出、不匹配几何/位深等，映射拷贝在异常 finally 也清零。仍非全恶意 PNG/PDF 证明。
4. `scripts/tests/BrokerPdfPngContract.java` 纯 JVM 消费真实 Android 编译出的 validator class：真实 ImageIO PNG 1例接受、11种不安全形式拒绝。ARM class `png-contract-...-green.json` 与本次 x86 class `...-packaged.json` 均 exit0。首轮 red **ClassNotFoundException 是新验证接口缺失，不是生产 PNG behavior 红**；跨 ARM/x86 class SHA 相同假设随后失败，两个变体哈希不同，改为直接跑本次 x86 类相同合同，不弱化业务断言。APK Dex 三个 PDF 类存在，aapt2 实际二进制 Manifest 导出 flags false/隔离 true。aapt2 输出字面布尔而非旧十六进制假设的辅助失败也保留。
5. ARM 当前 Native 离线 CheckOnly 通过 `m3-pdf-arm-required-01a11ef6.json`，起始7285964800B/min6043844608B，观察自身树峰值1761701888B，固定D target/jobs1。首预检错误继承旧轮额外9.5GiB reserve，未启动编译；旧失败与脚本保护，当前正式门禁按 ROOT Native6.5/stop3.5。ARM 检查后只改2项 Kotlin 平台源并新增 PNG/JVM 合同，Rust/前端输入保持；不能把早于该平台改动的全源快照冒成最新 Kotlin 证明。

## 唯一当前 QA 包与完整绑定

`m3-pdf-source-checkpoint-01a11ef6.json` 验前继 Native8输入/4UI/当前 Kotlin/PNG/ARM，再 fresh 全源根、配置及声明收集；这些是输入清单，不是执行 dependency graph。

`m3-bound-pdf-current-01a11ef6.json`：**complete/exit0/sourceStable**，193.63s，起始7158317056B/min4592533504B（未触发3.5GiB停止）。Vite+Cargo实际执行，原脚本仅在已 Finished 编译后的已知 SeCreateSymbolicLinkPrivilege staging 失败使用校验复制，不改权限。固定 D target/jobs1、各 Node2048，别名已回收，最终无 java/cargo/rustc/qemu。

- 当前 x86_64 QA APK：`apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk`，**695272817B**，SHA **d07368aa46025e6f9b2c65910f949f1d7b771513c8893a08387ebd745956e24c**。
- 原生库 SHA **7dc84ae2b786c1f8b4539833a0021bc22df9a84ecb3dc8b8dee9d636dcb97125**，APK 内原生库完整流 hash 精确。
- 原5506 QA包单独保护 `.runtime/android-identity-qa/m3-pdf-before-qa-01a11ef6.apk`，旧70b7/4e69/627等保护不动，原 AVD安装仍627。本轮未安装。
- `m3-pdf-embedded-assets-01a11ef6.json`：当前3项 dist JS/CSS/HTML；动态发现唯一实际 tauri-codegen 输出，全JS/CSS解压字节精确，完整压缩字节位于这次 .so；转换后HTML完整压缩字节位于 .so且引用所有当前JS/CSS。不是靠 Zip空 assets 或若干文本特征冒嵌入证据。
- `m3-pdf-package-platform-01a11ef6.json`：本次 x86 PNG class 与实际JVM合同所消费类精确，Dex三类、APK Manifest service 非导出/隔离核对。不是设备 UID/服务退出/FD运行证明。
- 签名实际验证是 **CN=Android Debug / 原相同 QA signer**；不是正式发行签名身份，不是用户交付。正式交付遵守最新用户契约与发行 issuer 验签，不拿签名方案或Debug证书替代。

## 当前现场与下一步

AVD持续 **closed**，未安装/未选真实PDF/未运行SharedMemory PdfRenderer/未注任何合成金融 Raw。`package-platform` 实核提交余量10184208384B，低于原13420441600B启动门槛；fresh 原17owner全基线本轮未获得，不能启动升级。RAM4096/heap576/原Duserdata/无快照门禁不降；OPPO与所有connected*AndroidTest禁令保持。C/D收口约27.03/321.11GB；无第二缓存树。

当前同一PDF结果的程序、UI、Kotlin、ARM、QA与嵌入绑定已推进；**实际系统选择→系统资产重验→当前App原页→服务UID/FD/结束/lease变更与完整17owner保真仍未完成**。缺真实官方PDF只缺真实来源层，不索用户材料、不拿合成样本冒官方真实性。资源及基线允许后，正常原 AV D先读原包17owner基线，再保数据覆盖d073，核真实APK/base/firstInstallTime和原业务值；严格保留实际原件，不重放金融confirm、不重复归档补绿。

旧安全限额/字体与ToUnicode/完整依赖许可审计仍按前继风险分层，未穷举恶意PDF。只验证迟到档案read与输入清理，不称所有原页/save race已实跑。完整 M3八对象/crossRaw/普通负股息/实钟expiry/MC17/M4M5/MASTER仍未完成，不标总体green。全部WIP保留，无reset/stash/commit/push/release、无内部DB/config/记忆修改。后继先消费当前绑定和剩余实际设备边界，不重建已绿d073作微任务，也不回跑旧零账户失控测试。
