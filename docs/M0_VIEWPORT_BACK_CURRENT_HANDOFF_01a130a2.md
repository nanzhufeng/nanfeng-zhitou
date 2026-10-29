# M0 视口上机与 Back 当前接续

2026-10-12，唯一 writer01a130a2，ROOT01a08ba0只读协调。MASTER MC00–18／11模块／G01–24／M0–M5保持Active。53fa319892676a462533cde44be0b2b1c0b68fde＋DIRTY，codex/v00-foundation；原1820 all WIP保留，源码增量后1823，本交接新增后1824。没有reset/clean/stash、DB回退、子agent、connected测试、用户设备操作、全局GPU/安全/分页调整。

## 当前事实与证据层

1. **视口修复已实际入包并上机。** 新显式 `scripts/build-broker-month-history-qa.py --m0-native-viewport` 只读绑定3634ac79的Native2／6几何／5UI；原public模式be8f及历史56、23/26/349、两monitor原47证明未改。旧public预检因当前catalog真实变化exit1保留。正常App编译42.30秒，Gradle成功；Job收口Java194216/conhost148048残留，complete=false原样保留，之后进程表为空且原HANDLE已关闭，不能补造旧终态。
2. 独立包核验 `.runtime/android-identity-qa/m0-viewport-apk-verify-01a130a2.json`：APK **23ec02eaccdc1e22ec63646272739d8be592a2852e4c9ce1f9b5eb2af1dd4f3d**／572821606B，SO **9af188b662f17c1a83229a89e59738ae23b57589b1388db0e5174e4b4fec05ec**；APK/SO精确、Manifest包/Activity/x86_64、实际v2 Debug签名 **0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3**。MainActivity实际Kotlin任务执行、字节码和classes7.dex包含viewport；实际声明库存1413稳定，非完整compiler graph。符号链接失败由原校验复制路径正常处理，非最终构建失败；没有改系统权限。旧d43e已保护。
3. 在无活buildhelper、包/源/API/SO/signer严格绑定的条件下，ROOT裁决允许隔离QA，**不将Job PARTIAL或Debug包改称完整构建/正式交付**。新即时14534303744>=13421772800门禁、同D userdata／5580／RAM4096／heap576／no-snapshot-load/save，复用上一单实例swiftshader且明确退出问题仍未解决。原qemu163260、launcher163344、guardian session50050；boot **9a75cd5c-9af2-4bfb-b629-a90ddac32fb0**。旧安装d43e/首装2026-10-05 05:10:19确认后一次install-r到23ec，首装不变；App **3458单次启动**。
4. **外屏实际42触控全部成功。** 同PID由内屏折外屏；412×732。五底＋头像全部11路由、公共首页/市场/自选/研究无私人提示，资产/设置有真实私人锁状态，无横溢出。头像实际中心 **[94,206]**、bounds[34,146,154,267]，避开旧StatusBar[0,0][1080,110]；完整pointer/touch/click且精确一次click。原[94,96]零事件保留。`m0-touch-outer-01a130a2.log`、`m0-touch-01a130a2-public-post-outer-a11y.json`及service/m0-input-events-01a130a2-public-post-outer-a11y.jsonl。无偏移点击、DOM.click或CDP认证；不重复旧内屏42。
5. 正常系统身份挑战一次→本人明确离线→正常系统资产挑战一次后，**8owner／17collections** 当前23ec保真：`m3-owner-compare-01a130a2-installed.json`、`m3-owner-classified-01a130a2-installed-v2.json`。沿原窄规则73/20/15/1/5分类，unresolved全0，ordinary/AI/config exact；全部原始响应仅service保护目录，无新0baseline/广泛schema忽略/金融confirm。

## 真实 Back 红灯与 native crash

- 真实头像菜单打开后只发送 **一次系统Back**。Activity焦点到Launcher，WebView菜单仍挂，失败保留 `automation-app-back-menu-01a130a2.json`／`m0-back-menu-01a130a2.log`。不能称Back已完成。
- App随后终态：实际exit-info匹配本boot PID3458，设备时区GMT，**2026-10-12 15:25:22.844，reason5 APP CRASH(NATIVE)，status11**。fatal signal11/SI_KERNEL/fault0。头像点击前UTC15:25:21.854719、Back结果保存UTC15:25:23.020007，Back命令本身未单独保存精确UTC，不捏造。
- 匹配PID的tombstone保护于service/m0-native-back-tombstone-01a130a2.log，44KB；ABI x86_64。主栈前四帧Trichrome libmonochrome_64.so，BuildID **2fdf3a989203643cc036b36c2d7975dfe53e8ca3**，ART后有WV.n7.destroy。自有SO精确绑定不等于这些外部模块的符号；没有匹配Chrome符号可用，不拿自有SO乱symbolicate。**未证明JNI/Wry/新Back代码根因；新代码当时未安装。** AVD仍原HANDLElive，与App crash分开。
- 试图按ROOT允许正常返回时，先验pidof已无3458，脚本在am start前停止；没有重启App、重复Back/安装/认证来追绿。`m0-after-back-exit-info-01a130a2.txt`和crash/tombstone保留。

## Back 最小实现与最新包

复用已有关闭权威：新mobileBack.ts只选最高优先级一个消费者，不广播伪Escape。PersonalMenu个人/全部功能用同onClose；AssetOverview用原onBack；既有退出/注销确认只取消，dirty/uncertain无更高弹层时打开原保护确认，不丢草稿/不重发请求。Native OnBackPressedCallback先检查实际IME并正常隐藏；单UI事件未消费才平台Back。请求epoch在onPause/WebView更换/销毁失效，旧回包不退出重新前台的Activity；原隐私onPause锁、viewport/font/IME规则保持。原功能审阅mobile_fold_navigation同步，无新常驻按键。

- 3必要公共组件行为 **3/3零skip，5.2814242秒**、TS exit0；原生Back失败是真red，首轮两个按钮复合文本夹具失败不是产品red。`m0-mobile-back-needed-01a130a2-green.log`／ts；新不可变 `.runtime/android-identity-qa/m0-native-back-ui-binding-01a130a2.json` SHA **eb69ca715c2719530537c10786dbd15124525c6aecd37f3497c458e4f4b21d56**。声明测试后hash，非整图；Native API在该证明创建时尚未编译，证明本身不覆盖更新。
- 新显式 `--m0-native-back` 预检通过；实际正常App编译 **44.18秒**／Gradle成功。原600秒/三sample6.5GiB启动/3.5停止/Node2048/Rust8MiB/固定D缓存/Job门禁不改。Job仍PARTIAL：Java94488/conhost160132，原HANDLE已关闭，现进程表无残留；不复建擦红、不改两monitor源码/47历史证明。
- **最新实际包已独立核验，未安装：** `.runtime/android-identity-qa/m0-back-apk-verify-01a130a2.json`：APK **ee9764c112bbf0bf64fedcae3049e842bdc1a49bc0f96f119235152eca9a676f**／572821606B，SO **825eba69393688250807f1c18c0da823de6bf7639834cc1e08b7a1948eb7cfab**；同实际v2 Debug证书0f89，APK/SO/manifest/x86 exact。当前实际库存1416稳定；MainActivity、Back callback、IME API、Lifecycle epoch实际编译，classes7.dex含Back事件；不是纯helper或stub。MainActivity93325751、BackHelper80f96fc0、ViewportHelperd315f3b0；callback class b713e923。**Back／IME／新包保真／崩溃修复均尚未设备放行**，当前userdata安装仍23ec。前23ec及旧d43e保护，不混包。

## 关闭、KV与当前执行边界

最后成功保护KV是service/m0-touch-01a130a2-owner-post.json（3键）；与0f-last-live两条真实导航键不同（guest与该QA account），其余精确。并非崩溃后最后WebView重读；post-crash/cold 8owner尚未做。材料仍在原保护service，不输出/上传secret/access_id/rawprivateDTO。

确认App无进程、当前Launcher无App/系统文件弹层、8owner最后成功响应及恢复材料已保护后，原守卫同HANDLE执行sync＋emu kill，**normalClose=true／originalHandleTerminal=true／guardian exit0**；不把未单独读取的qemu ExitCode冒称0。`.runtime/android-identity-qa/m0-preclose-approved-01a130a2.json`／m0-owned-avd-01a130a2.json。当前qemu/emulator/buildhelper **0**，没有live守卫宿主须保留。

OS入口前两次未出现字段、无PIN；最终先观察Awake→实际display0正常上滑→唯一SystemUI字段同一序列，PIN合法一次成功，未改timeout。设置页嵌套a11y WebView相差3px导致旧fixture红；改为真实祖先WebView与CSS/dpr≤1px一致，仍要求唯一原生目标/当前激活display，随后正常认证成功，不放宽权限。

## ROOT下一步（唯一串行，勿恢复旧G03）

1. **无需再编译当前源码。** 先回读上述ee9764新包／eb69源码/API/实际签名/原Job PARTIAL，再即时12.5GiB门禁下同原AVD/root/参数/no-snapshot受控cold；新boot正规OS PIN同序列一次。核当前安装23ec与首装，再一次同签名install-r到ee9764，禁止wipe/新AVD/快照/修DB/用户设备。
2. 本包正常头像→一次Back应只关菜单并留同Activity；全部功能与邻近资产图按当前priority；实际IME首Back先收键盘。无消费者平台正常Back另保留其真实生命周期/exit-info；不将3组件/编译代设备绿，也不假称Chrome destroy crash已修好。
3. 正常合法身份/owner授权后按原0f-before与本轮installed完整原响应复核8owner/17collections、全部KV；仅原窄分类。继续内外连续性，不重跑旧金融56/内屏42/大量微case；真实Query/FundXML/发行issuer缺仅跳对应层，完整MASTER不暂停。

writer已WARN60.1%／effective396945（原JS/CLI、真clock、官方父terminal及完整归档hash刷新），此后停止源码/测试/构建/设备输入，只同步交接和官方final；ROOT自动续派，不自行创建第二写者。workflow审计exit0／HARD_ERRORS none，全局AGENTS软长警告保留；全局规则/技能/记忆未改。状态更新前快照`.runtime/android-identity-qa/m0-before-status-01a130a2`。回滚仅撤本轮adapter新显式mode、Back Native/共享hook接线与原review说明增量，保留viewport、此前1820WIP、原包/资料/失败证据；不回滚DB来回滚代码。
