> 当前接续：Find N5首页及市场逐页校准已后台更新df7b3ef5… Debug；事实与下一页自选见PROJECT_STATUS首段及.runtime/ui-implementation-20261014/LAYOUT_PROGRESS_HANDOFF.md。下方旧包/旧下一步均为历史，不恢复旧比例或废弃入口；完整目标未完成。

> 当前按PROJECT_STATUS首项接续：资产持仓外屏卡片统一44px名称/详情入口，箭头位于名称行右侧，基金管理平台同筛选44px；原持仓/更多24个浏览器场景通过。最终Debug包1d8a0cc532605d52…已更新后台AVD，两屏各26步空态外壳及更多三分析返回通过，未解锁/注入私人资产。正值卡片仅隔离浏览器；asset-holding-touch-verification.json。下一项按13确认稿/未出图映射补真正缺失整页与入口；完整目标未完成。






# 最新确认UI实际落地交接 — 2026-10-14

## 当前优先 — 2026-10-16，共用布局与切换稳定

当前源码、专项验证、Native和剩余缺口仅以PROJECT_STATUS首项为准，布局分类/共用组件/切换规则统一见UI_LAYOUT_MODULES.md。下方历史收据只证明各自当时范围，不覆盖当前状态；未将当前源码部署Native，也未完成全软件全状态视觉验收。

- **当前：研究选择/编辑表单已在内外屏验收（2026-10-16）：** WorkspaceFormActions/workspace-form-layout统一范围、待读取、原文/证据草稿操作组，原回调/恢复/校验/唯一写者保持。内屏36px按钮/折叠/勾选标签与38px字段，外屏44px及组内等宽/10px间距；折叠外屏过小与草稿按钮相贴均已由实际检查发现并修复。ResearchReader反馈放页签后内容区，实际aria-busy沿原busy/switching，读取失败保留view。TS、28项交互、三尺寸33项浏览器检查通过，含选择已有研究和三表单、延迟/失败/重试、页签稳定/触控/编辑返回。当前cb3bd79a… Debug已后台保数据更新（87owner即时前后同/首次安装时间保持）；最终内70990/外46653 exit0，范围及原文9/证据12/候选16控件、组间距/外屏等宽、展开/关闭/阅读返回位置焦点/返回索引、原3草稿2自选通过。收据native-research-form-final-inner/outer-receipt.json及4张独立native-research-form-{scope,original}-{inner,outer}.png；原文内/外分别查看，未获用户最终视觉确认。76个受保护owner文件更新后逐项未变，research-form-final-owner-check.json；无新业务事实写入。外屏两次旧轮因系统锁屏遮层截获未计通过；helper现核trust、policy遮层及App焦点，正常QA认证一次，未改凭据。恢复内屏时一秒状态核验过早报错，随后权威状态已确认deviceLocked=0/showing=false/App焦点；helper改有界只读等待，不重复提交。App后台内屏研究索引，宿主未置前。完整goal active；下一主线资产分析共用标题/分类/时间范围/返回，不把浏览器异常夹具当Native真实异常或全软件完成。

- **当前：研究阅读/编辑共用模块已在内外屏验收（2026-10-16）：** ResearchReader六章节复用WorkspaceSectionTabs，禁用/选中仍由原view决定；内屏一排，外屏三列两行/44px。实际截图发现旧workspace-product.css浅橙底/1px橙边覆盖，新增表面断言先红后绿并删除冲突规则；最终内外选中均中性灰底/无边框。ResearchPanel保存同storage/entity/thesis/branch的阅读偏移和焦点，阅读→编辑定位标题，返回恢复原处，跨范围不恢复旧位置，不改事实/草稿/唯一写者。TS、14项研究阅读/普通链/草稿交互、三尺寸21项浏览器检查通过。当前3daaf965… Debug包已后台保数据更新（86owner即时前后同/firstInstallTime保持）；Native内12701/外97193均exit0：六章节同坐标、表面/无溢出、真实阅读→编辑→返回位置与焦点、返回索引及原3草稿2自选保持。终态收据native-research-reading-final-inner/outer-receipt.json；独立native-research-reading-shared-{original,candidate}-{inner,outer}.png，原文内外已分别查看。76个受保护owner文件修复后逐项未变，research-reading-final-owner-check.json；无新业务事实写入。初次验收动作Windows编码已修ASCII JSON，不属于产品失败。未获用户最终视觉确认，其他类别全部状态/金融正式来源与完整功能仍欠，完整goal active。

- **当前：设置/个人/提醒/任务共用布局已在内外屏验收（2026-10-16）：** WorkspacePageHeading统一返回标题（内屏105px/24px字，外屏72px/20px字），清旧字号覆盖/额外返回行；二级页按确认稿隐藏品牌栏和底部主导航，稳定滚动条占位。secondaryTrail仅当前owner保存来源页、设置分组和阅读位置；两种入口进入提醒/任务均精确返回。普通提醒与任务分开展示、任务草稿恢复到tasks、未知结果和唯一写者门禁保留。22项交互、TS、浏览器18项/两屏通过；当前243199a3… Debug APK已后台保数据更新，84owner即时前后同、首次安装时间保持。Native内外屏各6页标题/无溢出、两个来源返回、真实watch_view读回/无裸JSON及双重边框/原3草稿2自选通过；收据native-secondary-read-pure-inner/outer-receipt.json，12张逐页独立PNG。已分别查看设置内屏、任务外屏。未获用户最终视觉确认，通知权限API与全软件全状态/完整功能仍有缺口。

- **本轮读取副作用已修复并如实审计：** 新增读纯度回归先红后绿；WatchView使用SQLite只读枚举/打开，未初始化任务返回真空态，残缺表报错，版本头只在实际升级时写。旧包验收曾改变两份研究库字节：SYN仅头计数，LINK为空领域结构初始化；所有业务行与固定SHA ae4cd0b6…的C07包一致，原市场库保持，没有恢复覆盖资料。secondary-read-migration-audit.json明确旧字节并非完全不变；更新器仅接受审计两条精确新SHA，其他保护不变。修复后本次内外屏读取的研究库及其他受保护owner文件字节保持，最终收据secondary-read-pure-final-owner-check.json；存储读纯度1项与watch合同5项通过。历史原字节收据保留，不能把这次字节变化说成业务记录被删除或整个历史完全未变。

以下证券/列表/外壳为前序增量，最新安装包和读取审计以上述及PROJECT_STATUS为准。

当前证券类接续：SecurityPageLayout/FinancialTabs共用WorkspaceSectionTabs，SecuritySourceSection复用原归档与范围检查，定位/返回阅读位置及键盘焦点已接原流程。内屏盈利摘要恢复一排四项、外屏两列；来源双列/单列及中性灰按钮，原事实保持。当前1c330cd1… Debug已后台保数据更新（87owner前后同/首次安装时间保持），最终内外四财务页签布局/盈利来源打开返回/返回自选通过；前一同模块现金来源也已验证。SecurityOverview3项、TS与浏览器10次检查通过，独立Native图与native-security-shared-final-inner/outer-receipt.json。实际正式数据源与财务报表/指标功能仍欠，不造行情，不把来源映射当确认稿或全软件完成；最新事实见PROJECT_STATUS。以下为前序列表/外壳增量。

按用户四页签截图要求统一全界面共用模块，[布局模块](UI_LAYOUT_MODULES_20261016.md)负责分类。公共chrome路由白名单/估值横排标题已移除，研究同级互切顶部一致。三列表进一步复用WorkspaceListLayout工具条/搜索/空态与表头尺寸；外屏选择框/动作区满宽及按钮等分。实际Native发现并修复日志编辑返回上移64px，改保存恢复列表阅读偏移；共用查询焦点环沿灰底轮廓。当前f8b70a37… Debug包已后台保数据更新，85owner即时前后同、首次安装时间保持；最终内外屏三列表布局、切换及日志编辑返回通过，6张独立PNG及native-shared-list-final-inner/outer-receipt.json保留。TS/浏览器三列表交互、短屏返回及公共几何通过；相邻JournalDraftLifecycle过、OrdinaryOpportunityEntry旧入口夹具仍失败，不称整体全绿。原三草稿/两自选及研究/观察/规则库保持，当前内屏研究，宿主未置前。其他类别状态/功能及最终视觉确认仍缺，继续按分类推进，动态事实以PROJECT_STATUS顶端为准。

备份v3源码WIP保留；12备份单元/7规则存储通过，新增52版本单测未跑，v3未Native导出恢复，不抢当前布局优先级。

## 全界面统一要求 — 2026-10-15 用户最新纠偏

界面标签、状态、空态及操作说明统一简体中文；证券代码、品牌、文件格式等必要原名保留。内部标识、校验值、原始来源定位和技术回执默认收进详情；真实来源、失败原因和未知状态须明确。原始资料及本人已保存文字不得为中文化擅自改写，也不得用验收英文记录冒充产品中文设计交付。所有页面均按确认稿排版，减少重复标题、大段说明和过大留白；内外屏逐页独立检查，灰底、点击反馈、焦点和阴影同轮廓。此次要求适用于首页、市场、自选、研究、资产、设置及所有下钻页，不仅用户截图的三个页面。

## 当前接续 — 2026-10-16，C04规则配置实际闭环

C04未出图映射已接入真实规则版本读写，来源/规则两模块，按指标分组编辑，内屏等距双列、外屏纵排；实际隔离Native保存一次/重开/只读恢复缺失状态/返回当前均检查。当前7e386ff2…包与具体证据见PROJECT_STATUS，布局仍待用户最终视觉确认。指标源/计算与运行尚未接通，新规则库普通备份仍待补齐；不把配置保存当监测已运行。以下为前序观察/原文关联接续。

## 当前接续 — 2026-10-15，普通观察/原文持久关联闭环

当前事实以[PROJECT_STATUS](PROJECT_STATUS.md)最上方四项为准。普通观察与原文关联已用完整证券声明、scope及领域指纹接原服务，v1只读兼容/明确写入才事务升级v2，不改旧事实。普通原文主表单与可选导入区重排，来源/UTC/正文可实际填写；关联卡随当前公司显示，不要求新建空研究。实际隔离AVD完成合成公司原文核对保存→明确关联→重启→观察摘要及原文/关联读回，内外屏分开检查、外屏按钮返回同观察通过；旧研究库/观察/修订、3旧草稿与1旧自选均保留。当前c23ba2a5… Debug包，详情仍未出图映射首轮，非整套视觉最终确认。

接续普通备份/恢复纳入观察与关联，复用既有C07页面及唯一备份写者；生产日历/其他界面完整功能和视觉验收仍缺。外屏系统Back旧问题仍待补，本轮只证明实际返回按钮；不把此闭环算全软件完成。禁止置前/抢屏/connected测试，继续后台ADB+WebView只读检查。具体Native收据、哈希审计及下一命令见.runtime/ui-implementation-20261014/LAYOUT_PROGRESS_HANDOFF.md；以下旧“下一步”均为前序。

## 最新接续 — 2026-10-15，研究详情首轮映射与阅读上机

研究详情首轮映射已接真实普通研究：ResearchDetailScope/research-detail.css替代普通ResearchPanel旧侧栏，选择公司/研究、筛选/分支与版本头复用原处理器；Reader六章节与原编辑表单保留，切换/返回不卸载草稿。普通resume从原ordinaryDraftClient.list提供refs，不拿私有草稿目录。生产普通编辑区ResearchFactReview代替JSON，显示本人原文/证据/候选；证据指纹不同不冒充同一冻结来源；合成按钮仅DEV，不改同一raw/权限确认/markPending/精确读回/发布规则。重复h1、旧边框和绿色已上机修正。OrdinaryResearch3、草稿9、移交及Reader/FactReview交互、TS/Android构建通过；草稿测试走真实可见入口，不再误点隐藏目录同名按钮。当前隔离包fbf16a14…，76owner即时更新前后同、firstInstallTime保留，Debug非正式；实际Android输入完成内外屏读取/版本弹层/原文证据/编辑/返回，单页独立截图与native-research-detail-final-inner/outer-receipt.json保留。内双列/外单列、无横溢出，JSON/合成入口0、访客true；67个受保护文件在行为后哈希不变、无新业务文件（research-detail-post-flow-owner-check.json）。未Native保存/发布新事实，待保存内容准备/确认、研究详情其余字段/AI/持久关联与全产品回归未全验。此为未出图映射首轮，不称用户最终确认或整套完成。M03普通观察与公司研究移交原证据仍适用；关联证券声明、原文持久关联、普通备份恢复适配和生产日历仍缺，普通市场目录尚未纳入普通备份。下一项优先走新普通编辑器的真实准备/保存/重读，再接带证券scope/原文指纹的持久关联，避免回到JSON或假保存。


最新操作限制：用户允许后台控制，但禁止宿主窗口置前或抢焦点。仅后台ADB/CDP，当前模拟器宿主最小化，禁止activate/GUI置前与遮挡桌面截图；下文历史窗口激活建议不再适用。以下为历史经过。

用户最新要求优先更新模拟器、实际看效果，暂停新增映射页。当前源码Debug已构建并保数据更新emulator-5580，包4c6cb6c4…，74个owner文件安装前后哈希相同、firstInstallTime保留，非正式签名交付。新布局现已进入实际App。框架device_state覆盖导致外屏画面压缩在内屏窗口的问题已撤销覆盖，改为emu fold/unfold并直接查看宿主窗口确认比例；后续禁止只凭CDP截图称模拟器窗口通过。正常系统锁由现有隔离夹具正常解锁，未修改凭据。详见PROJECT_STATUS顶部和layout-pages-20261015-update.json/native-layout-main-pages.json。首页/市场/自选/研究内外屏实际触摸导航与无横溢出已检查，研究底部滑动可露出；其他页Native及完整功能未验收。市场非波动页实际仍有旧占位容器，下一项先处理实机暴露的布局缺口。用户操作窗口时暂停自动输入。下文旧“未更新AVD/下一页备份”等为历史。

当前布局进度：指标监测首轮C04映射布局已落实：MonitoringSettingsView/monitoring-confirmed.css分公司指标、市场指标、监测提醒规则三块，明确盈利预期修正/每股自由现金流质量/VIX/VXN四项，修正旧占位文字将估值混作第四指标的问题。公司入口明确选择公司并沿原自选，VIX/VXN沿原市场，规则沿原普通任务，不新增账号门禁、不造证券/阈值/时点/测试成功或启用状态。来源、阈值版本/更新/测试没有读取来源时保持待核对；阈值编辑与开关及同指标来源接线仍缺，不能称C04完整。DEV /design/monitoring.html仅无来源状态，独立monitoring-inner-layout.png/monitoring-outer-layout.png已分别查看；内屏区块y105/h253、y382/h253、y659/h235，外屏纵排元数据和说明，底部任务入口771<915可达，无横溢出/浏览器错误，TS通过。未Native/跨页返回验收或更新AVD，未获用户最终确认，未操作真实数据/凭据/设备。下一页数据与备份C07映射，复用原普通/配置/私人资料备份对象和边界，不重复存储。其余设置/市场/证券财务/资产业务映射和整体功能闭环仍未完成。 前序逐页布局与未完成项见PROJECT_STATUS；下文各旧“下一页”属于历史接续点。

当前最新：盈利预期首轮布局已重建，`EarningsExpectationsView.tsx`/`earnings-confirmed.css`、共用`SecurityFinancialTabs.tsx`接入原`SecurityOverview`。EPS/收入与年度、四列变化摘要、阶梯图、时点/单位和来源入口按确认稿落结构；原资料范围读回及JSX仍保留，跨子页共用来源区。生产缺实际年度/数据时保持未知；`/design/earnings.html`仅DEV例数，不作为服务/原生证据。独立内外屏`earnings-inner-layout.png`/`earnings-outer-layout.png`已分别查看，无横溢出、外屏底部可达、TS通过，未功能联调/更新AVD/获用户最终确认。下一页每股现金质量；下文“下一张盈利预期”已完成这一轮布局，实际数据接线及提醒回调等缺口仍保留。

当前最新：个股概览首轮布局已重建，`SecurityPageLayout.tsx`共享证券标题/六主页签、`StockOverviewView.tsx`负责图表/三指标/两入口、`security-confirmed.css`独立排布。原`SecurityOverview`的声明范围/读回判断和资料JSX保持，原来源记录从资料入口展开，金融源不外迁。`/design/stock.html`/`stock-series.ts`仅DEV示例，生产没有报价/曲线时保持未知。独立内外屏`stock-inner-layout.png`/`stock-outer-layout.png`已分别查看，主面板对齐34/99/1238/953、外屏底部可达、无横溢出、TS通过；未功能联调、未更新AVD、未获用户最终确认。下一张盈利预期，再每股现金质量，替代下文“下一页个股概览”。

当前最新：自选页已重建第一轮布局，`WatchlistPageView.tsx`/`watchlist-confirmed.css`接入原`OrdinaryWatchlist`，保留原添加表单、草稿/namespace/完整证券声明/详情读写流程。两层分类及列表按确认图重做，真实缺行情保持未知；DEV`/design/watchlist.html`和`watchlist-series.ts`只用确认稿示例。独立内/外屏`watchlist-inner-layout.png`/`watchlist-outer-layout.png`已分别查看，内屏主面板对齐34/99/1238/953，外屏无横溢出且底部笔记可达，TS通过。排序/笔记/后三指标真实功能尚待功能阶段；未更新AVD、未获用户最终确认。下一页个股概览，再盈利预期、现金质量；下文“下一页自选”已过时。

当前最新增量：市场页也已按`market-native-v1`重建，`MarketPageView.tsx`/`market-confirmed.css`接入原`MarketWorkspace`；五页签、双报价卡片、独立图例/期间/收盘盘中、双线图与底部统计/入口均为新结构。共享`confirmed-chrome.css`扩展市场；`design/market.html`和`market-series.ts`仅DEV展示确认稿示例，生产缺行情保持未知，不导入曲线。独立内外屏`market-inner-layout.png`/`market-outer-layout.png`已单独查看，无横溢出/底部遮挡，TS通过。规则回调/行情与来源真实读取留功能阶段，未更新模拟器。接续下一页自选；下文早于此处的“下一页市场”已由本增量取代，其他未完成项保留。

最新增量：首页也已按确认稿重建为五区双列，新增 `HomePageView.tsx` / `home-confirmed.css`，原 `MobileHome` 仅适配原来源及回调；共享确认页头/底栏为 `confirmed-chrome.css`。独立DEV预览 `/design/home.html`、独立内外屏截图 `home-inner-layout.png` / `home-outer-layout.png`；TS、无横溢出、外屏底部可达及研究几何检查通过。两页均只是第一轮布局，功能未联调，新布局未更新AVD；用户未作最终确认。接续先做市场页，继续逐张分开预览，不恢复点击排查或功能先行。

用户已否定此前全部实际UI匹配程度。最新明确指令：先完成确认稿布局，再打通功能；停止点击失效排查；各页分开预览、逐张匹配，不再发联系表/多图拼图。只有资产允许账号限制，首页/市场/自选/研究及其入口免登录。保留WIP、原账本与业务资料；原专项测试不算视觉通过。

当前先做研究页：`ResearchPageLayout.tsx`为新的单白色主容器，`ResearchIndexView.tsx`为索引/最近记录，`research-confirmed.css`独立负责布局；`InvestmentWorkspace`研究路由和`OrdinaryResearch embedded`已接入，原读取及草稿组件继续复用。新索引布局不再嵌旧ledger-shell；`ResearchCompanyDirectory`仍为真实资料读取者。DEV布局预览 `/design/research.html` 使用确认稿示例，生产入口不导入示例；不得把预览截图当Native或功能验收。

恢复入口：先读[项目状态](PROJECT_STATUS.md)最新四项；当前HEAD53fa319、Vite会话55916端口1420，新研究内/外屏预览分别在 `.runtime/ui-implementation-20261014/research-inner-layout.png` / `research-outer-layout.png`。不要再生成拼图。研究页1306×1205的主面板已核99/34/1238/953几何、外屏已独立查看，无横溢出，TS通过；重构后功能联调尚未做，也未称用户已确认。

模拟器仍是前序Debug包c8126d0c…（`confirmed-layout-public-update.json`），**不是新研究布局**。本次布局阶段不要反复构建/更新包。原AVD当前由 `.runtime/android-identity-qa/m0-owned-avd-ui20261014visual.py` 持有原始句柄，会话24721/QEMU42812，收据同stem.json；原userdata、无快照，虚拟AC接通，关机前恢复原AC关闭并按原句柄规则正常关闭。旧guardian59540相关不是当前句柄。点击失效未定位，用户要求先停止；UI helper中曾发送touchStart，已增加finally touchCancel清理；实际触摸与CDP程序点击不可混作通过。

跨软件选中/点击高亮跟随灰底实际轮廓的记忆说明已写入 `~/.codex/memories/extensions/ad_hoc/notes/2026-10-14-control-feedback-outline.md`，状态待应用，生成记忆未直接改。前序全局样式/权限修复仍保留；不可覆盖其他未提交改动。完整缺口仍见PROJECT_STATUS Gaps，基金收益/真实指标来源与全套回归未完成。

## 前序接线进展（2026-10-14，非视觉通过）

已恢复源码开发，当前事实及验证见 [PROJECT_STATUS](PROJECT_STATUS.md) 顶部。个人中心/七入口/研究一级估值、设置与安全、研究公司基金索引、个股三指标及资产三来源已落源码；券商两模块接本人选定的原账本账户，基金市值接原统计范围及估值，原交易/结算/对账/暴露保留。基金三类收益及指标真实来源仍欠接线，未称全部完成。隔离模拟器锁屏已自行处理，当前App已保数据更新并做内外屏对照；私人资产Native验收仍欠层。内部旧路由ID仅兼容原账本，禁止恢复组合。接续按状态Next继续，不把旧“无安装/未进App”当当前事实。

以下原交接的“本轮只交接”“下一轮恢复”为交接当时阶段；用户当前已明确授权源码开发，安全和数据边界继续适用。

## 目标与授权阶段

用户最新要求：把最新所有确认图片作为开发参考实际落地，未出图界面按讨论形成的开发设计文档同步落地；本轮先办理交接并提供提示词。本轮只更新交接/方案，不改产品代码或运行构建。下一轮收到继续开发提示词后进入源码实现，旧仅预览暂停规则不再阻止已明确授权的源码工作。

不自动授权安装/启动用户软件、操作设备、真实账户/金融数据/凭据、外部发布、提交/推送或覆盖WIP。禁止任何connected*AndroidTest；保留普通页可用及私人金融原生读取门禁。运行本地针对性验证，完整构建按交付阶段和既有缓存规则执行，不能用图片或单测宣称Native/真实数据/交付通过。

## 接手读取顺序与当前事实

1. 当前项目AGENTS及父级规则；本交接优先解释较早暂停/原11入口/旧蓝字等历史表达。
2. [当前状态](PROJECT_STATUS.md)、[确认设计基线](UI_APPROVED_IMPLEMENTATION_BASELINE_20261014.md)、[当前资产设计](UI_ASSETS_CURRENT_APPROVED_20261014.md)。
3. [总控](MASTER_CONTROL_PLAN.md)的MC-19最新裁决与当前增量相关对象；安全/平台/AI/执行沿MC-14/16/17/18及MC-00/12/13。正文很大，先定位再读取，不全文加载。
4. 实际确认图片及冻结清单；未设计页再按对象读取总控/Bible，不能按旧图自造新业务。

本轮现场HEAD短SHA为53fa319，工作树2226条路径、已跟踪差异230文件（统计可能随并行现场变化，接手须再核对）；有大量产品源码WIP。未审计所有改动归属或测试状态，不据此宣称当前源码可编译。禁止reset/clean、全量格式化、回滚/覆盖用户改动及旧任务盲目续跑。应用UI目录为apps/desktop-mobile/src，存在styles.css、ResearchPanel.tsx、ValuationPanel.tsx、TerminalPanel.tsx、FundPanel.tsx、FundHoldingsPanel.tsx、FundOrderPanel.tsx、FundSettlementPanel.tsx、FundOverlapPanel.tsx、PortfolioReturnsPanel.tsx等；这里只核对存在，非调用链完成证据。

## 十三张明确确认图

文件均在docs/design-previews/20261014/，每页PNG和同名SVG。五份approved-*-manifest.json合计26文件已核对哈希一致；实际以清单和本表为准。

| 页面 | 唯一确认文件名（去掉后缀） |
|---|---|
| 自选 | watchlist-gray-capsule-native-v1 |
| 个股概览 | B03-stock-overview-native-v1 |
| 盈利预期 | B03-earnings-expectations-native-v1 |
| 每股现金质量 | B03-cash-quality-native-v1 |
| 首页 | home-native-v1 |
| 市场·波动环境 | market-native-v1 |
| 研究·公司索引 | research-native-v1 |
| 资产·盈透 | assets-ibkr-native-v4 |
| 资产·基金 | assets-fund-integrated-native-v6 |
| 个人中心 | personal-center-native-v1 |
| 全部功能原确认布局 | all-functions-native-v2，组合入口已被后续明确决定删除 |
| 设置总览 | settings-overview-native-v2 |
| 账号与安全 | account-security-native-v2 |

超过三张先制作联系表，再只对疑点读1–2原图，不机械全量图像加载。SVG是辅助几何，不替代实际PNG视觉核对；正式品牌Logo需适当资产验证。图片金融数据/日期/研究记录属于虚构示意或遮挡，不可固化成生产数据。

## 后续明确裁决覆盖图片旧入口

- 五底部主入口首页/市场/自选/研究/资产不增减。头像直接进入全新个人中心，不弹旧菜单；二级返回恢复来源页面状态。
- 全部功能删除组合主入口。最新all-functions-native-v3是这一明确删除的修订预览，尚未另行冻结，但删除决定已确定。其他原功能保留，不因为删入口删账本能力。
- 不在更多里放组合，不建独立组合总览。收益分析、配置分析、风险分析三个功能直接收进资产→更多，复用已有资产分析/统一账本；不重造重复汇总、账户或同名一级入口。portfolio-overview-native-v1已作废，禁止实现。
- 基金中心并入资产→基金。原全部功能基金中心快捷项只跳同一资产基金页，不保留重复独立页面。基金确认/估算市值、原三类收益、八条参考基金/渠道、交易确认、对账、底层暴露、平台筛选/管理、导入记录、记录交易全保留；来源与口径进入更多。详情承接份额/成本/净值/日期/可信度/QDII时滞等，不因截图列宽删业务字段。
- 盈透/东方财富/基金统一两模块：资产汇总与操作、持仓与业务，中间灰色留白。主操作大图标在上、黑色小字在下，中性灰普通圆角矩形；按钮内容宽适配，内屏中心等距分布，更多最后。图标/标签/行中心对齐；名称与代码/渠道紧靠成组，在行内垂直居中。来源业务/币种/列仍各自不同。
- 估值主入口直接是研究顶部一级页签，与公司研究/机会观察/日志与会议并列，一步进入，不要求先到全部功能/更多/公司详情。valuation-native-v2是最新结构候选，并非已最终确认图片；用户已确定入口和功能范围。开发按明确要求及已确认共用视觉落地，不把候选标成通过稿，也不因未冻结而不断重画/暂停所有源码工作。
- 设置不恢复重复应用管理整组；后台任务/功能审阅/关于保留个人中心直达。通知设置只负责权限和提醒偏好。账号与安全不恢复头像/未登录/登录按钮身份卡，登录入口沿个人中心。

## 未出图界面的实施映射

| 范围 | 按需事实源与实现要求 |
|---|---|
| 东方财富、投资终端、持仓/交易/对账、现金/负债/定存 | MC-19 A/D及相关账户范围；继承新资产结构，不建第二账本；来源/估算/确认/资金边界诚实 |
| 资产更多的收益/配置/风险 | 原收益引擎/跨账户投影；期间、FX、现金流及账户集合绑定，内部转账不当收益；缺数据不造TWR/XIRR/比例/重叠 |
| 研究/资料/日志与会议、机会观察 | MC-19 R/N/S及原证据、正式判断、版本、复盘对象；普通研究与私人引用权限分开；机会条件不自动下单 |
| 估值模型/输入/敏感性/版本 | [估值记录](UI_VALUATION_REVIEW_20261014.md)、MC-19及PE/FCF/DCF原规格；草稿/AI候选/人工确认/归档，来源和假设可追溯，模型不适用或缺输入不输出完整假结果 |
| 外观与行情、数据与同步、指标监测、AI与隐私、通知、备份恢复 | [设置接续](UI_AVATAR_SETTINGS_PREVIEW_PLAN_20261014.md)的C01–07；按同一设置对象和原模型/权限/来源/任务规则，不另建竞争链 |
| 功能审阅、关于与诊断、后台任务、提醒中心 | C08/C09/N01/N02；从个人中心或已有入口进入，关于链接可点击、诊断脱敏，后台真实阶段/失败明确 |
| 未出图详情、空状态、错误、确认/菜单 | 原领域规格和共用组件；保留真实状态、原功能和流程，不增加无价值解释/开发文字或常驻按键；弹层按南枫记popup规范 |

使用design-neutral-gray-capsule-controls及design-apps-with-nanfengji-ui；用户指定上下操作的普通圆角覆盖该范围胶囊默认，页签/筛选/底导航仍按确认胶囊。普通文字近黑/辅助中性灰，禁止蓝字；普通功能图标独立配色，底导航未选图标与字黑灰，选中橙前景/灰底完整包住图标及字，阴影自然外扩。外屏合理重排/换行/滚动，保持触控目标、字体缩放和功能，不同比缩小整画面。

## 建议第一增量与验收

先核对WIP和当前UI路由/共用样式，复用已有组件；第一增量完成共用控件/底导航/密度与全部功能去重、研究估值直达的真实点击闭环。随后逐页首页、自选、研究、资产来源、个股与设置；按已确认图片和功能映射落实到原业务链，不只贴图、换皮或做假可点击按钮。

每个增量运行最小充分本地行为验证，检查入口返回/功能字段、缺值/错误/加载及内外屏，实际检查渲染结果后交付。前端交互测试Node子进程先2048MB堆且不多组并发；发生超时/内存失败先定位，不反复重跑或抬堆掩盖。Rust使用scripts/cargo.ps1与既有固定缓存，禁止根目录裸cargo生成第二target。完整构建/Native/设备/真实服务/签名发布分层报告；未经当前授权不安装或碰主设备。逐增量同步PROJECT_STATUS与本交接，不用巨量历史上下文替代现场。

下一条安全动作：限定读取apps/desktop-mobile/src的主UI入口与对应路由/样式，以及最相关现有行为检查；先计数/定位，禁止全文扫描1MB旧交接或整个Bible。无需先重出已确认图片、另开空白项目或继续旧Native后台任务。
