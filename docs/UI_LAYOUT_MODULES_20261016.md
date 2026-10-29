# 全界面布局模块与切换合同

2026-10-21自选修订：列表仅保留一个市场筛选组（全部／港股／美股／A股），删除类型及指标入口；管理／完成切换复用固定宽动作区。个股概览承接行情，财务二级共用页签承接盈利预期／每股现金质量／综合复核／财务报表／财务指标；外屏按三列换行，切换保持共用标题、对象与主导航位置，返回自选恢复原阅读位置及焦点。原确认图的对应入口以[最新明确修订](UI_APPROVED_IMPLEMENTATION_BASELINE_20261014.md)为准。

依据：MC-19确认稿和UI实现交接。2026-10-16用户要求同类界面统一、切换不乱跳。已确认图片继续作为视觉基准；估值等候选、未出图映射不升级为已确认。此文只管理共用布局，不新增入口或替换业务合同。

| 布局类别 | 页面范围 | 共用模块与职责 | 允许变化的内容 |
|---|---|---|---|
| 应用外壳 | 首页、市场、自选、研究四页签、资产 | InvestmentWorkspace；confirmed-layout.css尺寸变量、confirmed-chrome.css顶栏/头像/搜索/悬浮导航 | 选中项、页面内容；二级页沿确认设置/个人稿隐藏顶栏及主导航 |
| 同级研究工作台 | 公司研究、估值、机会观察、日志与会议 | ResearchPageHeading固定标题在上、一级页签在下；共用surface-pad/radius/title-size/title-gap/heading-gap | 目录、估值两模块、观察筛选及日志列表；业务操作不得挤动共用页签 |
| 市场工作台 | 概览、宏观与风险、波动、事件、来源与工具 | MarketPageView沿确认稿标题排列；分类/时段/期间/范围/基金/来源复用WorkspaceSectionTabs；内部详情用WorkspaceSectionHeading/WorkspaceRecordFields | 真实来源/未知状态与事件草稿；来源目录和详情分两层记录返回位置，不恢复离开工作区前的旧定位 |
| 证券详情 | 个股概览、财务、盈利预期、每股现金质量、研究、估值、机会 | SecurityPageLayout身份/返回/一级分类；SecurityFinancialTabs财务子页签 | 图表、表格、真实来源、未知状态；保持同一证券范围 |
| 账户资产 | 盈透、东方财富、基金、资产更多的收益/配置/风险 | BrokerAssetWorkspace/FundAssetWorkspace沿原账本；两模块、同源范围与眼睛遮值 | 原币/换算、账户和基金特有字段；不恢复组合入口 |
| 二级详情与设置 | 个人中心、提醒、后台任务、设置索引、外观、通知、安全、监测、数据备份等 | WorkspacePageHeading统一返回标题；SettingsPageLayout承载设置；内屏并列等距、外屏纵排 | 表单与状态；公共界面不新增账号限制，资产保护保留 |
| 研究阅读/编辑 | 原文、正文、证据、候选、问题、日志、版本等 | ResearchDetailScope、ResearchReader复用WorkspaceSectionTabs；WorkspaceVersionNavigation承载精确版本，正文满宽；ResearchPanel记录同范围阅读/编辑返回 | 章节内容和编辑状态；原资料文字不为视觉改写 |
| 交互浮层 | 筛选、更多、确认、版本、来源详情 | 沿现有浮层组件与popup-standard；尺寸随内容/屏宽适配，灰底与点击焦点同轮廓 | 可滚动主体、错误和确认动作；不改变底层页面滚动位置 |

## 切换规则

1. 应用顶栏尺寸、字体、头像、搜索和底部导航只由共用外壳决定，不能按data-page白名单换两套几何。
2. 研究四个同级页签标题/页签的坐标、字号、间距一致。估值切换公司是页面操作，不改变共用标题排列。顶栏及surface随同一宽度公式伸缩。
3. 研究同级页签互切回到共用顶部起点，不恢复目标页旧滚动偏移。离开研究再返回仍沿原模块阅读位置；详情返回、草稿保留和写入未决保护沿原业务处理，不卸载或清空表单。
4. 唯一页面主滚动保留，禁止正文另套65vh滚动；禁用浏览器内容锚定干扰程序恢复。给滚动条预留稳定宽度，避免有无长列表时横向位移。悬浮导航底部避让沿原padding。
5. 内外屏不拉伸截图。窄屏仅让工具条/内容按明确断点换行，标题和一级页签沿同一规则。筛选、空态、加载及错误都应落在自己的内容区域；不能用额外空白锁死业务内容高度。
6. 新页面先归入上述类别并复用模块。确需不同几何时在类别内说明业务原因，不在业务页重写共享chrome或研究标题。

## 列表类模块落地

公司/基金、观察状态、日志分类统一由WorkspaceListFilters转接WorkspaceSectionTabs，业务键与回调仍由原页面持有。与一级研究导航一样，预留选中600字重宽度；逐项切换不改变筛选组及各按钮矩形，不因加粗挤动工具区。2026-10-17当前源码内外屏已通过逐项几何检查；Native安装与全状态验收看PROJECT_STATUS，不能把旧截图当新源码验收。

ResearchIndexView、OpportunityPageView、JournalPageView共同使用WorkspaceListLayout：工具条的主控件/动作区、受控搜索框、带真实状态的空态。列定义与处理器仍属于各业务组件；表头高度/字号/行高统一，窄屏沿原卡片字段重排，不挤五列表格。工具条动作内屏36px、外屏44px；搜索内屏38px、外屏44px；公共空态一致黑灰字与间距。机会观察的较长状态筛选与搜索在内屏按剩余宽度伸缩，不因微小宽差多挤一行；外屏明确纵排。

浏览器使用真实InvestmentWorkspace组件，内外屏三个列表均实际输入筛选词→显示无匹配→清空恢复，并检查动作/搜索尺寸；实际打开日志编辑再返回列表，未填写/保存新业务事实。shared-list-controls-{inner,outer}.json与逐页PNG记录；20项原公共框架几何回归仍通过。Native发现日志编辑返回由scrollIntoView造成主滚动64px/标题y16，已改捕获并恢复进入编辑前列表位置；新包内外实测返回y80/scroll0，保留正常阅读位置职责。查询焦点环沿父灰底、输入框无矩形环。外屏动作区与选择框铺满内容宽，二/三按钮等宽：各170.095/110.732px，行宽348.19px，无文字溢出。当前f8b70a37…包最终内外实测三列表布局/切换及编辑返回通过；native-shared-list-final-inner/outer-receipt.json、6张独立Native PNG，原草稿/自选及研究观察/规则库保持。滤词输入/清空/焦点沿前一8a同组件已逐项Native验证，最终CSS仅调整窄屏宽度；无新业务保存。相邻旧机会入口测试仍因旧菜单定位失败，详见PROJECT_STATUS，不称全套回归通过。

## 证券详情与来源模块落地

两级分类复用WorkspaceSectionTabs；SecurityPageLayout保留证券身份/返回与原onPrimary路由，SecurityFinancialTabs保留四页选择状态。两级视觉密度不同，页内同级几何一致；四子页共用内容起点。盈利摘要内屏四列与确认稿一致，外屏两列，修掉旧900px提前折叠。未知Logo以原名称首字灰底居中，未换真实Logo。

SecuritySourceSection只承担来源容器、返回标题和灰白网格；SecurityOverview仍是原资料/范围核对的唯一读取者。打开保存key/page/阅读偏移及键盘焦点，定位并聚焦资料来源标题；关闭同范围恢复，不卸载原记录、不写事实。原技术记录留在详情，main仅显示为主线。来源视图为未出图映射，不能升级为用户确认。

3项SecurityOverview交互/TS通过，浏览器两屏共10次四页签/来源打开返回及无横溢出检查通过；盈利列数新增断言先红后绿。当前Native1c330cd1包内外四子页标题/两级nav同坐标，内盈利四项同一y、外两行，盈利来源定位及回原位置、自选返回、旧3草稿2自选通过；原47bf同来源模块已验现金入口。来源返回保留精确偏移，Native触摸/焦点舍入允许2CSSpx，防止把1.14px焦点修正误报为旧64px位移。native-security-shared-final-inner/outer-receipt.json和security-shared-final-owner-check.json保留，87owner更新前后同、研究观察/规则库哈希不变。独立Native盈利内/来源外已查看，无拼图。

仍缺正式财报、行情、预期/现金来源及财务报表/指标数据流程，不因有页面和来源入口就算业务完成。下一阶段按类别继续设置、个人中心、提醒等共用模块及加载错误/长文本状态，保留全软件完整目标。

## 研究阅读与编辑模块

正文、原文、证据、候选、问题、日志六章节复用WorkspaceSectionTabs，章节选中/禁用状态仍由ResearchReader及原view管理。外屏三列两行、每项44px高；内屏一排。旧workspace-product.css的浅橙底/橙边与重复nav样式已删除，选中灰底与圆角焦点由共用组件负责；该冲突经实际Native原图发现，浏览器表面断言先红后绿。

ResearchPanel只保存同storage/entity/thesis/branch的阅读偏移与焦点；从阅读进入编辑定位原详情标题，返回阅读恢复原滚动和焦点，切换范围不恢复旧位置。原研究事实、归档原文、草稿、候选/发布写者和未决处理不改写。TS、14项研究阅读/普通链/草稿交互、三尺寸21项真实组件浏览器检查通过；当前3daaf965… Debug包已后台保数据更新，Native内外各六章节位置一致、中性灰底/无边框与无横溢出、编辑返回阅读位置与焦点/返回索引、原3草稿2自选均通过；native-research-reading-final-inner/outer-receipt.json、4张独立Native PNG与research-reading-final-owner-check.json保留。76个受保护owner文件逐项未变。原文内外已分别查看；未获用户最终视觉确认，不把fixture浏览器当Native或真实金融资料证明。

## 研究范围与编辑表单模块

WorkspaceFormActions/workspace-form-layout只拥有操作组排列、控件尺寸、焦点轮廓和换行；范围选择、待读取确认、原文和证据草稿操作复用。内屏按钮/折叠/勾选标签至少36px、字段至少38px；外屏统一44px，组内等宽，文字换行。原文和证据重读/丢弃仍调用原方法，不改变任何自动恢复、确认、ID核对和业务写者。

实际aria-busy沿原busy/switching状态；读取错误仍保留原view，反馈在阅读页签之后的内容区，不挤动共同页签。三尺寸浏览器已选择已有研究并实际展开原文/证据/候选三表单，检查延迟读取/失败/重试、尺寸、触控目标、返回位置和无溢出；折叠标题36px外屏问题经断言先红后绿。浏览器异常由隔离夹具提供，不称Native异常或正式服务完成。当前cb3bd79a… Debug包内外Native均通过三表单展开与返回、36/38内及44外控件、操作组10px间距/外屏等宽与原草稿保留；native-research-form-final-inner/outer-receipt.json、4张独立PNG与research-form-final-owner-check.json保留，76个受保护文件逐项同。外屏系统锁屏遮层误判已修正常QA helper与焦点检查，未弱化App资产保护；独立查看原文内外图，未获最终视觉确认。

## 资产分析共用模块在制

AssetVisualizations标题/分类/时间已在源码复用WorkspacePageHeading/WorkspaceSectionTabs，保持原owner/期间键、范围与分页；工具区固定，冻结来源定位依实际工具区底边，返回保存资产滚动与更多焦点。风险/个股贡献无足够来源仍未知。TS与13项相关交互通过；渲染、来源锚点浏览器及Native尚未完成，不能把前序表单Native包当新资产实现效果。详见PROJECT_STATUS。

## 本轮证据及剩余项

设置/个人/提醒/任务已复用WorkspacePageHeading，标题内屏105px/24px字、外屏72px/20px字；清除旧18px覆盖及额外返回行，滚动条稳定占位。二级来源栈仅当前owner保存来源页、设置分组和阅读偏移；返回提醒/任务前来源，不追加新的返回层。提醒与任务保留原表单挂载及草稿/未知结果恢复，但分别展示提醒和任务操作；任务草稿恢复到任务页。浏览器两屏18项、22项交互已通过，当前243199a3…包Native内外屏均通过，6类二级页标题同坐标/无横溢出、两种来源精确返回、真实提醒和任务读回/模式通过；12张独立PNG及native-secondary-read-pure-inner/outer-receipt.json保留。实际读取暴露旧数据库模式初始化副作用，已改WatchView只读和条件版本升级；回归先红后绿，具体审计及最终运行状态以PROJECT_STATUS为准，不将原库字节变化隐写成完全未变。

已落实：公共chrome移除路由白名单，并在InvestmentWorkspace显式导入；研究标题尺寸变量集中、估值局部横排覆盖删除、卡片内距/圆角统一；研究同级切换滚动归零。实际组件浏览器两种宽度反复切换研究四页签和五个底部主入口，共20项几何/横溢出检查通过；7项导航持久化与资产保护检查通过，TS通过。单页PNG及shared-layout-browser.json保留在.runtime/ui-implementation-20261014。Android离线构建及后台保数据更新完成，3e40f814… Debug包，86个owner前后哈希一致/首次安装时间保留。实际ADB内外屏各5次四页签循环，7个共用区域几何一致、scrollTop=0、无横溢出；native-shared-layout-inner/outer-receipt.json。8张独立Native PNG已生成，已分别查看估值内外屏、公司研究内屏和日志外屏。原三草稿/两自选与原研究观察数据库保持。

尚未逐页完成：其他类别各业务表头、工具条、加载/错误/空态和浮层的全状态几何回归；资产解锁后的真实业务界面、全部证券详情子页、完整功能及用户最终视觉验收。不得用四页签和公共chrome证据宣称所有业务页面布局已验收。

## 页签固有宽度与资产分析

所有WorkspaceSectionTabs及研究一级导航在普通状态预留选中600字重的固有宽度；切换不因加粗改变控件尺寸或换行。资产分析四分类/六期间沿WorkspacePageHeading与WorkspaceSectionTabs，内部来源定位低于真实sticky工具栏，显式返回恢复原资产滚动及更多焦点。更多菜单右侧锚定必须清除旧left，保留屏内可达。实际内外屏研究四页签几何一致；资产浏览器48组合和来源阅读9项通过。Native资产待范围状态与真实授权账本验证分别报告，不将unknown解释为零。

## 基金业务与资产来源

基金四业务及三资产来源统一WorkspaceSectionTabs。表单内双列/外单列及灰底圆角；WorkspacePanel保留已访问草稿。券商与基金承载面统一surface-pad。portfolio/funds只为原内部键，两者作为资产来源互切时沿当前阅读滚动，不恢复目标页旧偏移；其他owner阅读/二级返回不变。Native内外三来源及非零位置保持通过，私人锁定布局与授权账本分开报告，详见PROJECT_STATUS。

## 基金四指标列表与外屏重排

持仓主表只保留一个市值字段（确认/估算状态及原币小字）和最新/持有/累计三种收益，与汇总四指标对齐。内屏五列含基金身份，外屏同一份DOM按身份全行＋四项2×2排布，表头保留无障碍语义，不通过拉伸截图或全页横滚适配。详情沿原持仓入口/原订单，不添加第二个写者。缺少期间比较的最新收益保持未知；逐行收益核对同源成本、已实现、分红与份额，汇总缺FX不抹掉已知原币数值，原币标识必须可见。

fund-row-profit-browser真实组件两屏打开持仓/返回及来源订单20+1流程通过，独立截图已分别查看；17项针对性交互及TS通过。9603e10c…当前隔离包内外三来源/四业务同坐标切换通过，但私人资料锁定，Native金额并未验证。来源/业务共用几何和资产保护保持，完整状态及最终视觉确认仍缺，详见PROJECT_STATUS。
基金详情采用同一行标题/返回，进入标题仅聚焦不强制滚动；返回在DOM恢复后还原原列表阅读位置并聚焦原入口，离开当前工作区丢弃旧返回目标。基金确认净值日期与估算净值采集时间分别呈现，估算元数据不生成完整市值/收益。fund-nav-time-final-browser两屏实际确认入口/返回位置与焦点、估算明细、原订单分页通过；93f84657… Native两屏仅验当前包来源/业务布局，私人金额链仍欠，详见PROJECT_STATUS。
基金最新收益日期在汇总指标下预留同一行（已知/待核对都存在），持仓行沿原日期小字，不因金额/日期到达挤动来源导航。来源折叠项复用既有details，不添加新常驻操作。最近两个已披露NAV日期的期间差额，按各基金日期分别显示；不同from/to不合并为共同“今日收益”。fund-latest-period-final-browser内外已分别查看，29项交互/契约通过；Native对应包及私人金额边界见PROJECT_STATUS。
## 页内操作标题与公共估值选择

WorkspaceSectionHeading统一页内详情的h2/返回同排，内36/外44px、普通灰圆角；用于估值内部工作区和基金持仓详情。独立二级整页仍用WorkspacePageHeading，不混用两个层级。估值公司选择与概览互斥显示，同一ResearchPageHeading在各状态同坐标；原表单隐藏不卸载，读取后及内部返回恢复原主滚动/焦点。公司选择内屏一行字段/动作，外屏等宽纵排；最终Native字段38/44px。公司、精确版本、价格观察复用ResearchSelect，同一门户层拥有点击、焦点、按压轮廓；父更多保持子层选择，Esc先关闭子层。普通估值读不初始化结构，不借私人金融来源。

317cb414…内外实际选择公司/已确认v1/来源/原位置返回通过、无整页横溢出，研究标题页签同坐标；独立Native公司外/版本内已查看。高级编辑与确认内容还沿原工作区，尚未完成专门布局和全部状态。估值为候选映射，不能据此升级为已确认图片，详见PROJECT_STATUS。

## 估值内部任务布局

ValuationPanel将原工作区按公司选择、编辑假设、敏感性、正式版本比较、确认、来源与观察分开显示，保留挂载与原处理器。ResearchPageHeading与WorkspaceSectionHeading固定顶部起点；内部页不再scrollIntoView旧深层区块，返回恢复原阅读位置及焦点。公司选择只归选择步骤；编辑不夹带历史结果/发布，发布理由归确认步骤。来源与敏感性只读明确选中的原版本；无选择保持空态，不默认取第一条。正式版本少于两份明确显示不足，禁止用候选冒充正式比较。

表单复用workspace-form-layout，内屏双列、三情景一排，外屏单列；字段38/44px。全部灰底与焦点/按压轮廓一致。原公式、引用、草稿与写者保持；发布在途及未知结果不能普通返回丢弃，候选保存阶段同步未决状态。20项相关交互、两尺寸浏览器及真实Native内外四入口/位置/返回已通过，收据native-valuation-task-inner/outer-receipt.json。当前包与缺口只看PROJECT_STATUS顶部，本节不是全软件完成声明。


## 观察、日志与复盘内部承载面

WorkspaceResearchDetail统一内部页的surface-pad/canvas-gap/radius，不与ordinary-research-shell共用同一个外层节点，避免后者重置承载面。ValuationPanel和JournalPageWorkspace复用；标题、研究一级页签与WorkspaceSectionHeading保留同源坐标。JournalPageWorkspace用useLayoutEffect维护原列表滚动和焦点，离开active范围后丢弃旧定位，原业务表单仍挂载。

日志通用按钮样式只作用workspace-research-content，不能覆盖顶部研究页签；版本列表选中为中性灰底/主题色字，表面与反馈同轮廓。机会观察表单38/44px字段，内屏双列、外屏纵排，原正式估值和证据ID不变，未知项与UTC口径不变。价格来源要求折叠，不堆整段说明。

11项交互和两屏浏览器通过，Native原日志/公共复盘历史/原决定读取、表单及返回/灰底/页签轮廓最终两屏通过，收据native-research-internal-final-inner/outer-receipt.json。日志/复盘编辑字段已按下节继续分组；当前状态与剩余项以PROJECT_STATUS顶部为准。


## 日志与复盘字段分组

WorkspaceFormSection只组织字段几何，原外层fieldset的禁用状态继续包住所有输入。日志四组为范围与记录、计划量值、判断与依据、验证与时间；复盘为原决定版本、复盘正文、会议归档、行动跟进。内双列外单列，38/44px字段，textarea至少96px；嵌套会议/行动字段保持自己的锁定及版本规则。

JournalPageWorkspace区分新记录edit和索引记录read。新记录直接展开原TypedDecisionPanel编辑器，只在尚无view时读原公共范围，历史区显隐但保留挂载；原修订/引用通过原校验后通知父页进入edit。不用滚过完整历史寻找编辑器。重复说明、summary及legend仅在专用edit页隐藏，原兼容页面保持；原草稿不被阅读其他记录替换。公共复盘原决定选择复用ResearchSelect；预览/保存、精确来源、会议日历和行动写者不改。

8项相关交互/两屏浏览器与Native两屏四组及临时复盘开始-放弃-返回通过，收据native-journal-compact-inner/outer-receipt.json。原数据76保护文件及3草稿2自选保持。Native未发布新事实，不代表保存/发布已在实机验证。


## 历史阅读与预览确认

WorkspaceRecordFields只排原标签和值，不重算金额/比例、不翻译或改写原正文。日志计划价格/数量/金额/目标仓位内四列外两列；正文内两列外一列。历史摘要已有标题时BodyView不再重复显示，预览仍保留完整标题。映射日志的版本定位只展开精确记录，不再用子scrollIntoView推走共同标题，兼容旧独立阅读行为不变。

WorkspacePreviewPanel统一正文、确认及原操作组。TypedDecisionPanel映射预览隐藏编辑/历史/旧交接提示，OrdinaryReviewPanel预览隐藏编辑和历史；原输入保持挂载。useWorkspacePreviewReturn只管理UI：打开记来源并定位预览，取消回执成功清除原preview后，等待busy/未决门禁结束再恢复；busy变化不重复重置阅读位置。恢复受真实滚动上限约束，不加假占位。原唯一写者、token/冻结/取消与未知回包核对保持。

7项组件交互与两屏×日志/复盘共4个浏览器场景通过。Native当前包只读取原隔离公共记录，四指标/正文列数、灰底12px圆角、无重复标题、返回与旧数据保持通过；预览/保存Native仍缺。当前包与范围只看PROJECT_STATUS顶部。


## 分批计划编辑与阅读

StagedPurchaseEditor复用workspace-form-layout/WorkspaceFormActions；批次卡内屏两列、外屏单列，卡内比例和价格内屏并列、条件全宽，外屏字段单列。原版本与2–10批上下限、所有onChange和外层禁用规则保持；编辑只传原十进制字符串，不算比例合计、预算或行情。

StagedPurchaseView复用workspace-record样式；内屏保留原五列表格，外屏每批显示字段标签和值，条件全宽，不挤横向表。原核心预算字符串不格式化或重算，缺项保持未提供计算结果。预算与执行口径折叠说明，主界面中文标签不露字段键名；原条件正文保持原文。

原核心4项及2交互/4两屏浏览器场景通过。Native空白本轮临时计划启用-停用-原重置确认-返回及两屏实际坐标通过，收据native-staged-editor-final-inner/outer-receipt.json；未保存或发布新事实。首次检查误把CSS minmax表达式空格当成多列，已改实际标签坐标，不为脚本误读改变正确布局。


## 日志修订与冻结来源

阅读和修订沿JournalPageWorkspace/WorkspaceSectionHeading，修订以原阅读按钮、偏移为返回来源；替换确认不能覆盖来源。阅读时编辑表单只隐藏不卸载；未保存输入仍受原确认/未决保护。保留草稿恢复原焦点与滚动，接受替换定位共用顶部。未知保存回包及原writer未改。

冻结来源元信息复用WorkspaceRecordFields，内双列外单列；研究/证据与估值分组，原字段折叠，长值换行。原文和冻结内容不为中文画布改写。浏览器两姿态及原字段/指纹、真实Native修订返回分段证据归PROJECT_STATUS顶部；Native写入/预览/全部状态尚未验收。


## 日志新建状态与阅读时间

明确放弃旧草稿并新建成功后，空白表单及其dirty基线必须同源，不能因默认验证时间差而重复要求放弃；原修订/未决保护保持。日志索引/决定/普通和共用复盘正文沿workspaceTime的UTC呈现，读者看到明确时区，保留毫秒，原时间戳/日期编辑值/冻结JSON不动。无效日期显示待核对而非崩溃或补零。两屏真实新建-修订-返回-原确认清理已验。

先前实图发现内屏长日志侧栏滚走后仍占列；现已由下述版本导航与满宽正文修复。日期和返回通过不等于全部阅读状态验收。


## 精确版本导航与满宽阅读

WorkspaceVersionNavigation只持有展示和原onSelect，传入稳定原ID、标题和时点，不按同名标题/版本号推断ID。版本入口位于正文上方，内等宽/外单列；正文满宽，长文不保留空侧栏。选中中性灰/12px普通圆角，与hover、按压、焦点及overflow同轮廓。已移除旧分栏/浅橙规则及页面级版本按钮覆盖，不叠加第三套页面特例。选项不重复正文理由，映射阅读页已含共用标题时隐藏重复导语/版本数标题；真实状态/错误/读取入口保持。

精确双版本与未保存草稿交互、实际映射页内外浏览器、最终Native两屏读取/新建/修订/返回及原确认清理通过。原记录和草稿不因阅读或版本切换被替换。多版本Native、复盘阅读和其他状态继续，不将当前普通日志单记录实机证明扩展为全软件所有版本状态。


## 复盘与会议阅读/编辑上下文

OrdinaryReviewPanel同样使用精确版本导航和满宽正文，SourcesView按元信息/原判断/冻结正文分组；只渲染原字段，不替换来源。编辑和阅读互相隐藏但保持挂载，parent以journalTask管理页面任务；readonly/dirty/preview/uncertain原保护仍归原writer。成功重读saved ID才转已保存阅读，未知不转，取消恢复编辑。

JournalPageWorkspace区分原日志来源和原复盘来源，保存原scroll/focus；从日志进复盘返回日志，从历史修订返回原复盘。dirty使原修订按钮禁用时，条件性继续编辑复盘在相近位置承接焦点并恢复已有草稿，原替换保护不变；该入口不常驻新增功能目录。跨模块清旧来源，不恢复到另一范围。

7组件/8浏览器场景通过；Native仅现有公共决定开始/返回/保留空白草稿/原确认清理，两屏均通过，历史双版本和保存只在隔离测试验证。时间输入经浏览器检查可自动规范T，原值保持，不能把未复现的清空假设记录为已修bug。


## 基金持仓详情与原计算订单

FundHoldingPerformance复用WorkspaceRecordFields四指标，沿fundHoldingValue/fundHoldingProfit，不按净值或份额重算收益。来源入口只接受fundHoldingSourceReport精确身份/范围/币种/唯一组/双时点/指纹；仍由原fund_profit_order_sources/verifiedProfitOrders负责订单原前缀读取及回包核对。未知不填零，金额统一遮值，最新日期独立小字。FundProfitOrdersView按来源返回标签，显式返回恢复原滚动/焦点；自动离开/换范围/迟到回包不跳回旧来源。32专项与两屏浏览器通过；Native金融详情当前受资产保护与后续系统CE锁定限制，未验金额。


## 月/季度会议期间

MeetingPeriodView沿workspace-record-body和WorkspaceRecordFields，内双列外单列，置于会议预览/原版本正文之前；期间标签中文化、固定时差明确、起止及due沿原core Period，不按手机时区重算。原日历JSON折叠保留。meetingPeriodRead.matchesMeetingPeriod只核index/时间合法性/原start-from及due-to形状/已到期/频率标签形状，不替代核心calendar::period。错误回执保留原编辑输入，不进入有效预览。

索引保留rawPeriod并额外中文显示/搜索；展示转换不得破坏原期间标识搜索。10专项/4浏览器场景通过，Native未部署，当前AVD锁定限制及安装包看PROJECT_STATUS。

原文和证据的来源/原件元数据采用WorkspaceRecordFields，内屏两列、外屏一列，长ID、网址和SHA在字段内换行；中文字段标签与原值分离。原归档正文、证据选区及原字节校验不因布局或中文显示改变。来源详情默认折叠，展开只增加内容，不替换章节导航。2026-10-17三尺寸36项浏览器和文档读取5项合同通过；Native层见当前PROJECT_STATUS。

归档阅读：PDF文字层、DOCX、图片OCR、扫描PDF的提取版本/校验值/实际语言统一由ResearchArchiveMetadata承载，默认折叠，展开后共用WorkspaceRecordFields。正文保留原文，校验信息不抢占首屏；扫描页图仍由原逐页选择显式加载/关闭，方向选择与原件对照沿原组件。页类型/方向试读状态/增强方式显示中文，未知值不冒充已识别状态。真实ResearchReader上下文内外四类8场景已验，不能使用脱离上下文的组件卡片截图作为产品效果。

市场返回：MarketWorkspace仅在当前active和namespace/sourceId范围保留来源目录/详情的原滚动及原入口焦点；进入顶部、显式返回原处、同级分类切换归顶部，离开范围清定位。原事件组件继续挂载，原未决写入保护不由布局绕开。来源详情禁止局部dl再套全局grid，两屏字段最小可读宽度有实际浏览器回归；无横溢出不单独算可读性通过。Native状态以PROJECT_STATUS为准。

首页/自选来源：MobileHome所点普通证券必须沿当前listing查原声明再进入原研究流程，来源标记决定原上下文返回按钮，不能只切到研究主入口。返回首页仅当前owner/普通来源恢复原滚动和原公司按钮；自选详情保存当前声明、阅读位置与入口，显式返回才恢复，离开工作区/换来源/声明失效不恢复。添加草稿和筛选由原组件继续持有。自选三类筛选共用页签，管理按钮预留完整状态文字宽，添加使用共用表单内双列/外单列；原生select与input按同一38/44字段token呈现，保留原写者。

自选W02：行情保持确认稿独立列表，三指标视图采用WatchlistIndicatorView。关键字段按四指标原件ERM-01/CF-01及五因素复核排列，内屏公司身份列190px起、其他字段等距；外屏同DOM重排为身份全行/指标双列卡片，保留原详情箭头及原生来源details。无有效读模型的值待核对，基金不套公司指标，无综合评分。行绑定明确详情页，返回恢复原指标和入口位置；SecuritySourceSection可直接作为综合复核阅读页，仍沿原精确声明普通只读请求。证券旧dl规则不得覆盖WorkspaceRecordFields。当前只有布局/入口及归档读链证据，列表数值/排序/完整状态见PROJECT_STATUS缺口。

综合复核归档接线：列表与SecurityOverview共用useOrdinaryOverview/ordinaryOverviewRead，只读原ordinary_security_overview；每行实际普通声明/唯一映射、外层及冻结事实scope必须一致。可见附近行才自动读取，不全量预读；未能核对不显示版本0，已知真空态可明确没有正式版本。归档到达不改变行几何；归档存在/需审阅不同于当前财务指标、现时安全边际或已完成复核。EPS/现金数值仍需原域财务读模型，不在此模块计算或从研究正文猜值。
