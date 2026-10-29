# M0 原生安全区修复：源码与冷保真完成，当前App接线待构建

2026-10-12；ROOT01a08ba0只读协调，writer01a1304d唯一写者。完整MASTER MC00–18／11模块／G01–24／M0–M5仍Active。本轮真正增量是外屏头像被系统状态栏覆盖的修复，归UI平台边界，非认证/金融/皮肤重构。Code baseline53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY，codex/v00-foundation；原1815 all WIP保留。当前状态[PROJECT_STATUS](PROJECT_STATUS.md)，早期接手缺失现场仅历史见[原记录](M0_AVD_ABSENCE_CURRENT_HANDOFF_01a1304d.md)。

## 已确认问题与生产修复

- 原当前d43e App外屏412×797、dpr2.625。真实ADB前6次底部点击均有pointerdown/up、touchstart/end和精确1次click；第7次头像center[94,96]没有任何浏览器事件。实际a11y bounds[34,36,154,157]，StatusBar可见frame[0,0][1080,110]，MainActivity全屏frame[0,0][1080,2092]。新同boot现场确认Awake、user0 unlocked、App3338及原HANDLElive；不能把浏览器elementFromPoint视为能发现系统覆盖。
- 只读实际WebView computed：topbar paddingTop=10px、bottomNav paddingBottom=6px，恰为原CSS无env时的常量；Android env安全区贡献为0。Native原仅消费IME.bottom，与实际覆盖证据一致。`automation-app-m0-safe-area-read-01a1304d-sw.json`、`m0-avatar-current-state-01a1304d-sw.json`、保护windows/input记录及`service/m0-input-events-01a1304d-sw-public-post-outer-a11y.jsonl`保留。
- 生产MainActivity改为installViewportInsets：以真实WindowMetrics、父容器屏幕坐标/已消费padding、systemBars+displayCutout和IME的底部并集计算整个WebView可用边界；不是头像硬编码偏移。原四侧margin只加仍被遮挡的重叠，折叠主动requestApplyInsets；保留IME防重复缩屏、字体缩放、同Activity生命周期及Asset FLAG_SECURE。CSS未新增Android第二inset来源，所有页面/弹层共享Native边界。
- 新公共纯几何接口WebViewViewportInsets.kt，测试tests/android/WebViewViewportInsetsContract.kt；功能审阅只更新原mobile_fold_navigation说明，无新常驻按键。

## 验证分层与构建入口

- JVM公共几何 **6/6、0 skip**，先真实行为red：外屏应top110/bottom24，旧IME-only返回0/0；green包含平台已消费边界、IME与gesture取并集、IME已resize不双减、内屏实际74和旋转cutout。`scripts/verify-android-viewport-insets.py`只编译实际纯helper/contract，**不编译MainActivity、不运行设备测试**；`.runtime/android-viewport-insets-qa/receipt.json`与red/green日志保留。
- 必要当前Guest3+Home2 **5/5、0 skip、13.580586秒**，Node2048／test-concurrency1；TS正确本地路径exit0。`m0-viewport-needed-ui-01a1304d.log`、`m0-viewport-ts-01a1304d.log`。未重跑已绿金融56／Native业务／内屏42。
- 初次独立MainActivity编译因真实classpath/Lifecycle及internal同模块边界失败，保留`m0-viewport-api-classpath-fail-01a1304d.log`，不算行为red；改纯几何seam取得真正red/green，没有改internal为public或伪造Android stubs。verify旧脚本runpy只加载定义，原__main__保护确认，未触发旧asset suite。初次TS错用根node_modules路径的环境失败亦保留，随后使用desktop-mobile本地typescript成功。
- 不可变声明绑定 `.runtime/android-identity-qa/m0-native-viewport-ui-binding-01a1304d.json`，SHA **3634ac795f584b0647c4750d8bca8f1b935148730752866ca03aee5cc08d25aa**：当前4个M0声明输入、实际5case/log、必要测试源、Native2源与6几何收据。声明是在测试后捕获的当前hash，非整个compiler graph，不能冒称MainActivity API或App已验证。
- **没有本增量的新App/APK/安装**。当前installed仍旧d43e，不含修复。下一最小扩展scripts/build-broker-month-history-qa.py的显式安全区模式：新tag/上述不可变UI及geometry证明，沿原严格M3历史/Native26/dep349/monitor47精确继承，旧schema/默认模式/资源与Job门禁不改。旧--m0-public-identity固定be8f proof及旧catalog e5b不能直接覆盖成新current；新catalog只有原条目新增说明，当前5case已重跑。MainActivity必须由正常实际模块App编译证明，不强行独立API stubs或扩大asset suite。

## 同userdata受控恢复与完整冷保真

原guardian8746、qemu178452在接手时已消失，原收据没有正常关闭/HANDLE终态。旧writer官方completed UTC13:27:34、归档13:28:37、本writer启动13:28:42，时序只支持待核假设，不证明归档导致或正常关闭。

ROOT随后明确授权在保留未知终止边界后同userdata受控cold，不要求用户重复批准：

1. 原D:/CodexBuildCache/nanfeng-zhitou-avd／5580／RAM4096／heap576／显式-no-snapshot-load/save；新即时17,399,660,544>=13,421,772,800门禁后启动qemu137432、guardian92606。新boot e656…，实际d43e及首装2026-10-05 05:10:19保持。OS字段未出现，**没有PIN提交/App启动**，随后qemu退出而guardian仍运行；旧“仅归档导致”不能充分解释。日志出现ColorBuffer58，退出来源未确认。status false后close marker只触发原assert失败/finally释放HANDLE，没有给不存在qemu发送kill或假称normalClose。
2. 针对gfxstream/NVIDIA路径的ColorBuffer症状做**单变量本实例-gpu swiftshader**实验，未改全局/AVD配置/镜像/数据。新即时19,195,531,264>=同门禁，qemu187608／birthTicks134362864103778498，guardian session32339，原参数/数据路径不变。新boot **04ff538e-a9a4-4540-b246-5a0222b76ed0**，实际d43e与首装保持。
3. 实际display0 active、logicalFrame2208×1840核对后，明确touchscreen/-d0正常swipe观察到正规PIN字段。分开观察后字段消失的失败保留，均未提交PIN。把正常wake/swipe/字段验证/一次PIN放在同一有界序列才成功，user0 RUNNING_UNLOCKED。`m0-os-pin-once-01a1304d-sw.json`。没有重复本boot OS PIN。
4. App **3338单次启动**、同PID折外屏。取得上述6成功+头像失败。后续原生键盘Tab/Enter正常进入设置/明确身份验证/明确本人离线/系统资产验证；身份及owner在实际正规SystemUI挑战中**各一次**原保护QA材料，无CDP认证/DOM.click/secret/access_id输出。键盘仅为数据读取路径，不算头像触控修复。owner夹具曾错期待holdings和旧按钮文本，真实界面为portfolio/验证系统资产访问；改实际选择后成功，无前次凭据提交。
5. 从本轮新boot旧d43e正常授权读取 **8owner/17collections**，完整响应仅保护service。与01a1300f-before比较，原窄规则分类73/20/15/1/5，**unresolved全部0**，ordinary/AI/config exact；没有新null-schema排除或0baseline。`m0-eight-owners-cold-01a1304d-sw.log`、`m3-owner-compare-01a1304d-sw-cold.json`、`m3-owner-classified-01a1304d-sw-cold-v2.json`。这证明本次cold可读且保真，不证明此前未知退出为正常关闭，也不证明新insets包保真。
6. 全WebView KV核对最后0f-live，**仅nanfeng.workspace-navigation.v1:guest不同**，其余逐字精确；保护完整KV `service/m0-preclose-01a1304d-sw.json`、摘要`automation-app-m0-preclose-01a1304d-sw.json`。当时settings、dialog0/fileinput0，材料存在，未发业务写命令。

## 最新终态：不能再说LIVE

准备正常Back/收口时软件渲染qemu也自行退出，尚未发送Back或AVDclose：

- guardian32339实际返回 **unrequestedOriginalHandleTerminal=true，WaitForSingleObject=0，GetExitCodeProcess=0，原birthTicks一致**，guardian自身exit0/finally释放HANDLE。收据 `m0-owned-avd-01a1304d-sw.json`记录normalClose=false，terminalStatus完整。现在qemu/emulator **0**，5580不可达，没有须保留的live守卫/宿主。
- 日志又有ColorBuffer72/77，软件渲染未完全解决退出；ExitCode0不证明用户正常关闭、未证明关闭来源。未在对应时间发现匹配Application崩溃/资源事件；DirectSound warning不当原因。Saving snapshot字符串旁有RAM not mapped as shared，不能称快照已成功保存/恢复，实际no-load/save参数均核对。
- 锁定UI夹具两次未命中（28次键盘有界查找、4次滚动），未激活锁按钮；正常Backhelper在入口已device not found，**实际Back命令0**。原失败保留，不把自动退出说正常锁/Back/close。不再启动第三个AVD来试绿。

## ROOT下一唯一串行阶段

当前WARN **context61.49%、effective359924**，原JS/CLI／真clock／官方父terminal＋完整归档hash刷新，阈值/计数/权限不改；最终fullguardsol/medium/never/disabled一致。本writer此后停止源码/测试/build/设备输入，不自派线程；ROOT自动接续，当前无live守卫可被归档误杀。

下一按原固定D cache／三sample6.5GiB启动、3.5停止／600秒／Node每子2048／Rust8MiB／kernel Job完整门禁，先做上述新insets源码的**正常App构建/API接线/实际包绑定**。原旧d43e包保护，Android Debug仅QA，不覆盖正式交付；所有connected*AndroidTest/用户设备/全局配置/真实数据凭据外发永久禁。然后新同签名QA包一次保数据升级，正常授权按本轮8owner冷基线与全KV复核，再原生外屏头像中心/5底/11项/Back及内外连续性重验；不偏移点击绕过产品缺陷，不把内屏旧42/五组件绿称新修复已上机。

新恢复若再遇同退出，保留新原HANDLE终态及launcher状态/准确最后窗口、输入事件；先定位触发，软件渲染不是已证实解法，不盲换镜像/图形配置/wipe/快照/降资源门槛。真实IBKR/Query/FundXML/正式issuer仅阻对应层，完整MASTER保持Active。

回滚仅撤MainActivity本轮viewport接线/新增helper、6contract/verifier与catalog原条目新增说明，保留所有此前WIP/字体/IME/FLAG_SECURE/原资料和失败证据。原1815WIP+新helper/contract/verifier/本轮历史doc共1819，当前新本短交接再加1为1820；不reset或还原DB来回滚代码。
