# M0 当前提示修复：x86 QA 构建、升级与分层设备收据

2026-10-12。完整MASTER MC00–18／11模块／G01–24／M0–M5仍Active。ROOT01a08ba0只读协调，本writer01a1300f串行执行；原G03仅权限路由历史。Code baseline 53fa319892676a462533cde44be0b2b1c0b68fde＋DIRTY，分支codex/v00-foundation，原1813 all口径WIP全保。当前摘要见[PROJECT_STATUS](PROJECT_STATUS.md)，恢复步骤见[短交接](M0_PUBLIC_IDENTITY_NOTICE_APP_DEVICE_CURRENT_HANDOFF_01a1300f.md)。

## 本轮实现与绑定

本轮没有再改Identity／InvestmentWorkspace／catalog或金融／Native生产代码。前writer的M0通知scope增量沿原路径进入当前App。仅扩展scripts/build-broker-month-history-qa.py的显式--m0-public-identity模式；原默认M3路径及全部历史／资源／Job／签名检查保持。

- 原M3直接UI输入17项中当前16项逐字一致；唯一差异catalog，严格固定历史26a22d63…到当前e5b82dd3…，承接原M0四项声明输入／必要5用例／零skip／TS0／日志SHA。M0绑定文件完整SHA be8f8da0caafcebff327d589687db702ca45a6ac44cfa8d62726a2ae63d7b0bd。
- M0固定输入Identity.tsx、InvestmentWorkspace.tsx、featureReviewCatalog.ts及IdentityGuest.interaction.mjs，全部当前逐字核对。原必要5用例包含HomeSurface，但没有其回溯全before依赖图，保留此边界，不将4项清单当整个组件compilergraph。本轮未重跑已绿5／金融56／Native业务。
- 历史56保留对应版本范围，明确reusedHistoricalUiReexecuted=false，不冒称新父层全部经56用例重验。历史Native仍严格23→19 unchanged＋4明确差异、当前History26输入与349观测depfile；两monitor变化仅沿原47纯合同证明精确承接。
- 预检PASS，buildStarted=false，.runtime/android-identity-qa/m0-current-app-precheck-01a1300f.log；没有伪造旧schema或宽whitelist。

## 当前实际构建与包

唯一一次正常x86 QA App构建 **49.65秒／exit0／complete=true**。原6.5GiB三采样启动、3.5GiB停止、600秒、jobs1、Node每子2048MiB、Rust8MiB及Hidden kernel Job不变。最低free commit **15214632960 B**；固定D:/CodexBuildCache/nanfeng-zhitou-target，构建前C58.5／D243.13GiB可用，无第二cache／target。

主收据 .runtime/android-identity-qa/m3-bound-m0-public-identity-job-app-01a1300f-x86-64.json；实际Vite／Cargo／既有复制回退／正常Gradle由absent生成APK已观察，sourceStable、monitorSourcesStable成立。813生产＋598测试＋11监控＝1422清单当前稳定，kernel Job complete／ownershipUncertain=false／excluded、residual、Win32、cleanup均空。ROOT另行只读复核1422当前0diff与APK内SO。此清单是实际源码根和声明输入盘点，**不是完整跨crate compilergraph**；inventory明确actualViteAndCargoExecutedGraphCaptured=false且有一项unresolved声明，不扩称完整图。实际dist／编译日志／Native历史depfile各自分层，不以root inventory替代。

当前生成与实际安装APK：

- 572821606 B，SHA **d43e0614ee32a573a15dde2a1b042fdc9b45398676c51448f0d918683d91dc5f**。
- 内嵌x86_64 app SO与固定缓存真实SO精确一致，SHA **b47372af2386d85fb3d79f4e4f30cd857ba15b7b9c64c1f8489423086050c867**。
- manifest SHA **149094ebc0026398080b67d950358d27d2ea3d697a2926b591905554b71c22b6**；包com.nanzhufeng.zhitou.poc.debug／v0.1.0／code1000／x86_64／Debug。
- 当前包实际apksigner重复只读验签；证书 **0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3**，CN Android Debug，与此前包同证书，仅QA、不冒正式发行身份。
- 原d6ef当前包完整保护在m0-public-identity-job-app-01a1300f-x86-64-previous.apk；更早PARTIAL／previous资产不覆盖。

## 原独占AVD、正常授权与升级前保真

原NanfengZhitou_Fold_API35／emulator-5580／D:/CodexBuildCache/nanfeng-zhitou-avd。一次即时startup **17827979264 >= 13421772800 B** 后唯一启动，RAM4096／heap576及-no-snapshot-load／-no-snapshot-save；ini、实际参数、hardware路径逐项核。新helper修正hardware key前后空格，并持原HANDLE轮询，不用stdin EOF或同PID冒称原HANDLE。

qemu **178452**／creationTicks **134362817771561784**／父launcher **188104**；原持有执行session **8746**。最后通过status marker由同原HANDLE再次证明live。原旧173864不动作。未wipe／重建／迁移／转换快照／复制live SQLite-WAL。

冷启动只读明确user0 RUNNING_LOCKED、旧包d6ef、App未运行；boot ID **7de5485d-a1c1-4a50-bd72-2d11b550944e**，首装2026-10-05 05:10:19保持，历史4136 exit-info精确记录仍0，不追定旧原因。一次正规OS PIN后实际RUNNING_UNLOCKED＋Launcher；原App单次启动PID3114。

身份及owner分别在实际正规系统挑战中各输入原受保护QA材料一次，无秘密输出。夹具红灯保留：两个嵌套WebView同bounds令最初唯一节点假设失败；设置按钮屏外，实际滑动进入；初次滑动后的tap未形成所需挑战，凭据夹具在未见字段时退出、没有提交。一次观察实际pointerdown/up/click命中正常身份按钮后，正规BiometricPrompt／PIN字段出现，才输入一次。owner亦先无PIN字段有界等待失败、没有凭据提交，随后静止目标的真实click形成挑战才一次输入。没有重复OS PIN／App重启／数据注入，不能把这些失败轮改成PASS。

升级前8owner／17collections从当前真实普通授权路径只读采集，与前writer01a12fb6-installed最新保留基线核对。原窄规则分类73＋20＋15＋1＋5个读时钟／派生query／broker generation差异，未解释0；普通／AI／配置精确一致。没有新schema忽略或Token读取，原8类完整响应保存在service目录。m3-owner-classified-01a1300f-before-v2.json为本次结果，原raw逐字差异收据保留。

preinstall实际检查8owner引用、无dialog／fileinput、材料在原保护目录，当前1422输入复核稳定。正常锁私人资料后 **一次install-r，4.612秒**；设备sha256sum实际安装APK为d43e，首装未变。m0-installed-01a1300f.json。新App单次启动 **4571**，没有容量错误恢复期间再启动／重装／PIN。

## 当前手机UI与失败边界

内屏842×701：42个已记录ADB实际touch，每个必要输入有观察到的browser click；四公共首页／市场／普通自选／研究不再显示正常私人身份通知，资产／设置保留，全部无私人组件及hscroll。五底入口及头像全部11路由逐一实走，日志m0-physical-inner-01a1300f.log、m0-touch-01a1300f-public-post.json。没有新导航／按钮／皮肤／弹窗生产重设计。

同进程4571折到外屏，普通view生命周期未重启；完整外屏touch矩阵 **未通过**。两次root尺寸比推坐标及一次实际Android无障碍bounds路径均保留observed browser click为0的停点，没有自动tap重试或将HTMLElement.click算物理触控。最后UI已处外屏首页，但不能据此放行42输入／11路由／全M2；外屏click缺失的根因未定位。现有无障碍唯一控件／inert／命中／几何稳定检查仍严格，不能继续靠改断言凑绿。

系统截图层：

1. 最初未指定physical display的exec-out返回警告前缀＋PNG，原五文件不能作为视觉图；PIL失败、原raw文件保留。
2. 正确logical0／实际ON物理display映射后有效2208×1840 PNG全黑，联系表m0-explicit-system-contact-01a1300f.png已实看。真实App Window fl含SECURE，源码AssetAccessController.secure设置FLAG_SECURE，未解除任何保护。
3. ROOT明确允许锁定公共WebView分层证据后，最后唯一实际Page.captureScreenshot **412×797外屏首页**已实看：白卡／正常橙色五底，1项合成普通关注，行情未核验，无资产总额或长私人提示。m0-current-locked-webview-01a1300f.png／SHA3461563d953b7de86307755c55f5b15140f45707c70bcd70abcb318d9c50096a。这不是OS栏、物理Insets或整个视觉矩阵证据，不为QA改全局privacy。

最后13:14UTC只读live：4571／同boot ID、guest／无私人组件／dialog0／fileinput0。全localStorage仅 **nanfeng.workspace-navigation.v1:guest** 从本轮正常导航产生真实差异，其余键逐字相同；原完整before/after保留，精确该键变化仅在service保护记录，m0-current-kv-classification-01a1300f.json。不能称全部KV逐字exact，不宽忽略AI／普通资料／配置。最后13:12UTCNative UI观察未见credential字段或“私人资料已锁定”curtain文本，实际user0 RUNNING_UNLOCKED、App MainActivity focus／logical0、Awake；这些不解释外屏click根因。

**升级后8owner／17collections复读、cold复读、真实Back／键盘／完整滚动／系统Insets／真实异常与未知状态设备路径均未完成。** 新包安装／内屏局部绿色不替代它们，也不代表完整M0/M2/G01–24已完成。真实IBKR／Query／FundXML／v1来源／正式issuer缺材料仅跳对应层，Android主设备与所有connected*AndroidTest永久禁。

## 最后执行权与回滚

ROOT官方报告前两turn因Selected model at capacity terminal failed，本轮仍同sol/medium恢复；不是权限／设备／资源失败，没有模型降级。每次实际fullguard根/本任务sol/medium/never/disabled一致，恢复active turn01a1303c-f1d6-7992-8727-f93978ad3939元数据sol/medium。预算原JS／CLI以官方父terminal、真clock及全流归档hash刷新，实际WARN54.7%／effective542076；raw仅诊断，未改门槛。

writer此后停止源码／测试／build／设备输入；原guardian只继续持HANDLE，不自派新线程。AVD178452／App4571保持live，不能启动另一个AVD／重复PIN／安装／App启动或按旧PID操作。ROOT按已授权串行接续。全局规则／记忆不改，未外发／commit／push／goal complete。

工作流HARD_ERRORS none、AGENTS长度软警告保留；动态文档前快照m0-build-device-before-doc-01a1300f。回滚仅逐块撤本轮builder显式M0模式，保留此前生产M0修复、1813原WIP、包／原红灯／数据。升级包与业务资料不按源码回滚，不能卸载／清数据／复制数据库补绿。

最终收尾门禁 **WARN60.81%／effective589959**，m0-final-budget-01a1300f.json；m0-final-fullguard-01a1300f.json模型／完整权限一致。guardian末次仍同原HANDLE live=true／178452。状态入口首段已回读，原PROJECT_STATUS正文与Mobile历史逐字后缀保留，workflow前后HARD_ERRORS none；当前1815＝1813原WIP＋本轮两doc。此后只保留guardian持HANDLE，writer全部源码／测试／build／设备输入停止，ROOT串行接续，不自派任务。
