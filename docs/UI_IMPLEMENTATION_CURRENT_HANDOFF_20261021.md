# 当前接续 — 2026-10-26 AI服务复查修复

当前交付（2026-10-26，AI服务复查修复）：已修复6类遗漏：真实Native保存DTO字段不匹配、重开后的平台凭据复用、切模型丢失输入Key、连接测试中可改配置、Android恢复只读状态仍可创建Key、切平台误报已配置。完整Native Stage/严格Service字段已纳入实际入口fixture，保留此前南枫AI式设置布局与MC-17职责。详情见 [AI服务接通记录](AI_SERVICE_MODEL_20261026.md)。

本轮验证：交互30过、实际设置入口8场景过、原生专项2过；前轮其余原生证据按未变范围保留。Windows修复版普通Release与BAT收据核对通过，SHA-256 `5e1c0b6506f01738444f8033a43a1f05972d42b5b2bd30fc42406f9da73106e2`，`NotSigned`，入口 `启动南枫智投.bat`。Android正式ARM64修复包 `artifacts/android/南枫智投-Android-arm64-v8a-cedc0a11e273.apk`，固定证书验签、16KB对齐、非Debug/Probe、当前前端/Native匹配；仅保存，未安装。收据 `.runtime/ai-service/audit/summary.json`。普通未登录研究AI生成仍未接通；真实Key/API费用、真机UI/原生网络仍未测。未操作真实金融记录、未提交推送，保留无关WIP。

## 前批交付记录

当前交付（2026-10-26，研究／市场交互与公司选择）：研究四个同级页统一顶栏、页签矩形及横向边距；同级保留底导，估值／日志工作页和机会详情隐藏底导。估值删除两处重复选股入口，点公司名称弹出全部当前自选，点选立即应用并读取估值；保留草稿保护、范围校验与失败重试。市场时间框为胶囊，事件开关接通6个核验历史事件：自然日定位、随范围筛选、密集合并、点击看详情／官方原文。删除旧事件不可用小字，未加成功提示。详细记录见 [研究与市场交互](RESEARCH_MARKET_INTERACTIONS_20261026.md)。

验证：研究页签／选股4尺寸通过，波动内外屏与失败场景4过，历史数据合同9过，底栏2屏回归通过；TS/Vite及正式ARM64构建通过。包 `artifacts/android/南枫智投-Android-arm64-v8a-92b314a14793.apk`，SHA-256 `92b314a1479351fbe354b7739c681bb73d11fa92cdd8ba8530849d9b86bcdc3b`，证书仍 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`，不可调试、16KB对齐、当前前端和Native及120图标匹配。仅保存，未安装；没有读取或改动真实业务记录，真机内外屏／系统返回／TalkBack未补验。收据 `.runtime/research-market-ui/package-verification.json`，前端证据同目录及 `.runtime/volatility-ui/browser-verification.json`。源码入口仍 `启动当前源码界面.bat`；保留全部无关WIP，未提交推送。

当前交付（2026-10-26，首页研究工具台）：原六工具改为全宽功能卡并保留原APP图标／顶部／底栏。首页底色#fafbfc，外屏单列、621–799px两列、800px起三列；筛选选中为胶囊，每卡只留两项标签和简短单行说明，卡间距10px，去掉黑色焦点框及图内说明小字。顶部三个指数完整显示、窄屏保留价格／涨跌幅／真实走势，缺数据保持空值与图标重试，不填示例行情。财报预览按用户实际桑基图重做收入汇合、营收分流、利润／费用逐级拆分，只作装饰图形，不显示示例金额。精确六个URL与Native白名单同步，复用原外链处理器与提醒读取；未扩展网络权限。修复跨路由返回时沿用旧子页深度导致底部占位变更、首页滚动位置被截短的问题。

验收：实际首页7个宽度、四种筛选、六链接参数、键盘／折叠／切页状态、标签数量、说明单行、三个指数完整边界和滚到底部可见通过；提醒隔离来源与详情／两种返回3屏通过，底栏回归2屏通过，注册外链与保存读回保护通过；TS及ARM64 Release通过。正式包`artifacts/android/南枫智投-Android-arm64-v8a-b64d76488f21.apk`，SHA-256 `b64d76488f216f03b4df9c40f6e1b0dcc00d7077e409d8a029284a5c2c8421bc`，原正式证书验签、16KB对齐、非Debug及包内当前前端／原生库核对通过，**仅保存未安装**。PNG预览`.runtime/research-tools/sankey-card-430.png`及`-814.png`；证据`.runtime/research-tools/browser.json`、`package-verification.json`，源码启动BAT保持。浏览器验收不等于真实手机／原生系统浏览器已验；公共网站web工具本轮不可访问，不称六站可用性已验证。此前账号／数据持久化边界不变，未操作真实数据。

- 当前正式包b64d76488f21已冻结，不再重签/重建。本人说“先保存新包”，即使USB连接也不得安装；手机最后只读确认仍92c48cef6169。后续验证真实自选/研究前先核对原账号及原记录数量/来源，不以系统目录标识充当内容恢复证明，不卸载、清数据或执行恢复覆盖。
- 源码、红绿证据、已知旧失败和本地测试断言输出异常的处置均在.runtime/session-persistence；未触及真实业务数据。复用源码BAT。所有旧“构建中/待接线”阶段记录由本段覆盖。


当前交付（2026-10-25，头像版已覆盖／去过程小字版待手机重连）：Google真实头像正式ARM64包92c48cef6169已同固定证书保数据覆盖OPPO PKH120 user 0，安装字节与正式包一致，appId10432／dataDir／首次安装时间／ceDataInode2040528均保持，MainActivity已Resumed；没有卸载、清数据或检查私人内容，真实Google头像仍待本人观察。正式Android编译发现并补齐锁定身份响应的google_avatar=None遗漏，修复后Release通过。本人随后要求永不添加内部过程提示，已从共享Workspace删除后台通用成功／处理中小字、正常会话说明条及账号页重复说明，并将固定规则写入AGENTS；真实失败和具体确认保留。最新正式包487cd52cfdbf（完整SHA-256 487cd52cfdbfa02d464a1df8bf5eafa1795752a04fcd9ff5d127a9a8fc4dbb67）已验签、不可调试、16KB对齐、当前前端及原生头像代码在包内。手机在92c48安装后断开USB，已请求重连，最新487cd包尚未安装；不得把旧包安装证据称为新包已安装。当前身份公开入口2项通过；旧IdentityGuest 4项因已删除旧入口失败，修改前组件隔离基线同样4败，未冒称全集通过。证据.runtime/no-process-hints/verification.json及.runtime/google-avatar-install/installation-verification.json；源码启动BAT保持，全部WIP保留。

- 交付后缓存门禁仅因C盘19.63GiB低于20GiB预留而blocked；无target超额、无清理错误。已完成的签名包有效，连接手机后直接运行.runtime/no-process-hints/install/capture-before.py核对，再运行install_verified.py覆盖；不要重打包。后续新构建先恢复既定磁盘预留，不擅自清理真实资料。

当前复查（2026-10-24，源码修复＋正式包就绪，手机断连）：修复公司Logo在未知市场、交易所前后缀冲突及纯数字代码忽略明确交易所时误配的问题；研究索引为读屏补主题／数量／资料／状态／日期描述，保持同排布局和原点击返回。图标120项／29代码案例及两屏4检查通过，读屏2、研究同排3、目录返回2、搜索添加2、完整入口2通过，最终TS/Vite与ARM64 Release构建通过。正式修复包`artifacts/android/南枫智投-Android-arm64-v8a-2f6d7747e080.apk`，SHA-256 `2f6d7747e080edce021c63534130bdaf0ae33aa410ee5defee40d3bcfe2dc093`，沿原固定证书验签、不可调试、16KB对齐；包内当前前端index-BXSSjsKM.js及120图标已核对。该轮ADB无设备；本人随后明确只保存修复包，本修复包未安装；上次手机确认版本仍为c9eb6fff1f2b。真机状态栏／内外屏与TalkBack未补验，不以浏览器结果替代。证据`.runtime/post-install-review/verification.json`；不卸载、不清数据、不操作真实金融记录。

- 本人本轮明确授权“打包正式签名、保留数据覆盖手机，看内外屏”。正式ARM64 Release `c9eb6fff1f2b` 已固定证书验签、不可调试；正式路径和完整哈希见PROJECT_STATUS及`.runtime/android-release-build.json`，不再构建或重签此冻结产物。
- 手机3B157F009E800000／PKH120、user 0原包`bc046c2ae60e`，发行证书一致后install -r成功；安装包字节流回传SHA-256等于本地c9eb…，appId10432／dataDir／2026-10-21首次安装时间不变。应用进程及MainActivity Resumed已核实；只做正常启动，未读取或操作真实金融记录。安装前外屏记录1140×2616、density覆盖442、font1.0；内外屏效果交本人折叠展开检查，不冒称真机视觉全过。
- `.runtime/formal-ui-update/`有安装前签名与元数据、preinstall／installation-verification、构建日志和缓存门禁。原生编译36.27秒，通过现有已核验复制路径处理Windows符号链接权限后的Gradle Release打包，127任务23执行104复用；原盘符N已回收。当前包包含index-DKczSjRI.js／index-DBJ9z1Fm.css与120图标路径，libSO字节等于固定D盘Release缓存。前批“未打包／未安装”仅为历史阶段结论。
- CompanyLogo.tsx统一精确代码与加载回退；companyLogoCatalog.ts有116公司＋3ETF＋1基金标识、151别名。WatchlistPageView／SecuritySearchAdd直接用共享组件并传市场和证券类型，ResearchIndexView保留兼容导出。各公司原图内置public/company-logos；manifest含来源／SHA-256，NOTICE与Simple Icons许可证已随构建复制。保留原public/design图，不按证券名称猜Logo，不借用公司Logo给杠杆ETF。
- `.runtime/company-logos/verification.json`记录源码／120资源哈希与检查：专项4过、21别名案例、两屏自选22行、断图占位与切换恢复、运行外部图标请求0；搜索添加2、研究同排3、实际入口2通过，TS/Vite通过(index-DKczSjRI.js)，生产输出逐个哈希一致。联系表和候选保留于此；候选中照片／白图／失败请求未进入交付目录。旧仅11图标的映射已替换，未知公司仍诚实占位。没有Native包或安装；后续手机验收仍须明确授权正式同签名覆盖。
- 本人再次指出截图未落实同排；已修正真实ResearchIndexView：外屏公司左／研究信息右，主题、资料／状态／短日期在右侧组内；内屏维持五列表格。approved-pages.css与confirmed-layout.css的旧research-index-row规则已移除，避免位置选择器把新信息组误当最后一列而铺满。
- `.runtime/research-inline/`有修改前4份源码快照、空／有研究与长名称的三宽前后截图和联系表、最终哈希及verification.json。专项3通过，实际目录详情返回2通过，完整入口2通过，TS/Vite通过（index-BAIxFwg5.js）。未生成Native包或安装手机，源码启动BAT沿原路径。前批间距／删除入口／搜索交互均保留。
- 本轮已完成共享间距与各页面所有者调整：模块28–36、标题到内容12、关联内容16、紧凑内容8 CSS像素；替换全局五分之一内容压缩，保留顶栏／导航与严格参考的搜索页。当前市场不恢复旧概览和宏观与风险，前批重复入口清理保留。
- 证据及分层边界见[本轮记录](UI_SECTION_SPACING_20261024.md)；18主页面+6财务／估值内外屏对照、波动4、个股图2、重复入口2、搜索2通过，TS/Vite通过。固定源码启动BAT已核对；无Native包／安装／真实数据操作。`.runtime/section-spacing/verification.json`与backup可定位本次WIP。上下文门禁因有效Token超过100万要求紧凑交接，已更新本文件；不自行创建新聊天。
当前汇总结论见 [PROJECT_STATUS](PROJECT_STATUS.md)，逐项实现、数据计算、验收及回滚见 [波动环境实施与验收](VIX_VXN_VOLATILITY_IMPLEMENTATION_20261023.md)。本轮源文件未提交，保留全部无关WIP。

- 当前重复入口清理：按本人截图与追加要求删除首页关注/研究重复目录及模块跳转、自选常驻添加和关注笔记、研究最近记录、财务重复研究按钮、市场泛跳转、个人中心全部功能及提醒/日志快捷项；AI任务记录在研究工具栏唯一入口，投资终端在个人管理保留。指数/市场工具/具体待办、空自选单一添加、必需选股、数据详情/提醒设置、业务数据与原保护返回保持。详情和入口矩阵见[本轮记录](UI_ENTRY_DEDUPLICATION_20261024.md)；`.runtime/entry-cleanup/`保存备份、联系表、收据。内外屏专项2、研究返回2、搜索首页回归2通过；未安装手机，不称Native整体完成。
- 前批搜索首页：按第二张参考图重做圆角灰框、历史标签/下方清空、双列热门及灰底，搜索隐藏底导、退出恢复；本人追加要求底部说明删除、收起仅第一行、长按任一激活全部删除图标。普通点按搜索、连续删除、空白退出、折叠隐藏项inert；历史沿原namespace/localStorage写者。组件两屏和完整InvestmentWorkspace入口两屏均通过，原搜索结果两屏回归/TS/Vite通过。初次全页发现旧form label column、取消跨列、section边框干扰，已修复后通过，不只凭组件图交付。备份与哈希`.runtime/search-home-ui/`，对照`design-qa.md`；新源码未打入手机包。
- 前批顶部与图表：全局MainActivity及日夜主题白底/深色状态栏，保留原安全区和系统字体缩放，关闭WebView整页缩放；StockOverviewView使用独立图窗双指缩放/横拖/复位。内外屏专项2通过，App缩放比1、标题/报价/底导尺寸稳定、图外双指不放大、图内纵向滚动正常；波动环境4场景回归、TS/Vite通过。Android仅离线ARM64 Debug变体Kotlin/资源编译通过，未生成/安装包；Release门禁因未载入签名环境而拒绝，不冒称发行通过。详情见[本轮核查](APP_CHROME_CHART_ZOOM_20261023.md)，证据`.runtime/app-chrome-chart/verification.json`。
- 最新搜索结果：`SecuritySearchAdd.tsx`/`security-search.css`改为本地图标＋名称/市场完整代码＋彩色价格/幅度＋加号/勾选。`ResearchIndexView.tsx`补GOOG→googl同公司图标；没有图标的证券用缩写占位，不伪造ETF品牌。保留原添加写者、去重与查看返回；内外屏专项2场景通过。TS/Vite通过；原大旅程快速模式在自选断网提示超时，修改前模块对照同样超时，正常轮询模式未跑。汇总为`.runtime/search-result-ui/verification.json`，未操作主设备/安装。
- 市场 → 波动环境已接入 `VolatilityPanel`；全历史保留在Cboe解析的 `dailyHistory`，仍用原生支持的5y请求，不新增网络服务。移除旧1400行截断；当前本轮新前端未打入手机安装包。
- 最新入口裁决：删除市场“概览”“宏观与风险”入口及页面挂载，只留“波动环境／事件／观察与信息源”；市场主组件只轮询VIX/VXN，不再请求已移除概览指数。原源目录与其他页面不扩大删除。
- 最新本人裁决：删除日/周按钮，八档默认蓝5Y；VXN改暖橙#d88727、VIX青绿；内屏同样核对，四统计同排。原图紫线、十档及旧“删除统计卡”的历史裁决都被此次明确要求覆盖。
- 完成双线/面积、原始逐日查点、双手柄和区间平移、主图平移/双指缩放、SMA20与技术指标弹层、同日差值和三年/五年分位及样本说明。事件缺可靠来源，已明确禁用；不伪造数据。原整圈蓝框是键盘焦点，已改轻提示。
- 验证：核心9、功能审阅组件2、Cboe/公共行情合同通过；真实MarketWorkspace隔离浏览器内/外屏及单/双源失败共4场景通过，TS/Vite通过，官方CSV和独立Decimal复算通过。`.runtime/volatility-ui/source-hashes.json`记录本轮源码；检查汇总为`checks.json`/`final-checks.json`，数据为`public-data-verification.json`。旧PublicFeatureReview旅程2败，修改前备份隔离对照也是相同旧入口失败；不反复重跑或扩大导航修复。
- 下一层如需手机验收，须先获得明确安装授权并按原正式签名核对；本轮仅做离线Kotlin/资源编译，未组装Native包或安装，未操作主设备。浏览器逻辑视口不冒充真机安全区或物理字体已验。复用根目录`启动当前源码界面.bat`；此浏览器入口没有原生行情/资产能力，不指向旧Release。
- 用户询问盈透历史隐含波动率API价值，已查官方支持OPTION_IMPLIED_VOLATILITY；建议作为以后个股/ETF补充，当前VIX/VXN继续Cboe。没有授权本轮改接、安装Gateway、订阅或账户操作；账号资格/订阅/覆盖待实测。
- 本次high获用户明确同意，未修正其他聊天。后续仍按当前授权及项目门禁核对，不把本次例外永久扩大。

## 前一增量：盈透真实 Flex 下载与读取（保留原证据）

用户要求继续官方Flex配置、真实下载核对，必要时打开登录页，明确“先别安装”。已完成本次官方查询/服务下载/核心来源核对；不把此结果称手机端完整验收。单主代理，全部无关WIP保持。

## 本轮结果与可复现证据

- 用户在原Chrome官方页重新登录，活动查询创建页已正常加载。实际保存单账户、上个月、XML、yyyyMMdd/HHmmss/分号格式的活动模板，区段为账户、NAV、现金、执行成交、汇总持仓、现金交易详情、公司行为详情，保留上市交易所。官方完成页、返回列表和Query ID已核对。凭据不生成/不轮换，原服务权限不改。模板标识与账户尾号只保存在忽略目录收据；截图 `.runtime/ibkr-read/flex-query-created.jpg`。
- 浏览器下载监听超时后，内部Chrome下载页被URL安全策略拒绝；没有绕过或扫描浏览器文件。改用固定官方HTTPS SendRequest/GetStatement只读验证，成功返回2026-09单账户月报。Token通过当前用户专属命名管道仅在内存中传递，不进入脚本参数/聊天/日志/存盘；原件在仓库外当前用户DPAPI加密，目录ACL仅本人和SYSTEM。Windows只读检查脚本位于忽略目录，不冒称正式App原生传输已验。
- App同一核心解析实测11持仓、3成交、3分红、15税款现金来源、3现金币种行；12条税款事件原日期较早但报表日期本月。原始金额/数量/成本、双日期和49个NAV金额分项逐项核对通过。原件与解析哈希一致，具体服务及核心收据 `.runtime/ibkr-read/flex-live-verification.json` / `live-native-parse.json`。不将来源字段核对称完整账本对账。
- 核心修复：CashRecord可选report_date并锚定报表月份、保留date_time_text；原生NAV别名映射冲突拒绝，补全明确金额分项，TWR不算金额。标准来源v5/现金v2；旧无字段序列化兼容。SourceAudit区分两日期及跨日期说明。扩展NAV未纳入既有计算口径的非零金额保留coverage gap，防止漏算后认证成功。唯一详细决策在[盈透ADR](ADR_IBKR_MOBILE_READ_20261023.md)。
- 回归：核心现金3＋标准来源5、存储来源/经济审阅各1、新公开NAV覆盖1通过；来源UI13通过0失败2跳过（旧混合Native夹具环境变量未配置），TS/Vite通过。只读检查器 `crates/core/examples/flex_report_readonly.rs` 经固定缓存构建，只走stdin并仅输出无金额/账户全号的结果，不运行App、绕过身份或打开真实账本。
- 正式ARM64 Release `4a3144706083`，SHA256 `4a314470608327f9798ad192cab44bcc81b7c7900b222a6470c70db363991070`，固定发行证书 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`；非Debug/Probe，包内原生库与当前固定缓存同字节，新解析版本和当前前端入口均存在。包名 `南枫智投-Android-arm64-v8a-4a3144706083.apk`，收据 `.runtime/android-release-build.json`。4472c8067ebd是加入最后NAV覆盖保护之前的中间包，不再作为当前交付。没有安装/设备操作。

## 下一步边界

- 本轮任务到官方查询、真实HTTPS下载和App核心原值核对；手机App实际保存凭据、下载、显示尚未验证。以后用户明确要求更新时才核对同正式证书保数据覆盖；任何connected*AndroidTest、Debug/Probe上主设备、卸载/清数据仍禁止。最近线程验签安装证据为bc046c2ae60e，未重新读取主设备当前状态。
- 手机仍需原生安全入口一次保存现有Flex Token、对应Query ID与账户，并执行首次月报下载/本人完整核对，之后才可启用自动月报。不要把电脑验证伪造成手机成功Job或绕过首次确认；不要在聊天索要Token，不硬编码个人配置到APK。网页会话已退出，但此次已验证的Flex协议请求不依赖门户cookie。
- 官方个人实时账户API限制未改变；报表加行情仍是参考估值。其他账户、其他月份/极端事件不在此次真实数据证据覆盖内，不能称全部账户全历史已验。
- Google仍仅公开配置/OAuth准备及门禁已验，真实手机登录和完整恢复码业务加密同步未完。其他UI反馈和先前估值实现保留历史证据。
- 分支codex/v00-foundation，HEAD 53fa319892676a462533cde44be0b2b1c0b68fde；大量WIP未提交。无reset/clean/stash/推送/发布，不为此新建线程。

---

## 前批历史 — 手机盈透参考估值

当前用户决定：手机为主，按“已归档报表头寸＋最新公开报价”落地；不安装，直至用户再次要求。单主代理，保留全部无关WIP。本增量对应MC-12/V04、MC-13、MC-14.6—14.9，负责人为当前主代理。

## 已完成

- 盈透资产原入口接行情估值/报表原值，最新归档月份才能估值。原生来源只读增补上市交易所与描述，代码＋交易所＋币种匹配证券；旧来源兼容。精确计算市值、未实现盈亏和价格变动，报表现金/数量/成本不变；不猜汇率，缺报价/失效回退报表，所有估值明确为参考。不新增账本写者或下单通路。详细决策只在[盈透ADR](ADR_IBKR_MOBILE_READ_20261023.md)。
- Rust持仓/标准来源各4项通过；公开行情、报表DTO、估值金额/证券身份/时效契约通过；新估值浏览器及原报表读取/遮挡/重试/自动月报设置在413/814两宽通过；TS和Vite通过。均为隔离合成资料，不能算真实盈透下载。
- 正式ARM64 Release `7d6a6d5c8376`，SHA256 `7d6a6d5c83765cbbb5fce77cebbaf3758fc761a56b62aed585d35aa0618817ba`，固定证书 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`；非Debug/Probe。APK核对原生库与固定缓存同字节、新解析版本及当前前端 `index-DEnf29Aj.js` 均在包中。Windows符号链接失败由既有脚本校验后复制打包，最终构建exit0，不是忽略原生编译错误。产物 `南枫智投-Android-arm64-v8a-7d6a6d5c8376.apk`，收据 `.runtime/android-release-build.json` 和 `.runtime/ibkr-read/valuation-verification.json`。本轮未安装；手机仍为前批bc046c2ae60e。
- Google参考私有仓库Nanfengji-Android主线736e2b67，公开配置安全保存在用户级智投命名空间并进入正式包。用户确认后已在nanfeng-cloud创建智投正式Android OAuth客户端；现有Supabase Google及两个私有表未登录401门禁通过。未读取服务器secret，不改南枫记业务资料。真实手机系统Google登录未验；完整恢复码/业务加密同步尚未复刻完成，不能称南枫云全部打通。前一包fd5859仅为当时配置证据，已被当前包取代；该证据 `.runtime/nanfengji-cloud-reference/verification.json` 不算安装证明。

## 未完成、下一步与权限边界

- 用户曾完成盈透官方网页登录；随后活动Flex配置表单出现401、Angular模板加载失败，刷新后明确会话过期。没有成功创建Query、没有SendRequest、没有真实报表下载、没有保存Token；加载空态不证明没有现存Query。已有网络服务启用，勿盲目重建或轮换凭据。
- 下一条真实服务动作需有效官方登录会话：核对活动Flex Query和单账户月度字段（包含listingExchange）；Token/Query/准确账户只用App原生安全入口，首次成功下载＋核对官方月报前自动月报保持关闭。不在聊天、脚本参数、Git或外部日志放Token。个人纯手机实时账户API资格限制仍存在；参考估值不能替代真实持仓变动/现金余额。
- 用户明确“先不安装”，后续不自动部署、启动或验收OPPO，不跑任何connected*AndroidTest。完整手机Google登录和本版Native视觉尚未验证，不能拿浏览器结果替代。
- 当前分支codex/v00-foundation，HEAD 53fa319892676a462533cde44be0b2b1c0b68fde；大量既有WIP，无reset/clean/stash/提交/推送或发布。不要为交接创建新线程，除非用户要求。

---

## 前批历史 — 手机反馈补漏与盈透月报

用户最新明确要求“覆盖安装”。2026-10-23 已构建正式 ARM64 Release `bc046c2ae60ee38fdd4b466b8a12d83cbc880229977e6c13d77a8afcc0493e74` 并保数据覆盖此前 OPPO。安装前后实际 APK 均核对固定发行证书 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`，安装后字节与产物一致；User 0 首次安装时间 `2026-10-21 12:54:02`、ceDataInode `2040528` 保持。未卸载、清数据、读取业务资料或操作真实 Google/盈透账户。安装收据 `.runtime/phone-update-20261023/installation.json`；完整正式构建 exit 0。未执行本轮真机视觉验收。以后仍执行“改完不安装，除非再次要求”。下述前批未安装表述仅描述当批开发阶段。

## 本轮完成及证据

- 本轮反馈复核修复：券商/基金持仓及自选指标残留行尾箭头删除，名称按钮继续进入详情；移除外屏为箭头预留的52px空白，收紧持仓卡和指标行上下间距。补上此前遗漏的波动环境卡片、走势图周边及指数内部间隙压缩。
- 实际整页回归发现市场概览网络失败提示插在主分类与市场范围之间，制造55.5px空白；已移到指数下方并紧凑显示，保留失败信息。两宽分类标题对齐/间隙、搜索边距与波动卡几何通过；资产游客/已登录两宽共4例顶底栏一致、未登录白底通过。
- 自动月报增加下次检查/待执行/已归档/取消或错误停止/Token变化提示；读取已保存设置回填账户、Query和凭据引用，编辑连接字段撤销旧确认。提示依据最近读取的任务，原生调度仍受前批租约约束。报表价格与未实现盈亏列明确使用历史报表语义，不写成现价或累计盈亏。
- 本轮纯前端：TS、Vite、月报设置20项、月报时区/状态契约、报表两宽（含设置恢复和编辑撤销确认）、持仓/指标6个渲染视图通过；未重跑未变的原生构建。收据 `.runtime/ibkr-read/feedback-followup.json`。前批Android ARM64正式配置检查证据保持其原范围。
- Google配置复核：环境和App专属用户级Gradle配置均缺SUPABASE_URL、SUPABASE_PUBLISHABLE_KEY、GOOGLE_WEB_CLIENT_ID；Chrome可枚举但创建Google控制台页30秒超时，未修改线上设置。保留真实配置未完成状态。系统账号选择源码入口保留，Android正常登录没有手动邮箱密码表单。
- 手机盈透资产页接到原始 Flex 月报只读解析：净值、持仓数量/报表价格/市值/成本/未实现盈亏、现金。标明期末月份，缺值保持未知，多币种不无汇率求和；保留本地账本切换。公开读取不写解析缓存或正式金融账本。
- 自动月度下载已实现：原身份加密库保存配置、任务和时段；每月6—10日北京时间10:00/22:00检查上月。先完成同账户/Query/Token的成功解析下载，由用户确认首次对账后启用。已归档则停止；重启复用任务；未知Send、取消、确定鉴权错误不自动重发；切换Query再切回和Token轮换不能绕过未知任务。
- 调度依赖原生资产解锁租约；App进程关闭、锁屏或锁定时延后，下次解锁进入补检查。没有WorkManager常驻，也不承诺杀进程后准点执行。自动下载仅Flex XML；官方PDF仍手动归档。关闭/改配置使旧回调失效，不自动入账。
- 验证：现金解析1项、自动存储契约1项、只读原件契约1项通过；宿主公开入口205任务分页/身份/来源/冷重启/财务保持及自动启用门禁通过；月报设置20项、实际组件内外两宽413/814px、TS、Vite、Android命令注册检查通过；Android ARM64正式配置CheckOnly exit0。宿主第一次链接出现重复manifest，已对契约bin沿用既有manifest修复；一次未设夹具输出路径的执行失败，设置后最终通过。均使用隔离合成资料，非真实盈透验收。
- 收据：`.runtime/ibkr-read/verification.json`；具体日志/DTO同目录。设计与边界见[手机盈透ADR](ADR_IBKR_MOBILE_READ_20261023.md)。没有生成APK或安装。

## 明确未完成与所需信息

- 真实盈透连接/对账未验证。用户需在App安全入口配置有效Flex Token、Query ID和准确账户，并核对同月官方报表；不要索取聊天明文Token。配置/首次核对完成前，自动下载仍关闭。
- 不依赖电脑的个人账户实时账户API没有实现：官方OAuth2当前不开放个人账户，CP Gateway要求同机器认证和发请求。此前电脑桥方案已按用户手机优先决定取消，未创建桥服务。若为机构账户，需其实际官方OAuth注册资格再实施，不造假的手机直连入口。
- 公共行情按用户认可范围落地：搜索、股票/指数报价与走势、三地排行、A股行业、美债主源、Put/Call；VIX/VXN日收盘与部分延时报价保持实际口径。其他缺口不扩张、不擅自删除入口。
- 继续任何安装必须等用户明确要求。Google云端真实配置未完成，保留前批记录，不把此盈透增量算作全软件交付。

---

## 前批 — 2026-10-22 正式行情接口与自动刷新

当前用户要求：真实联网行情与按类型自动刷新。仍严格遵守“修改后不安装，除非再次明确要求”；本轮没有安装、设备操作、交易/持仓写入、云端配置、提交或发布。

## 本轮已实现
- 根因已确认：lib.rs 的 Android 普通正式配置漏注册 public_market_request，foundation-probe 注册了，所以此前 Debug 验证不能覆盖正式包的 Command not found。现补齐公开行情及同样遗漏的 monitoring_rules_action。四个生产/测试平台入口的接口检查先红后绿，ARM64 release CheckOnly 最终通过。
- 报价每5秒，分时每15秒，分钟K线每30秒，历史每5分钟；三地排行每30秒，A股行业每5分钟，VIX/VXN日收盘/美债/新增宏观统计每15分钟。报价与历史独立，图表失败仍显示独立报价；不制造曲线。支持超过50项报价分批、移除12条走势截断，公开请求最多3个并发，报价和搜索优先。
- 共用完成后排程，禁止重叠请求；页面不活动、后台、断网停止新增轮询，恢复可见/联网立即检查；失败退避并保留旧数据。修正来源目录写死“暂无来源”；首页与市场失败有可重试状态，不再静默全空。所有时间保留来源时间，获取时间不冒充报价时间。
- 新增 Cboe 日度 Put/Call 公开统计，逐项核对公布日期和看跌/看涨成交量计算关系，JSON-only读取Next数据，不执行远端脚本。信用利差接了 FRED/ICE BofA US HY OAS 的日度读取/解析/UI，但目前原生客户端仍连接失败，不能称已打通。

## 实际验证及剩余问题
- 真实宿主 Rust 公共HTTP目录：27项中25项成功；包括4种搜索、15个股票/指数的批报价、12组分时/历史、VIX/VXN日收盘、三地排行/A股行业、美债主来源、Put/Call。FRED美债备用与信用利差失败。原始收据 .runtime/public-market-live/transport.json；生产解析 parsed.json。同源Curl能返回，reqwest/OkHttp出现断连、HTTP2 INTERNAL_ERROR或超时。请求头兼容处理已加入，但未解决完整原生链路；不能将Curl成功、诊断测试exit0或夹具页面绿灯计作这两项已连通。
- TypeScript、Vite构建、报价/腾讯/Cboe/排行/时段/宏观解析合同、轮询契约、刷新两宽、排行两宽、宏观两宽回归通过。浏览器为实际组件+真实源捕获重放，不是手机联网验收。无额外导图。
- Android ARM64 Rust正式配置 CheckOnly通过；Kotlin源码 compileArm64DebugKotlin通过。单独尝试Kotlin Release任务被发行签名未加载门禁拒绝；没有绕过/使用测试签名，也未生成本轮APK。编译别名已核对并回收。保留既有固定D盘缓存。
- 全市场严格实时尚未实现。公开报价可能延迟，VIX/VXN当前为日收盘；MOVE、美元指数、市场宽度、港美行业、公募基金NAV与完整财报/EPS仍有来源/实现缺口，不把此批称“全部真实数据打通”。已异步询问用户已有哪家行情API权限及订阅市场；还未收到答复，未索取明文密钥或购买订阅。
- 下一步仅在当前授权内推进：取得实际可用/有权限的数据源，解决FRED原生客户端失败，再补上述缺口；不自动安装，不将其他指标替代原指标，不修改代理软件配置。

## 前批资产与 Google 状态（保留）


本轮资产解锁已改为后台保留10分钟（含600000ms边界）；前台持续使用不按时长重复验证；锁屏、进程销毁立即撤销。19项AssetAccessSession契约通过，另6项文件候选契约通过。没有安装或覆盖App。

Google登录源码已接入：Android Credential Manager选择系统账号→带随机nonce的Google ID token→Supabase token交换及/user服务端验证→原身份隔离SQLCipher资料库；只将不透明本机引用交给Rust，访问/刷新凭据留在Android Keystore加密的noBackupFilesDir；前端没有token或手动邮箱密码。账号页使用已验证的原生google_account标志，取消或身份不匹配不切换原账号，退出保留资料。

**尚未真实打通：** Chrome控制台已打开，但操作连续超时/调试连接不可用；尚未配置智投专属Google Android OAuth客户端与南枫云Supabase公开参数，未登录真实Google账号。当前构建配置为空时明确返回GOOGLE_NOT_CONFIGURED，不能声称真实云端登录/同步已通过。没有安装、发布、线上设置修改或真实金融资料上传。用户已被异步提示恢复Chrome连接，尚未回复。

源码验证：TypeScript与Android登录入口交互通过；Google身份隔离/取消2项Rust宿主契约通过；Gradle :app:compileArm64DebugKotlin通过。此前Android Rust目标CheckOnly被缓存Permission denied阻断；本轮同固定缓存的ARM64正式配置CheckOnly已通过，旧阻断不再代表当前编译状态。Java在本机短TEMP路径的UnixDomainSocket异常，编译时仅给本次进程指定-Djdk.net.unixdomain.tmpdir=D:/CodexBuildCache/nanfeng-zhitou-target/tmp，未改全局环境或代理。

参考与决定见[Google账号ADR](ADR_GOOGLE_ACCOUNT_20261022.md)。验证日志在.runtime/ui-implementation-20261014/google-*.log；资产契约在.runtime/asset-access-qa/receipt.json。依赖新增Credential Manager 1.5.0与googleid 1.1.1；Google SDK许可及完整发行门禁尚未作为发布验收通过。保留所有WIP，无commit/push/reset/clean。下一步在Chrome连接恢复后完成云端配置、验证真实身份服务；用户明确不安装，不能自动安装或覆盖。

---

## 前批UI源码收尾


用户最新明确要求：今后改完直接结束；只有用户明确要求时才安装或覆盖。不得自动继续安装、真机验收、打包发布或旧业务开发。

当前源码：共用主顶栏48px，上下留白2px；各主入口上下间距按保留20%空白收紧，主分类按钮22px，市场/自选/研究首排标签同高；资产解锁及未登录入口白底，共用顶栏/底栏稳定；搜索页有小幅左右留白、44px输入框和同行取消键，历史区间距同步压缩。图标在此前1.25倍基础再乘1.20，总主体1.50倍，原始PNG/前景位图/橙色背景保留。

当前源码验证：CompactSearchLayout.browser.mjs内外两宽通过；AssetShellConsistency.browser.mjs两宽×访客/已登录4例通过。80%密度改动的隔离Debug已在用户最新“不安装”指令前安装，之后没有再安装。尚未把这一最终密度源码构建为正式包，不称已更新到手机。

在新“不安装”要求之前，OPPO已同正式证书保数据覆盖至45620b5873f6，含图标20%及第一轮间距修复；该手机包不包含随后80%间距收紧。首次安装时间及主用户数据目录inode保持；不声称完全审计私人内容。最新正式收据.runtime/android-release-build.json，phone-compact-layout-update-20261022.json。禁止卸载/清数据/Debug真机/connected*AndroidTest。

本轮收据：.runtime/ui-implementation-20261014/vertical-density-source-closure-20261022.json；compact-search-browser-20261022.json；asset-shell-consistency-browser-20261022.json；icon-enlargement-20261022.json。旧交接原字节保存在.runtime/ui-implementation-20261014/handoff-before-vertical-density-20261022.md。

保留所有WIP，无commit/push/reset/clean。下一步只响应用户新要求，不自动续旧宏观/财报/全面验收任务。
