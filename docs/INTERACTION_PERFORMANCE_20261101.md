# 全界面交互与加载优化（进行中）

用户最新要求：软件太卡，含加载，全面优化所有界面操作并严格检查。任务契约 `.runtime/mac-continuation/interaction-performance-20261101/task-brief.md`。本轮保持全部WIP，无提交推送发布；原金融事实/权限/未知回执/草稿/视觉合同保持。**性能改动已构建并冻结正式签名候选；生产模式、定向回归及隔离模拟器35步实际操作收口。模拟器图形异常经对照与仅切换renderer后恢复。南烛枫明确选择暂不连接OPPO、先完成其余验证，因此本轮未安装或真机验收；仍有长帧和真实链路缺口，不称全面完成。**

## 已实施的共享修正

1. `identityDisplayRead.ts` 与 `Identity.tsx`：显式只读命令列表按实际Rust读取分支核对。相同owner/grant/mode/preferences/设备及金融开关的正常资料回复只交给原面板，不反复发布身份根状态或根busy。写入/未知命令仍走原路径；权限/账号/设置变化和错误照常发布。只读不推进根请求序列，不能抢占身份检查；排队执行时重新检查当前核验状态，避免旧闭包绕过会话检查或根busy搁置。
2. `publicDisplaySnapshot.ts`：公开行情缓存先立即更新内存，按事件批次合并可丢弃投影写盘；内存/磁盘保持16项及1.5MB边界，pagehide尝试flush，失败保留当前内存。不是金融保存，不更改真实事务完成语义。
3. `useFundSnapshotAssets.ts`：同一访问期已有已验证loaded启动快照时不再立即排队重读全历史；明确reload、无缓存/新scope与锁定仍按原规则读取/撤下。没有跳过真实保存前的冲突校验或原件回执。
4. `MarketWorkspace.tsx`：隐藏市场页不再持续请求五年波动图；active才启动自身读取，退出停止轮询，已发布行情仍可复用。
5. `WorkspacePanel.tsx`：仅显式retainWhileHidden的工作台一级面板减少无关隐藏重组；通过refreshToken立即传播owner/权限/来源变化，其他消费者默认保持原行为。`InvestmentWorkspace` token依赖profile、ledger、preferences、sessionMode、ordinaryNamespace/sourceId/known/readonly、assetAccess.blocked与privacyHidden。`AssetPlatformRangeContext`的同账号范围value保持稳定，防止每次导航无故唤醒资产消费者。

重要纠错：实验中仅靠Context唤醒memo会沿旧props重画，不能更新新children；定向安全测试捕获后已改成显式refreshToken参与props比较。不能退回忽略children且只依赖Context的版本。

## 已有证据及局限

目录 `.runtime/mac-continuation/interaction-performance-20261101/`；永久入口在 apps/desktop-mobile/src。

- `IdentityDisplayRead.contract.mjs`：只读白名单、写入未知路径、grant/owner/隐私revision/恢复/锁定分支通过。
- `InteractionPerformance.browser.mjs`（私有同源workspace-harness.mjs也保留）：真实Identity→Ledger transport，5次合成基金读从6次额外工作台根重绘降为0。会话核验阻止新读、根busy不搁置、写入仍发布、撤销清除私有身份通过；root-security-green.json。
- `PublicDisplaySnapshot.contract.mjs`：50条各40k字符公开响应，旧同步50次全缓存写盘约39.7ms；现同步0次约0.4ms，下一批次1次持久化；新内存立即可读、容量及最后数据正确。此为Node合成CPU测量，不是OPPO提速比例；cache-red/green.txt。
- `FundBootstrapLoading.interaction.mjs`：已有验证bootstrap零重复读取，显式重读、新scope缺失回源及锁定撤下通过；红绿均保留。
- `MarketActivation.browser.mjs`：inactive旧2次五年图读取→0，进入获取、离开停止通过；红绿保留。
- `WorkspacePanelRetention.interaction.mjs`：隐藏无关重组停止，权限token立即更新隐藏内容，返回新内容且保留未保存草稿通过。
- TypeScript最新通过；未编译Rust改动（本轮未改Rust）。差异空白检查通过。

11模块×3轮Chrome开发模式、4倍CPU、14条合成基金导航已经实际测量。旧首批范围约355–893ms，最新约124–583ms；不同次后台负载不完全一致，不能据此给精确提速百分比。最新navigation-matrix.json含CDP TaskDuration/ScriptDuration/Layout/RecalcStyle/Nodes，主耗时仍是ScriptDuration，部分暖切换约150–500ms，**仍有明显待优化点**。必须补正式生产构建的同条件前后对照，不能只用开发React时序宣布最终性能。

旧 `IdentityFinanceFailure.interaction.mjs` 当前29项17过12失败；通过私有Vite逆变换优化前Identity得到同29项、同12个失败名（identity-baseline-comparison.json）。基线进程输出29项后拖挂，已精确终止31546；31557已退出，无残留。不能把这套旧全集称通过，也不能据旧fixture直接认定本轮新回归。

`SecondaryNavigation.interaction.mjs`先缺MutationObserver与真实window.localStorage。已仅补浏览器环境；随后仍2失败，原因是旧个人中心/资产入口假设（如首页直接找mobile-avatar），不得弱化断言。这两个当前入口fixture仍需修复/替代并完成回归。之前有效19项设置/3项退出/真实原生路径证据在UI_NAVIGATION_DELIVERY_20261101，不因本轮跳过而冒称重验。

## 本段继续实现与验证（2026-11-01）

- `useFundSnapshotAssets.ts`补拒绝缓存内部scope错误的边界：正确Map键、错误条目scope原会跳过reload且始终不显示；现在初始化和恢复都拒用，并不携带错误历史约束实际回源。`FundBootstrapLoading.interaction.mjs`先红后绿，证据bootstrap-scope-red/green.txt。
- `fundSnapshotStore.ts`在每次仍完整核验账户及分页目录的基础上，复用同进程已做原件SHA256/来源图片指纹/账户归属校验的不可变原件。私有WeakMap证明绑定owner/account/profile/id/sha与内容；复制、修改、归属或指纹变化均不复用。Hook持有完整历史作为下一次核对基线，不再只传各账户最新一份；锁定/新scope清空。没有新批量API，没有降低历史完整性，没有改archive与保存后精确原件回执链。`FundHistoryReuse.contract.mjs`以140份历史覆盖超过启动恢复128份上限，修前重复140次原件IPC，修后0次；新增一份只读1次，复制/修改/缺失/sha变化/owner变化/停用均测试。**启动bootstrap对象尚未拥有该进程读取证明，首次完整回源仍读取原件；不宣称R02首次保存或真实设备全链耗时已解决。**
- `Identity.tsx`在身份已核对、原生finance open仍在途时先发布该账号的普通工作区；不给私有grant、finance、sample或preferences，Ledger保持不挂载。`useAssetAccess`知道已有恢复在途，防止重复boot或解锁；完整原生响应与既有序列/owner/grant检查之后才发布资产。恢复失败保留普通工作区和明确重试。`IdentityPublicStartup.browser.mjs`先红（挂起open时根工作区不可见），后覆盖普通导航、成功、失败、锁定与注销后迟到回复；已有IdentityAssetStartup/AutoRestore在Mac运行通过，包括20秒超时/晚回包/重试/短后台恢复。
- `SecondaryNavigation.interaction.mjs`按当前资产头像→个人中心→设置实际入口修正过时fixture，并补真实浏览器globals；2项精确来源/滚动返回通过。`AssetAccess.interaction.mjs`更新旧AI入口名和此前已实现的恢复资产自动发起原生验证合同，保留锁定撤下、单次验证、后台、账号晚回包和非安全设备断言，15/15通过；没有为测试修改原生验证策略。

## 生产模式性能与当前回归

`InteractionPerformance.browser.mjs`新增独立build/preview和只关闭隐藏面板保留的测试逆变换，不修改正式源码或覆盖dist。用完整styles.css/compact-navigation.css、同14条合成基金、Chrome4倍CPU、11路由×3轮分别测413/814；先前未引入基础CSS的production-current/retention-off无宽度文件已排除。有效数据为production-*-413/814-navigation-matrix.json与production-comparison.json。

| 视口 | 隐藏面板保留关闭：暖切换中位数 | 当前：暖切换中位数 | 暖切换JS中位数（关闭→当前） |
| --- | ---: | ---: | ---: |
| 413 | 69ms | 47ms | 49→22ms |
| 814 | 61ms | 38ms | 43→26ms |

每变体/宽度仅一轮顺序采样，首访慢样本仍约120–150ms；不是稳健P95、真机提速率或整个任务修前修后比。当前源码另跑真实Identity→Ledger5读仍0次根额外刷新；会话核验、写入发布、撤销清理通过。

本段实际回归：6个定向契约/交互脚本通过（targeted-final.json）；设置返回及两类未保存草稿19/19，权限与后台15/15，次级返回2/2，研究草稿1/1、市场草稿5/5，基金浏览器40项（413/814、校准原件保存回读、详情、断网保留、刷新、路由/重挂载、文件选择晚回包及owner变化），证券搜索两宽度通过并加320px检查；TypeScript通过。Chrome截图先做browser-contact.jpg联系表核验。

旧IdentityFinanceFailure同基线12失败仍继承，不冒称全集通过。旧DraftResumeNavigation脚本已实际发现仍假设删除的“自选证券名称”手工添加字段，不属当前产品入口；失败保留draft-resume-current.txt，其移植试验已撤回，当前草稿证据由真实设置/研究/市场路径分别覆盖，未称该旧脚本绿灯。

## 构建、设备与剩余验收

正式构建已完成；原证书d00718f9…3d28dd25，arm64非Debug、APK16KB对齐、ELF LOAD≥16KB、依赖库闭包及1644份生产输入指纹核验通过。冻结候选`南枫智投-Android-v0.1.0-交互与加载优化.apk`，SHA256 `ee9a331f922cd9f5c9a6d63d51c9b1780545527d7fe1a2a050e69763a9b863f8`。此后只补不改产物的检查。

隔离emulator-5600保数据覆盖成功，安装字节SHA回读吻合；完整首装时间`2026-11-01 18:25:33`、ceDataInode361075、目录保持。原renderer SwiftShader下新旧精确包都曾26–34秒原生首帧/空白，系统设置控制也等待35秒；guest reboot及同原参数正常重开仍异常。一次仅将运行参数切为`-gpu host`后，同一当前APK原生冷首帧566ms、系统设置825ms、热启动73ms；原内存、userdata、无快照策略均保持，native UI随后真实呈现。此为隔离图形环境修复，不分摊为产品/手机提速，也不把Activity首帧当所有业务/行情就绪。

当前精确候选已在真实Android宿主完成35步：五主入口×3轮、搜索输入、实际Android back返回原资产入口、个人/6设置逐层返回、触摸滚动市场456px、市场→提醒→Android back恢复相同读位、Home后台/热启动恢复。原生无安全锁的访客路径始终未挂载`.workspace-ledger`；公开提醒使用的`.ordinary-research-shell`也有通用ledger-shell类，已据实际DOM正确区分，未以其误判私有账本。`native-ui-verification.json`、`emulator-final-identity.json`和`native-final-contact.jpg`为最终证据。专用ADB转发和模拟器XML已精确删除并核验，无未决金融/构建/安装。

独立重置后的该轮原生gfxinfo：74帧，新口径jank56/74（75.68%）、legacy29/74（39.19%）；帧耗时中位17ms/P9548ms/P9965ms，missed vsync0、slow UI thread1。包含页面reload/首次组件、键盘、滚动与前后台的短模拟器样本，**仍有长帧，不能称所有操作零卡顿或替代OPPO测量**；GPU直方图有4950ms顶端桶，原始收据保留，不据它给手机分位估计。没有不同renderer的可比整轮产品前后帧对照，不给精确整包提速率。首次原生失效样本与原参数重开日志也保留。

公开分发依赖/许可门禁`dependency-release-gate.py --verify-release`未通过：原有license/notice/来源证明和锁文件清单不一致等仍缺，dependency-gate.txt保留；没有篡改baseline消绿，没有提交推送发布。APK的原生依赖闭包验证与公开分发资格是不同证据。

后续未验证范围：
1. 南烛枫已明确选择“暂时不方便，先完成其余验证”。本轮可执行验证已收口；以后方便连接OPPO时，再按既有授权同签名保数据覆盖并普通操作，实际复查加载/切换/输入/滚动/弹层/草稿/后台及已存真实资产只读回读。
2. 真实R02首次保存后原件链的设备耗时、实际折叠外屏及所有真实服务尚未全验；不能重复收益保存补证，不把后续缓存收益冒称首次保存提速。
3. 原生短样本仍有长帧，手机首访/冷热与长时间运行未验证；Cargo既有storage/app Release opt-level0拥有历史编译内存背景，本轮未改变且未证实为本次启动根因，后续若有原生计算瓶颈再做有界编译对照，不凭包大小推定。

## 当前设备与安全

手机当前仍为平台管理简洁入口正式包：`.runtime/mac-continuation/platform-management-minimal-20261101/南枫智投-Android-v0.1.0-平台管理简洁入口.apk`；SHA256 `3b54568cdd0b713291a0c9aae66c4d28b3b75a05df2a5ec0c21d4906ffa36be6`，18:57:12同签名保数据覆盖。签名d00718f9…3d28dd25。源/安装收据均在该目录，不要把未来性能WIP说成已安装。真实菜单最后看到盈透/基金，偏好由用户保持，执行者没有切换。

可复用NanfengZhitouNavQA_20261101/emulator-5600，API35 arm64、无快照加载/保存。原锁屏5598不猜PIN不重置，其他项目5596不动。主设备禁connected/Debug/仪器/UIAutomator/无障碍接管/卸载清数据；只用普通操作、screencap和只读元数据，不改网络。真实收益R01已完成不重存，南方/华安逐只累计仍未知。24%彩色增强/650px渐隐/完整白面、功能入口导航R01–R12全部继承，详见前批交付。


## 第14段实际修复、界面追加与最终本地/隔离证据

- 原身份12失败已闭环，最新完整29/29正常退出。修复首次身份guard之外，网络错误核验回执也会卸载旧私人账本/空旧grant，保留同身份可恢复草稿；原件逆变换精确先红。恢复离线/待核验可执行提示；正常成功小字不回填。旧选择器/AI开关/隐藏入口等fixture按当前真实入口迁移，保存语义、安全、回执、不重复写入及owner隔离断言保留。失败清理与浏览器localStorage绑定修正，未force-exit掩盖异步。
- 同步scrollTop零写入与无关DOM导航扫描优化：413/814生产完整CSS、14合成基金、4倍CPU、各两次交错顺序，每宽44个暖样本，暖中位53.85→39.75ms、55.25→40.25ms。无关8次尺寸读取→0，详情深度仍正确。这是本段布局优化阶段对照，不给每个后续界面样式单独分配性能收益。
- 用户4张截图及追加要求：时间范围/共享单行操作胶囊，9页37控件与两宽时间条通过；外层横向80px先红，360/413/814外层scrollLeft现0、内部持仓横移/焦点/纵向阅读保留；平台管理入口置顶左侧32px（13px字/16px图标、独立分隔、无单选圆圈/灰底），弹窗顶部共享44px对称标题行及右上正式Material图标关闭，去掉底部关闭占位。新图联系表平台与原生分别核验。
- 完整历史是另一真实瓶颈：原生市场暖返回三次11498/11461/11411ms；3500行×两指数hook回放对应2→4次重解析、Intl构造7000→14000。每hook有界8项精确回执解析复用及两个固定时区formatter复用后，返回仍2次解析/1次构造；新bytes/fetchedMs/周期、坏数据和冬夏令时独立期望均过。市场激活/4个公开行情及波动契约、TypeScript通过。未改日期、指数、收益或私人金融语义。
- 最新正式候选 `.runtime/mac-continuation/interaction-performance-followup-20261101/南枫智投-Android-v0.1.0-行情长帧与界面交互修复.apk`，SHA256 `3c154c92f24a0e11eea0e2933ab4e4dbb39d5f45d908b5a2608890df13b46c98`；原d007证书、arm64非Debug、APK/ELF16KB、原生依赖闭包、1645输入冻结/哈希通过。已保数据覆盖5600并回读精确字节；首装18:25:33、ceDataInode361075与目录保持。e8af为不含最后行情修复的中间包，不作最终候选。
- 最新源码身份再验29/29；本段23个维护中的脚本通过，新增行情相关6脚本通过；不得把去重前运行次数当独立测试数。额外旧SettingsDraftLifecycle整合前8项globals/导航fixture仍单列未通过，未假装全仓库全集绿；当前设置草稿由19项维护中真实入口回归覆盖。
- 最终AVD 20次分层动作及35步常规输入/搜索/返回/6设置/滚动读位/前后台通过，无私人Ledger挂载。市场暖三次1583/676/685ms，包含ADB/协议/两RAF，不能当纯渲染/手机触摸时延；Tracing中累计microtasks墙时约33990→1255ms。未给手机提速比。
- **剩余长帧仍未关闭**：最终20动作带Tracing 48帧P95 400ms；另35步不带Tracing但含reload/键盘/首访/前后台141帧P95 450ms/P99 1000ms。样本/动作不同，不拼成前后帧比例。系统设置同AVD4次原生滚动49帧P95 150ms/P99 300ms，说明宿主也不平稳；不能把其余全部归为环境，仍需全历史真实组件生产重放、逐动作JS/布局/绘制/CPU与墙时分离。不能关闭用户其它应用或动5598/5596来美化指标。
- 当前无构建/安装/金融写入在途；9个本任务forward精确清理并核验本地端口关闭。OPPO没有操作，没有真实收益重存/付费请求/提交推送发布。原R01–R12/真实R02/实际折叠及公开分发许可缺口继续继承。

本段集中证据：`.runtime/mac-continuation/interaction-performance-followup-20261101/` 的 `regression-complete-summary.json`、`history-regression-summary.json`、`final-history-identity-29.txt`、`isolated-comparison-summary.json`、`native-history-comparison.json`、`native-ui-verification.json`、`native-settings-control.json`、`release-verification.json`、`forward-cleanup.json`。当前继续边界以CURRENT_HANDOFF为准。


## 第15段完整组件重放与追加产品瓶颈（2026-11-01）

- 核对完整19ID清单与SHA a17e3631…ee5ef，沿全部WIP、18项完成证据及全部禁止边界。唯一写者现为15。只操作5600，无OPPO/金融写入/付费/发布。
- 从5600只读公开缓存取得VIX约9306条、VXN约4312条完整Cboe历史（原CSV头尾换行另计）。完整MarketWorkspace/VolatilityPanel、生产React/CSS、413/814、4倍CPU，逐动作CPU profile/source map/布局/绘制归因，不再以hook代替SVG。
- 修复查点重复全历史筛选及路径生成：latestDaily从末尾找两条有效记录，主线/均线/导航器路径按实际数据/范围/量程复用。完整路径、缺失段、周期切换、SMA、隐藏恢复与同一组件新回执失效均验证。浏览器每宽4轮：暖返回Script中位38.0/41.9→23.0/23.0ms；10次查点67.5/70.3→43.2/43.3ms，仅为该环境本段对照。
- 原生CPU另证同回执重复公开快照序列化与同步写盘。新增公开缓存回归先红3次写入≠2、后绿：相同已落盘回执不重复写；新时间戳仍写；失败回执保留dirty可重试。缓存阶段native setItem样本约509→49ms，不换算整包/手机提速。
- 系统表面同步器在普通DOM变化时反复同步查询native inset，独立回归先红6≠1；只在初始化/视口/前台事件查询，颜色变化仍响应DOM。叠色/遮罩/resize/清理及native前后台安全区48.7619px一致通过。
- 六个行情/缓存脚本14项通过，单独缓存失败重试与系统表面回归、TypeScript通过。缓存阶段正式包完成43普通操作（图表/搜索/设置/Android back/读位/前后台）。CDP Runtime.enable会重放同一旧异常timestamp，保留两次失败记录；最终用观察起始时间区分priorErrors=1、新异常=0，未过滤新异常或force-exit。
- 最后正式包：thread15目录内“南枫智投-Android-v0.1.0-完整行情与原生交互修复.apk”，SHA fea299b1fa44e655f4ae1ac20c36429e55ce8c29f12aeb57fd85a7cbdd933547；1645输入/原证书/非Debug/arm64/16KB/依赖闭包通过，5600精确字节与原首装/inode保持。其后20动作及前后台inset通过。最后市场暖1079/925/549ms（Script470/131/326ms、Layout84/71/84ms，含ADB/协议）；缓存阶段365/515/617ms，不能把不同阶段/宿主波动拼百分比。
- LONG_FRAMES整体仍不宣称关闭：原生尾帧/GC/调度仍波动，后续UI改动须相关回归。新增用户账号参考设计、设置全页面一致性和自选个股长按快速编辑，转入同一任务继续实际实现。

证据：`.runtime/mac-continuation/interaction-performance-thread15/`，包含final-browser-comparison、原生CPU/trace、snapshot/surface红绿、release-verification、emulator-history-final-installation、cache-native-ui-verification、after-native/foreground-insets。fea候选不含后续新增界面需求。
