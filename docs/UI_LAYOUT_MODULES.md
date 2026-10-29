# 界面布局模块与切换规则

## 市场确认稿校准（2026-10-21）

市场主标题保留共享WorkspaceModuleHeading；本页确认稿横排分类补67px间距/3px偏移，外屏恢复标题后整行分类。行情卡14px普通圆角/#fafafa，正常序列/空态分开；session/period胶囊维持内部选中字重预留，外屏44px。监测规则仅原图标+文字，不能额外加箭头挤成两行；箭头CSS限定非首图标，避免把唯一图标缩小/隐藏。底部两操作外屏44px且可滚到悬浮底栏上方。

参考1306×1205主要矩形容差2px、Find N5两视口、原来源/监测/首页返回及Native两屏各41步通过；只证明这次范围。参考曲线只DEV，真实缺行情仍为空态。当前包与数据保真统一见PROJECT_STATUS，不把前批首轮称整套视觉验收。


## Find N5布局基准与首页（2026-10-20）

两姿态物理像素按外1140×2616/内2248×2480，暂用420dpi；CSS可用视口435×945/857×885，字体/系统栏仍待目标机核实。首页flex容器明确stretch及gap:0，覆盖旧移动布局start和14px间距；两模块列宽一致，外屏纵排且44px触控。确认稿1306×1205主要矩形/字号和底栏选中胶囊单独断言，参考示例仅DEV。

主滚动区保持全可用高度与底部108px阅读余量；撤销上一批缩短scrollport的裁切方案。键盘检查直接断言真实焦点按键位于底栏上方，不能用缩短整块滚动区代替。底栏尺寸/选中矩形由共用chrome统一，点击轮廓保持原灰底。当前证据、Native包、数据保真及未完成范围以PROJECT_STATUS首段为准；全设备截屏被既有FLAG_SECURE保护，黑图不计视觉通过。


## 整页优先与外屏空态（2026-10-20）

停止扩大全局文字折叠项替换，接续按已确认整页、内外屏单张和实际入口收口。研究四页签共用几何在当前源码及Native两屏实测一致，原共用页头保持。共用列表空态在外屏改为随内容排列，取消固定大留白，修正机会观察无自选入口侵入悬浮底栏；浏览器三宽30项及两屏列表20项通过，含入口完整露出/实际进入自选、筛选完成回焦点及日志编辑返回。

Native两屏各13步切换四页签并回公司索引，普通研究无身份遮挡，原资料及76保护SHA保持。无自选入口正值仅属隔离浏览器。当前运行版、已看截图及剩余项以PROJECT_STATUS首段为准；[研究四页签逐张预览](../.runtime/ui-implementation-20261014/research-four-pages-review.html)。

## 研究文字折叠头与复合档案行分类（2026-10-20）

15个研究组件29个无属性/无嵌套JSX的文字summary换WorkspaceDisclosureSummary，仅换标签与必要import，不修改源数据或业务回调。研究范围、问题来源、档案/原文/PDF/图片定位、审阅校验用同一文字+右箭头头部。工作台根summary及已定排版的复合档案行/分组保留，避免重复图标和标题/日期列变形；不将资产More上下图标入口机械套成折叠行。共用头内屏36px、外屏44px最小高度，系统tap透明，键盘灰色内描边沿实际轮廓。

51阅读/范围/返回检查、来源/档案各三宽3场景及13原交互通过；浏览器按实际展开与单条阅读路径取资料，原字节/引用/冻结指纹/完整记录及未知保存不重发验证保留。Native两屏各20步验证范围/筛选开关、原文来源展开、Back恢复同一记录焦点/2px位置、返回索引，读数据不写事实，保护哈希保持。[8张逐张预览](../.runtime/ui-implementation-20261014/shared-research-disclosures-review.html)。完整目标以PROJECT_STATUS为准，不把研究文字折叠统一当全软件完成。


## 退出保护、普通草稿来源与实际编辑层（2026-10-20）

InvestmentWorkspace提取普通草稿恢复入口，供退出继续、注销恢复和普通备份处理调用；按现有dirty/uncertain来源选择，不靠当前首页猜草稿位置，监测/功能审阅/报告币种回对应设置项。保留金融原退出/未知结果与精确回执逻辑。普通研究接收绑定ordinary scope的恢复revision，经OrdinaryResearch打开原编辑工作台，再由ResearchPanel沿原阅读→编辑转换；不改当前证券、研究、分支、字段或写者，也不另建研究。未传恢复请求的旧调用行为保持。普通确认正文显式中性灰，原警告继续独立状态色。

三宽实际自选输入贯穿Back取消、Back继续、窗口关闭继续及普通备份处理，原DOM/值保留且正式资料未变；研究问题未知回执恢复仍只读、一次写入不重发，并验证编辑层可见。Native八场景覆盖四普通主入口两屏：3正常平台返回，5保留原草稿保护并回研究编辑器，再Home后台恢复原模块，页头/底栏不跳、没有整屏身份遮挡。没有确认退出或填写事实，76保护哈希与原3草稿2自选保持。记录见[逐张预览](../.runtime/ui-implementation-20261014/draft-resume-review.html)与PROJECT_STATUS；不把原测试误认“无草稿”的断言失败当平台Back故障，修正了QA过渡焦点等待，未重装消除测试问题。


## 券商展示账户、读取恢复及父子菜单（2026-10-20）

BrokerAssetWorkspace的盈透/东方财富展示账户复用ResearchSelect，仍是原本机owner账户映射，不改券商归属或范围。账户口径改共享折叠头与账户/币种/时点字段，来源缺口原样。读取失败沿原read就地重试；失败状态按owner/account/summary指纹绑定，pending禁用按钮，成功后清理，晚响应/错账户/错币种仍按原检查拒绝。读取恢复区去重复边框，所有WorkspaceFormActions含账户来源/详情动作灰底黑字R10。

Broker/Fund More的Escape忽略已经由子控件处理的事件，防止关闭ResearchSelect时穿透关闭父菜单；下一次返回父菜单仍沿原useAnchoredDisclosure/useMobileBack。两券商三宽6浏览器场景、原范围3/基金25/读取失败2、更多12及TS/离线构建通过；旧读取失败测试按现有字段与零行恢复断言，未改金融校验。Native两屏各36锁定态菜单/三分析/返回通过，未读取私人正值或重试私人金融；保护哈希不变。浏览器正值与Native界面分层见[12张逐张预览](../.runtime/ui-implementation-20261014/broker-entry-review.html)，不称全软件验收完成。


## 基金平台选择与短列表阅读位置（2026-10-20）

FundHoldingsView平台筛选复用ResearchSelect，原平台标识、购买渠道名称、过滤函数、管理入口保持。触发面与筛选图标共享完整灰底轮廓，外屏44px，内屏沿原工具区尺寸。原生下拉与触屏弹层分别由共用控件适配；取消沿共用Escape/系统返回并恢复焦点。

筛选使列表缩短时，浏览器会压回超出新高度的scrollTop。FundHoldingsPanel在变更前计算当前列表高度减视口下方剩余滚动距离，只保留当前阅读位置所需minHeight；恢复全部、离开或resize即释放。不复制旧数据，不缓存持仓事实，不改变原详情返回或原金融请求。三宽/遮挡6实际浏览器场景覆盖筛选/取消/还原、几何、同名不同账户和原读取流程；25原读取交互对齐当前分列/字段后通过，原精确值及来源门禁保留。Native锁定态两屏各13步骤及资料保真通过，不能替代持仓正值验收。[逐张预览](../.runtime/ui-implementation-20261014/fund-platform-unified-review.html)。


## 投资日志新增、修订与待核对（2026-10-20）

TypedDecisionPanel复用WorkspaceFormSection/Actions、ResearchSelect、WorkspaceDisclosureSummary和独立typed-decision-layout.css；标题全行，其余内双列外单列。公开四种选择和私人原有两种选择保留精确值/回调，公开链不增加资产/账号门槛。原引用读取归标题动作，技术来源原样折叠；StagedPurchase仅换共享折叠头，不改变金额、分批算法或写入。WorkspaceDisclosureSummary新增可选hidden，默认行为不变。

结果待核对说明复用原读回动作，只有可见工作区才滚到提示并聚焦；取消和修订继续原父版本/令牌/回执校验，去Error显示前缀而不弱化错误。原8交互、三宽9浏览器场景、TS/离线构建通过。Native内外屏各29步只查看空表、打开选择与引用并返回，未填写保存事实。12张独立预览及当前运行边界见[当前状态](PROJECT_STATUS.md)。完整目标与全状态视觉验收未完成。


## 公开复盘入口与同组标题动作（2026-10-20）

OrdinaryReviewPanel继续原公开typed_decision_view/ordinary_review_*与guest普通IPC，不加身份或资产门槛。旧三角折叠头改WorkspaceDisclosureSummary，原决定组与字段重复标题消除；共用WorkspaceFormSection可选actions/className，仅有动作时渲染标题动作行，旧title-only DOM保持。源读取右对齐标题，字段与开始动作内同行外单列；删除journal-confirmed同域重复覆盖。ordinary-review.css重归共用表单/记录/预览规则，普通R10灰底、14px常规按钮，移除旧框/暖色预览和额外内距。正文标题全行，其余内双列外单列；行动内容全行，两个状态/频率选择复用ResearchSelect。

原来源、草稿、校验和精确回执不变，技术原文可展开，来源文字原样。反馈在预览动作附近保留，未知结果说明和核对同组，错误去Error前缀。原3交互/三宽9浏览器/TS/离线构建通过；浏览器验证两个编辑选择、历史读取保输入DOM、错取消、取消焦点/2px、一次保存/未知失败重读与原公共来源不变。Native两屏各19动作，空态源区3/实际编辑19控件、既有隔离版本、空白编辑及原勾选放弃、本次空表撤销和原入口返回；未填或保存复盘。四张Native实际单图分别看，填写与确认另六张仅隔离浏览器，[逐张预览](../.runtime/ui-implementation-20261014/public-review-entry-layout-review.html)。包与保护哈希、完整目标缺口以PROJECT_STATUS首项为准。


## 收益复盘、会议日历与归档预览（2026-10-20）

InvestmentReviewPanel整页复用共用表单/动作/记录/选择与预览，原收益精确引用、正文与行动分组，技术原文折叠；MeetingWorkflow和MeetingCalendarPanel沿原计划/期间/币种/收益匹配/修订撤销与预览/确认队列接同一布局。日历白面/普通圆角，内两列外单列，原生细部嵌套框消除。PeriodDetails复用MeetingPeriodView；归档按精确plan_id取原日历而不猜时差，未知仍未知，精确时间保留在原日历展开记录。

进入本期流程保存候选位置与焦点并保留原DOM，退出沿原取消预览/未保存退出保护后恢复；新复盘原版本回填后定位归档。两个预览复用WorkspacePreviewPanel与useWorkspacePreviewReturn可选panel定位，默认top行为保留；取消恢复原输入DOM、焦点和2px以内滚动。历史/原日历在流程和预览时隐藏而不卸载，避免旧模块混排；底部结果提示两行最小高度防窄屏夹断。原字段、精确回执校验、追加写者及未确定结果恢复不变。

三宽9场景贯穿Calendar实际入口、原收益复用、编辑/行动、两个预览/取消、一次保存和丢回执/失败重读、只读；原15交互通过，公共列表两视口回归。历史夹具补flows等既有必填字段；月会文本原基线同2失败，JSON规范键序比较仅消除键顺序差异，所有字段、数组顺序和原对象深比较保留。TS/离线构建通过，Native两屏12步只公开复盘入口/原决定菜单与Back/原按钮位置。私人正值仅隔离浏览器与原Runtime回放，不称Native私人验收或收益真实性。[逐张查看](../.runtime/ui-implementation-20261014/meeting-review-layout-review.html)。最新包、哈希和剩余项见PROJECT_STATUS。


## 终端持仓证据与来源能力（2026-10-20）

MarketReviewPanel为实际TerminalReadView持仓详情的证据审阅，复用WorkspaceRecordFields/DisclosureSummary/FormSection/Actions；精确标识/原始字节/确认历史仍完整可查，默认显示来源、问题与原因，移除Human标记与常驻长校验值。预览去独立嵌套卡片和旧内距；动作短文字对应原完整无障碍名称，灰底R10、内36/38外44。共用字段组补dl跨满列，防记录字段再次缩为四分之一宽。TerminalCapabilities沿connector_capabilities.rs已定义枚举中文呈现；未识别的状态不映射成已验证，原始能力声明完整折叠保留。

终端审阅请求失败不卸载当前详情；不确定结果重读先不替换视图，按原输入字节和精确决定完整字段核对，缺失/错误确认者不解锁或重发。持仓概览保持挂载，返回恢复原展开/坐标；原RAF在React提交前对隐藏节点聚焦的红灯经定向诊断确认，现DOM提交后恢复焦点。原账户/币种读取校验、精确数值与market_file写者不变。

三宽9新/原终端9/原草稿5/估值共用21及TS通过；Native内10外13仅实际入口和保护外壳/来源返回，私人资料未解锁，不称原生正值证据审阅。当前包、保护哈希与完整目标缺口见PROJECT_STATUS。[逐张预览](../.runtime/ui-implementation-20261014/terminal-evidence-layout-review.html)。


## 公开市场产业观察表单（2026-10-20）

MarketInsightPanel新建/修订复用WorkspaceFormSection/Actions与ResearchSelect。新建按来源、观点关联、支持反对影响分组，内两列外单列；选择触发器在共用字段层统一灰底、R10及38/44px。移除旧市场独立表单几何，人工修订理由与动作使用同一布局，普通公开入口不要求资产身份。MarketEventsView反馈位于工具栏之后；新建沿useWorkspaceSourceReading记录入口焦点和滚动，切换保留草稿，返回不跳位。只读修订入口不显示；读取失败保留同scope已核对结果，空标题/观点和无效HTTPS来源在生成待核对写入前中文反馈。原追加写者、owner/字段精确比对、修订状态迁移及不确定状态保持。

三宽9场景、原草稿5项/市场交互、共享估值21场景及TS通过；后台Debug两屏各12实际动作确认12控件/动作、空表提示、Back焦点与坐标。未做Native数据创建或修订，正值/异常只属浏览器。当前包、原保护资料及剩余缺口以PROJECT_STATUS首项为准。


## 估值假设与冻结来源（2026-10-20）

ValuationCandidateForm保留四种模型及原createValuationCandidate/onSave/onVerify协议，按模型/研究、财务事实、企业桥、情景、边际/假设、保存复核复用WorkspaceFormSection/Actions。移除valuation-confirmed.css对该表单的旧六列/fieldset独立几何，专用valuation-candidate-layout.css拥有布局：内两列、三情景并排，外单列，38/44字段、36/44动作。五个选择复用ResearchSelect（触屏应用内弹层/桌面键盘），普通源数据标题保持原文，控件/无障碍情景及提示中文。标签计算颜色原已近黑；只在WorkspaceDisclosureSummary明确辅助灰色，不作“修正蓝字”结论。共享折叠的基金来源6场景回归通过。

证据定位和研究时点折叠，原精确ID/指纹/适用区间保留，勾选仍逐个明确选择；没有正式研究时说明原公司研究路径。ValuationPublicationSources冻结研究定位折叠，原同scope、版本指纹与公共事实类型/精确选中子集校验不变；错误/缺失/外域/观点仍拒绝正文。父发布提示同步中文，未增加常驻入口或改变计算/发布。

原15项与冻结来源合同通过，三宽21场景覆盖四模型/恢复/只读/缺研究、原请求与精确重读、模型切换共用锚点及草稿Back保留。Native两屏各41真实动作，四模型、两单位菜单Back、五个表单状态和原按钮焦点/位置返回通过；不输入/保存财务事实。原生select菜单QA未定位选项不作通过，统一已有选择组件后再验，未放宽断言或注入DOM值。运行版与正值边界见PROJECT_STATUS。[单张预览入口](../.runtime/ui-implementation-20261014/valuation-candidate-layout-review.html)。估值v2仍候选，沿确定入口及共用规范实现，不冒充已确认图片。

## 基金底层暴露（2026-10-20）

原FundOverlapPanel保持披露/直接持仓事实、重叠报告和金额的原request、预览/确认/重读写者与草稿注册；不新增独立基金或组合入口。录入、报告生成、金额读取使用WorkspaceFormSection/Actions；内两列外单列、38/44px字段及36/44px动作。页面专用fieldset覆盖旧资产页通用grid，避免嵌套表单再次缩成半幅；范围长说明折叠，必要限制/未知保留。移除界面中的FundAssetsV3内部版本名，来源ID/算法/输入指纹按需展开。

历史报告沿useWorkspaceSourceReading独立阅读，隐藏原控制区但不卸载草稿；系统Back/页面返回恢复原条目焦点与滚动。activeSection不再是exposure时丢弃阅读，切回保留原输入。结果与金额复用RecordFields/ContentHeading，原精确小数与未知不计算或补零；同名基金间接金额按行编号区分。FundWorkspaceContext的原mask同时控制结果份额/权重与金额，不另建隐私状态。

读取/金额/预览缺必要回执时就地提示，旧结果和草稿保留；原追加保存仍必须明确复核，丢回执沿原唯一性/内容重读核对，不重新提交。处理中、成功、失败提示位于读取操作旁；不显示Error前缀。核对按钮同样用共用动作区。三宽12场景覆盖正常/只读/回执中断/空记录、同名基金、缺回执与读取失败保留、原草稿、遮挡及阅读中切换；原草稿恢复6项通过。Native及正值验证边界以PROJECT_STATUS当前首段为准。[逐张独立预览](../.runtime/ui-implementation-20261014/fund-overlap-layout-review.html)。

底层暴露的两个默认datetime-local字段按本地墙钟初始化，继续沿原Date.parse解释；修正旧ISO UTC文本造成上海约8小时偏移。浏览器上海/纽约两个时区检查默认值回读与当前时间在分钟精度内一致；原时间戳、来源记录与已有草稿不迁移。

## 基金估值来源阅读（2026-10-20）

FundValuationSources在资产汇总与持仓来源阅读共用；标题、字段、折叠沿WorkspaceContentHeading/RecordFields/DisclosureSummary。金额固定两列、单基金卡铺满，普通明细内两列外单列；账户/基金原标识与来源定位折叠，不重新推导金额或删除未知/异常。原useWorkspaceSourceReading保持来源打开、系统Back及原按钮焦点/滚动恢复。三宽正常/遮挡6场景通过，内外单图分别查看。当前Native包/边界见PROJECT_STATUS；私人来源正值未作Native验收，原交互套件9个既存失败保持公开记录。

## 共用表单操作区（2026-10-20）

WorkspaceFormActions外屏按可用宽度换行，不再强制所有操作同排；按钮同一行等宽、间距10px、触控至少44px，已有设置页单列覆盖保留。内屏原排列、按钮职责和唯一写者不变。账本三宽6场景、基金结算9、研究阅读51及账号设置6通过，Native研究问题内外屏19步返回/几何通过；账户保存为隔离浏览器证据，不是Native私有数据验收。[逐张预览](../.runtime/ui-implementation-20261014/shared-actions-review.html)。当前包及验收边界统一见PROJECT_STATUS首段，完整目标未完成。

## 2026-10-20 财报读取、补充与时点历史

财报单条复用FinancialSupplementRecord/ResearchReadingCollection/原件阅读，原币和单位保留。补充更正历史两层Back111/112先于父110返回，隐藏原编辑器时active=false；22条真实Store数据验证追加分页、首个新条目聚焦及原件字节，旧点无编辑器。每股字段自身显示单位，调整口径在标签明确标注；保存预览保留期间与各自单位。

财务指标首位ReportedFinancialMetrics使用独立financial_query，只读按原系列/年度或独立季度或累计期间/资料与知识时点取得原值，复用现金核心候选筛选，不运行现金比值或累加EPS。useReportedFinancials保存同查询已核对结果，拒迟到/跨范围；接口校验拒未来版本、坏回执与假空态。口径/时间默认折叠，成功后定位数值，已处理缓存切换不抢焦点；内双列、外单列，操作至少36/44px。原现金指标及来源回调保留。

Core4新+现金16/增长、Runtime14、存储14、浏览器15新/18保存/11原读/15证券几何与TS/构建通过。当前b3b5e681…Debug QA，Native内外24步与9配置控件、来源返回/原3草稿2自选/76保护SHA通过；UI测量取样移至触摸前，未放宽返回断言。Native无摘录，正值/历史为隔离Store/Runtime和浏览器，不称原生正值或真实来源。完整三表、财务比率、实际EPS跨期图仍欠。[独立预览](../.runtime/ui-implementation-20261014/reported-financials-review.html)每次一张；当前运行与后续以PROJECT_STATUS首段为准。

## 2026-10-20 前批正文/问题/日志阅读与引用返回

ResearchReader六章统一ResearchReadingCollection。正文沿原正式版本/冻结来源，单条仍显示版本号；问题列表短摘录、详情完整正文与原引用；日志复用ResearchDecisionBody精确冻结版本/执行依据，不替换坏指纹。Reader引用按钮透传真实触发源，经ResearchPanel/OrdinaryResearch由InvestmentWorkspace登记journalSourceOrigin；原正式版本、当前公司、焦点/滚动在返回时保持。回调只增加UI上下文，冻结DTO和所有原写者不变；普通四主模块免登录。

三宽51布局/单条/编辑/读取恢复、原Reader交互/原文视图合同/TS，决策历史4场景与真实Workspace引用/关联日志返回3场景通过。最终Debug QA1328c856642e201c…两屏各33步，12张实际Native单图；现有正式版本正值、问题编辑返回及关联日志读取返回已验，Native问题/研究决策为真实空态，正值详情及引用交接仅隔离浏览器。85即时/76最终owner SHA、3草稿2自选/空checkpoint保持，App后台内屏研究。[单图预览](../.runtime/ui-implementation-20261014/research-reader-review.html)12视图一张一张切换；不是新确认稿。细证据research-reader-verification.json；普通AI执行、数据来源及全目标仍欠。

## 2026-10-20 前批研究阅读记录列表与单条返回

`ResearchReadingCollection`统一原文/证据/候选：列表只呈现名称、来源或分支、归档时间和原有图标；单条复用原正文组件与共用标题/来源字段。useWorkspaceSourceReading绑定资料scope与分类，系统Back优先返回列表并恢复条目焦点/滚动，换范围或分类清掉旧阅读。原内容/文档校验/编辑写者不变；公司与研究选择归ResearchDetailScope折叠区，未选公司时展开，原交接与缺资料提示不折叠。

三宽45项布局/阅读/返回、原Reader交互、原文精确定位/转义合同与TS通过；最终Debug QA 1bc34f018ad29dfe…两屏各26步、包内bundle匹配和76保护SHA保持。12张列表/详情图在[单图预览](../.runtime/ui-implementation-20261014/research-collection-review.html)逐个切换，12视图加载通过；内原文列表/候选详情、外证据详情实际查看。属于未出图映射，未冻结新确认稿；研究正文/问题/日志全流程下一批收口，普通AI生成和可靠来源缺口不被本批覆盖。细证据research-collection-verification.json；源码ResearchReader/ResearchReadingCollection/ResearchDetailScope与research-reading-collection.css/research-detail.css。

## 2026-10-20 前批13确认页逐页对照与历史空态

[逐页独立预览](../.runtime/ui-implementation-20261014/confirmed-pages-review.html)拥有13页当前内外屏单图和原确认稿切换，每次只显示一张。该批Debug包f058f13d…；Native两屏各60步进入/返回、26单图及三草稿/两自选/空checkpoint核对通过。原全部功能v2须服从后续删除组合、基金并入资产裁决；候选估值不标为已确认。资产截图为保护态，不能冒称私人持仓正值已作Native验收。

`WorkspaceSeriesEmpty`统一个股/一致预期/市场的缺历史状态，无数据不画坐标网格或曲线；原正常曲线与来源动作保持。EarningsExpectationsView只合并完全相同的未读原因，独立窗口缺口仍呈现。6合同、三宽15研究资料/返回、市场两屏两层来源/返回、18控件组及TS通过。修正三页两屏单图已看，其余10页两屏PNG逐字节未变；39预览视图全部加载通过。下一步进入未出图业务完整流程，不反复截图本批已通过页面。

## 2026-10-20 账号与安全整页和恢复闭环

两白面/共用页头/外屏状态换行保持account-security-native-v2确认结构，设备与恢复沿原身份控制器。Identity保留不确定注销经boot重读的原用户意图，确认已注销后显示结果；普通公共页面的锁定提示仍按原范围隐藏。Ledger自动读取按授权scope/资料库/账户/原币/报表版本限一次，失败保留错误和原手动重试，不改金融写者。

当前IdentityFinanceFailure29/29、账号六浏览器场景、原账户录入浏览器与TS通过；Native两屏各28步实际展开/物理返回/设备/恢复/设置/个人中心返回通过。两张当前Native单图：[内屏](../.runtime/ui-implementation-20261014/native-account-security-return-inner.png)、[外屏](../.runtime/ui-implementation-20261014/native-account-security-return-outer.png)。成员注销/撤销及金融值仅隔离浏览器，Native未做私人写入。

## 2026-10-20 基金详情净值与来源

`FundHoldingNavDetails` 复用共用标题、字段、表单动作和折叠说明；净值读取归 `fundSummaryRead`，绑定原owner/组/币种/双时点/来源ID，只显示原值，不重新计算市值或收益。披露与估算时间分别呈现，无法来源核实的类型/QDII交易日时滞保留未知。内双列/外单列，详情内部不新增带边框卡片。

来源沿原 `FundValuationSources` 以groupId过滤呈现，不改原范围/报告对象。`useWorkspaceSourceReading`拥有阅读/返回/焦点/滚动和系统Back，范围/币种变更清旧阅读；原持仓→计算订单闭环保持。10读合同、三宽12场景、原收益3场景和TS通过；Native只证明保护态外壳与当前包，不冒称私人资产正值验收。

## 2026-10-20 购买渠道与原账户/订单闭环

确认稿八行中后三行支付宝购买渠道的真实缺口已补齐：保留五旧平台字符串/旧账户/配置原字节，新增owner绑定不可变机构登记（迁移70只追加表）。销售渠道与基金管理人分开；新渠道+独立账户/配置沿原写者同事务，明确确认、失败回滚、重放不重复建账户；已有同名渠道提示复用，标识不同不合并。原平台管理表单支持新增/重用渠道，回读名称/类型/身份不一致不清草稿。持仓筛选和详情读取登记名，内置五渠道显示直销，不展示新渠道内部英文标识。八参考行只在隔离测试，不写当前AVD或实际持仓。

core旧格式/新渠道合同1项红→绿；加密存储2项通过，含旧字节、原子回滚/重放/owner隔离、原声明归档→申购候选→独立确认→持仓投影、停用导入保留持仓。前端读取合同3、新三宽6状态浏览器18（八行逐条详情/返回、支付宝筛选3行、丢回包/串身份/重复渠道/只读）、旧平台配置9/订单9/持仓6/收益3、TS通过。离线Android构建exit0；包内SO四个新协议/登记/重放标记均在，SHA与构建B551…一致。当前Debug QA包890f3f4d92e6cf06…已后台保数据更新。Native内19/外22步三来源、更多→平台管理→原账号入口→返回基金通过，原生安全上下文/randomUUID能力只读核对通过；不冒称Native私人渠道写入或真实库迁移验收。87安装即时文件SHA同/首装保持，最终76保护SHA、原3草稿2自选及空checkpoint保持。App后台内屏研究，9550撤销。

完整目标仍未完成。接续核对基金详情所需类型、净值可信度/QDII时滞与币种来源，再按确认稿逐页收口；没有来源的值保持未知，不从名称猜管理人、类型或实际持仓。完整回归仍待收口，IdentityFinanceFailure27项9过18失败未本批重跑；本批专项不替代全套验收。正式用户金融库迁移、主设备、真实服务、签名发布均未执行。

## 2026-10-20 基金收益来源

基金收益来源页沿原三类收益链落实共用布局：FundProfitSourcesView使用共用标题、指标、字段、折叠来源和操作行；按基金显示最新/持有/累计收益及六项计算组成，单基金同原币不重复范围汇总，长口径和来源指纹折叠。计算订单沿原group/估值指纹/双时点请求，返回原按钮、滚动与统计范围；精确金额、币种、未知、遮挡、分红与再投资口径不变。

FundProfit原浏览器扩到842/412/320三宽，通过收益汇总/持仓/FX缺口/估算净值/再投资/最新期间/遮挡/订单20条分页/返回；修正旧5列表格与旧105px标题检查，保留原金额和业务断言。fundSummaryRead原合同7项、TS通过；源码核实SummaryRead原本已附summary_fund_performance并沿fund_performance重放同Report/cursor，文档“尚缺三类收益完整接线”为旧状态，本批未重写或新增收益引擎。离线构建exit0，当前Debug QA包c3cb93d64aa8dbda…后台保数据更新。Native内19/外22步三资产来源、基金更多来源入口→原账号页→返回基金及资料核对通过，逐张查看内外屏；Native仅受保护状态，收益正值与新来源明细为隔离浏览器原组件证据。86安装即时文件SHA同/首装保持，最终76保护SHA、3草稿2自选和空checkpoint保持；App后台内屏研究，9550撤销。

完整目标仍未完成。八条参考基金/渠道与原订单映射已由后续机构登记增量验证，当前继续确认稿逐页最终匹配和未闭合业务；IdentityFinanceFailure当前27项9过/18失败未本批重跑，不用本批专项通过覆盖完整回归。

## 2026-10-20 投资终端与锁定状态

投资终端读取范围、持仓列表/详情与本地来源归档改为共用白面/字段/折叠来源；详情返回恢复原行、焦点与滚动；切换账户/参数/版本隔离旧响应。原terminal与market_file请求、精确小数、原始文件字节及只读边界不变。归档权限说明与提交按钮分行，外屏提交全宽44px；Native发现未解锁分支仍用旧访客表格后，GuestWorkspace的holdings分支改为账户与持仓/来源与对账两块，沿原验证回调。

TerminalLayout浏览器三宽×可写/只读6场景及三宽锁定3场景共9项、terminalRead原合同2项、TS通过。最终离线构建exit0，Debug QA包8632763e87c93e0c…后台保数据更新。Native内10步/外13步实际进入终端并返回来源全部功能，通过后分别查看两张单图；正值读取/归档仅为真实组件的隔离浏览器验证，不是Native私人金融正值验收。AVD原进程已退出，核原ini及D盘userdata后无窗口/无快照重开；正常锁屏场景使用既有隔离QA输入一次恢复，不改安全设置/不清数据，冷启前后76保护SHA保持。最终安装84文件即时前后同/首装时间保持，76保护SHA、原3草稿2自选及空checkpoint保持。App后台内屏研究，9550撤销。

2026-10-20接续：投资终端及共用资产保护状态已收口本批布局：读取范围、持仓详情/返回与来源归档沿共用组件；访客只保留原验证私人资料入口，不再追加系统保护面板。已登录系统锁定、财务权限未就绪、隐私遮挡分阶段呈现，同一时刻不堆叠旧提示卡；保护卡灰白/普通圆角/外屏44px，验证方式与系统安全设置折叠。打开账户设置、打开隐私设置分别直达原账号与隐私页面，原原生验证、generation/lease、账本与归档写者不变。

真实InvestmentWorkspace父级浏览器三宽七状态21场景、AssetAccess原验证交互8/8、TS通过；首次7/8唯一失败为旧AI许可文案断言，核现有字段显示后只改断言，锁前/锁后无写入检查保留。终端上一批浏览器9/原合同2证据复用。离线构建exit0，当前Debug QA包03d73468d75d2b29…已后台同包保数据更新；Native内15/外18步实际终端→原账号入口→返回终端→来源全部功能→研究，通过且逐张查看内外PNG。Native只覆盖访客受保护状态，已登录验证/取消/失败/隐私状态为隔离浏览器原组件证据，不冒称Native私人金融正值验收。85安装即时文件SHA同/首装时间保持，最终76保护SHA、原3草稿2自选及空checkpoint保持；App后台内屏研究，9550撤销。

完整目标仍未完成。三类基金收益原链已核实存在，最新批次见本文件最上方；剩余八条渠道映射、确认页逐页最终匹配与完整回归仍欠。IdentityFinanceFailure当前27项9过/18失败未本批重跑；不能用本批专项通过覆盖。

## 2026-10-19 资产持仓共用外屏卡片

资产持仓外屏共用卡片：基金/券商名称入口与详情箭头均至少44px；详情箭头以整张卡片定位到名称行右侧，名称预留52px，避免跟随最后一个金额格落到卡片中间；基金管理平台与筛选同为44px。共用workspace-holdings.css拥有外屏几何，内屏确认表格和原精确金额/来源不变。BrokerHolding三宽两券商6场景、FundHolding三宽遮挡/非遮挡6场景及AssetMore12场景通过；同名持仓、精确小数、遮挡、失败保留、详情及订单来源返回沿原流程。离线构建exit0；最终Debug包1d8a0cc532605d52…已后台保数据更新。Native两屏各26步检查三来源外壳及更多三分析/系统Back，初次内屏旧检查写死105px失败，核WorkspacePageHeading现行clamp(72px,8.04vw,105px)后修正检查，未改回旧布局；两屏重验通过。原生只证明受保护空态与导航，持仓正值/新箭头只在隔离浏览器验证，未解锁或注入私人资产。86安装即时文件SHA同/首装保持，76保护SHA及3草稿2自选/空checkpoint保持，App后台内屏研究，9550撤销。asset-holding-touch-verification.json汇总。完整目标未完成；下一项按13张确认稿及未出图映射收口真正缺失的整页与入口，不重复重做已通过模块。

源码：workspace-holdings.css、fund-assets-confirmed.css；原BrokerHoldingLayout.browser.mjs/FundHoldingLayout.browser.mjs补触控边界与名称不重叠检查，原精确小数/遮挡/失败保留/返回不删减。详情箭头以tr为定位容器，首行与其他行同样为名称留空；未新增金融写者或替代账本。

## 2026-10-19 自选四页签共用表头与外屏操作

自选行情/盈利预期/每股现金/综合复核共用表格上距、名称列38%、行高和标题字号；说明移至列表后，避免切页表头下移（先复现确认稿宽32.42px差异再修复）。指标口径展开复用WorkspaceDisclosureSummary；外屏添加/管理/关注笔记由30/32px补到至少44px。未知值、基金适用性、原读取/筛选/详情入口保持。四宽1306/842/412/320的12条原指标→对应详情→返回、顶部几何/表头位置/原自选保真通过，TS/离线构建exit0。后台AVD最终Debug包9cdb0c9214d24f2c…，内外各28步实际切四页签、三指标详情/物理Back及概览返回通过；标题/工具栏/页签与内屏表头不移，外屏三动作至少44px；内屏行情、指标内外单图分别查看。86文件安装即时前后同/首装保持，76保护SHA及3草稿2自选/空checkpoint保持；App后台内屏研究，9550已撤销。watch-whole-layout-verification.json汇总。行情和部分指标可靠来源仍欠接入，未知不补零；全确认稿逐页最终匹配/全状态仍未完成。下一项沿资产两模块确认稿继续检查整页布局与原业务返回，不扩展AI新链。

源码：WatchlistIndicatorView.tsx、watchlist-confirmed.css、watchlist-indicator.css；几何变量由WatchlistPageView外壳唯一提供，指标名称/代码沿共用CompanyName样式，不再单独覆盖。新增验证并入原WatchlistIndicators.browser.mjs，未新增业务入口或写者。

## 2026-10-19 首页整页与Android指标基线

首页整页继续匹配确认稿：内屏左右分区收紧间隔，并为今日研究预留两条记录高度；空态操作固定32/44px、常规字重和灰底，避免继承全局大按钮。实际Native发现中文与VIX/VXN字体回退导致数值错位，统一名称行高后两屏五项数值相对偏移一致。确认稿1306、842、412、320四宽首页→波动→来源→返回及空态/基线检查通过，原研究记录三宽读取/来源隔离/返回通过。TS/离线构建通过，后台隔离AVD已保数据更新为6912b66c0b5dbd2e… Debug包；前一版两屏各25步实际点击/来源/系统及页签返回通过，最终版两屏各5步核基线、共用分区和原资料，最终两张单图分别查看。84文件即时前后同/首次安装保持，76保护SHA、3草稿2自选及空checkpoint保持。App后台内屏研究，9550已撤销。home-whole-page-verification.json汇总。市场布局沿原确认结构，真实行情/趋势尚欠接入；本批不称市场功能或全软件全部界面完成。下一项继续确认稿逐页布局收口，暂不扩展普通AI执行。

源码：home-confirmed.css；行为回归：HomeMarketShortcut.browser.mjs（四宽）及HomeResearchRecords.browser.mjs（三宽）；证据：.runtime/ui-implementation-20261014/home-whole-page-verification.json。空态缺少记录不补示例，既有英文原记录保持原字节。

2026-10-17。以MC-19当前确认稿为视觉基线；此表规定共用职责，不改变功能入口、账本、来源和账号保护。布局先落实，再补功能。局部检查不代表全软件验收。

| 分类 | 页面范围 | 共用实现与边界 |
|---|---|---|
| 应用外壳 | 首页、市场、自选、研究四页签、资产三来源 | `confirmed-layout.css`画布/面板令牌，`confirmed-chrome.css`品牌、搜索、通知与底部导航。业务页不得重定义品牌栏或底部导航尺寸。 |
| 主模块标题 | 研究四分类、市场、自选、已登录资产保护态 | `WorkspaceModuleHeading`拥有标题字阶/行高及与分类的间隔；研究保留上下排列，市场内横外纵，自选只有模块标题。资产金额摘要、二级返回标题属于不同类别，不强加同一结构。 |
| 模块标题和一级分类 | 研究、估值、机会观察、日志与会议 | `ResearchPageHeading`唯一标题/分类结构，分类复用`WorkspaceSectionTabs`；同一屏幕宽度下标题、页签及每个按键的位置、尺寸一致。估值保留确认稿的上下两模块，不改成列表。 |
| 分类与筛选 | 市场、自选、证券详情、资产业务、研究列表 | `WorkspaceSectionTabs`；`WorkspaceListFilters`仅负责键值映射。选中加粗预留宽度；长标签自然换行，不因选中重新换行。外屏使用此组件的按钮至少44px、分类组16px普通圆角，单项选中仍灰色胶囊；共用优先级覆盖各页旧26/32px及999px组轮廓。内屏横向布局、外屏按可用空间分行，不拉伸整张画布。 |
| 列表控制与内容 | 公司研究、机会观察、日志与会议、市场事件与产业观察及其他同类列表 | `WorkspaceListToolbar/Query/Empty`统一控件高度、间距、搜索框、空态；域组件拥有字段和列宽。对象/分类、操作、搜索各有固定语义区域，不能把加载文字插到标题与工具栏之间。读取中与空态占同一内容槽；已有记录读取中仍保留。不同页所需工具行数量不同，不靠任意大块空白硬凑相同内容高度。 |
| 业务概览 | 首页、行情、自选指标、基金、券商、资产分析、盈利预期、现金质量 | 各自确认的两模块/表格/图表结构；统一画布间距与面板内距。内容变化不得反向控制品牌栏或导航尺寸。财务未知值保留未知，不用示例填满画面。 |
| 阅读与来源 | 公司研究正文、原文、证据、日志/复盘/会议、估值版本、行情来源、基金订单、证券详情 | `WorkspaceSectionHeading`返回标题、`WorkspaceRecordFields`来源字段、`workspace-version-navigation`版本区。内屏字段两列、外屏一列；原件/元数据默认折叠。阅读与编辑不混排，长内容正常纵向滚动。 |
| 编辑与确认 | 研究资料、估值假设、日志、复盘、基金业务、账户期初与事件及同类表单 | `WorkspaceFormSection/Actions`与`workspace-form-layout`；字段、操作组使用共享尺寸。保留挂载的草稿、校验和确认流程，切换布局不能重新初始化业务状态。 |
| 草稿退出确认 | 当前InvestmentWorkspace退出保护；同类确认框复用 | `WorkspaceConfirmDialog`原生模态层、统一白底/普通圆角/灰底操作、48px触屏、焦点循环与取消后恢复。原写者、回执与破坏性确认由调用方拥有；不套用选择菜单或全页来源阅读。 |
| 平台、账户与来源配置 | 资产基金的本地平台配置、账户授权、声明预览及历史 | `FundPlatformStatus`只呈现原视图；配置/归档接`WorkspaceFormSection/Actions`，声明接`WorkspaceRecordFields`。内双列/外单列，标识折叠；配置不表示连接，归档不表示确认。原写入/精确核对/草稿替换由FundPanel拥有。 |
| 二级设置 | 个人中心、设置、账号与安全、外观、同步、通知、备份、提醒、任务 | `WorkspacePageHeading`与`secondary-workspace-*`外壳；按确认稿隐藏主品牌栏/底部导航。不得与一级页强行同壳，返回来源页与阅读位置。普通页面不增加账号门禁，私人资产保护保留。 |
| 弹层 | 选择器、菜单、更多、确认框 | 共用研究选择器及弹层规范；灰底、按压、焦点和阴影按真实轮廓裁切，不出现圆角之外的矩形高亮。 |

## 2026-10-19 AI设置与报表口径

AI使用许可/模型服务设置与报表口径继续按共用设置模块落地。AiPermissionSettingsView只呈现原guest/blocked/ready/允许状态，沿原saveAiExecution及禁用/错误/回执，不新增身份许可。服务配置保留项目MC-17职责、原服务商/端点/实际模型/密码输入和唯一保存/未知回执重读；路由与风险组、逐职责白卡用共用内距/圆角，服务按钮去旧橙底，恢复定义的长标识收进详情，不改原字节或新增模型调用。报表口径加共用标题及简洁显示范围说明，原币种草稿、冲突/放弃/保存回执与完整feature_review映射保持。原AiServiceConfiguration16项通过；AiSettingsLayout扩至842/412/320、开启/只读6场景，核字段38/44、密码空回显、灰底动作、保留同DOM模型草稿、准确元数据保存/其他职责保持、错误回执后仅显式重读无重发；原Identity两屏币种/AI/隐私四次偏好保存及原review map通过。TS/离线构建通过。后台AVD当前Debug包a969091244933375…，仅访客AI页内外各15步：共用18/16标题、无私人控件/服务表单、按钮与物理Back回目录原位置/焦点、设置/个人返回通过；两屏实际单图分别查看。模型参数/允许与只读正值及币种保存图只属隔离浏览器；没有打开Native私人AI配置、读取/写密钥、调用模型或保存报表偏好。86 owner即时安装前后同/首装保持，76保护SHA及原3草稿2自选/空checkpoint保持，无新业务事实或宿主置前；App后台内屏研究、9550撤销。ai-currency-settings-verification.json汇总。真实普通AI执行及候选/可靠金融来源、全页面全状态最终视觉匹配仍欠，完整目标未完成。下一主线核对普通研究/AI入口与现有普通域合同的剩余闭环，继续保留账户/资产/凭据边界；不得以访客静态说明冒称真实AI接通。

## 2026-10-19 外观、通知、关于与共用设置目录返回

外观、通知、关于三页复用WorkspaceContentHeading及surface-pad/radius/canvas-gap，移除旧20px标题和21/27px内距配方。外观选项保留七色/密度/涨跌色及原本机偏好保存、失败保留和恢复默认；通知用WorkspaceRecordFields/原权限状态，提醒与任务入口沿原回调，原会话调度/授权未改。关于改产品/版本/开发者字段，内屏两列信息卡及全宽开发者、外屏单列，源码提交/源码状态折叠，保留真实未配置仓库及只读诊断，不造链接或联网。共用设置目录返回缺少焦点先红；现从实际index触发点保存owner/组ID/位置，目录重建后按稳定data-settings-entry恢复，通知下钻期间保留来源，DOM提交后无滚动聚焦；原来源/备份特殊返回优先保持。三宽整页外观实际保存/失败/重置、选项几何、通知下钻/目录焦点、关于折叠与只读诊断通过；原会话通知两屏访客/成员4场景及来源隐私3场景回归通过，TS/离线构建通过。后台AVD当前Debug包bf7bd06d9457bc1e…；内屏外观/通知及两层返回前23步已通过，个人页About入口被QA底部导航可见性误判中断，随后读取实际画面定位为底层导航被个人页遮挡，QA helper改只读命中核对，并接续10步About/诊断/返回；外屏完整33步单轮通过。不是内屏完整33步单轮绿，分段日志与About收据共同保留。三页内外六张实际单图分别查看，未切换Native外观或启用通知；偏好正值写入仅隔离浏览器。85 owner即时安装前后同/首装保持，76保护SHA及原3草稿2自选/空checkpoint保持，无新业务事实/凭据/宿主置前。App后台内屏研究、9550撤销；settings-presentation-pages-verification.json汇总。全界面全状态最终匹配、普通AI执行及候选、可靠金融来源等仍欠，完整目标未完成。下一主线继续剩余AI配置等设置布局，先在隔离源中检查、保留真实凭据边界，不以简单空态代替完整实现。

## 2026-10-19 首页管理自选与管理布局

首页“管理自选”现经共享homeShortcutEntry/Origin直接进入自选行情管理态，从实际触发按钮按owner/普通来源保存位置和焦点；普通市场/自选底部入口保留自身状态，未增加常驻入口。管理区用WorkspaceContentHeading统一标题、说明、刷新及单行搜索；移出操作改中性灰底、同轮廓反馈和危险文字。实际浏览器图发现表单标签样式把搜索图标和输入分成两行、形成双胶囊，已明确覆盖flex方向/透明输入，并加布局断言。外屏44px操作、内18/外16内容标题，原添加表单/未保存输入/筛选和唯一setFollowed写者保留；进入管理只选择行情/列表，不清草稿或改声明。三宽整页入口/管理/刷新/个股系统返回/首页系统和底部返回/原筛选草稿保持通过；共享首页波动入口三宽回归通过；原自选/筛选13项通过，旧首页开发计数文案与过时管理按钮断言迁移为实际行/身份、访客资产区域隔离和原移出写者断言。TS/离线构建通过。当前后台AVD Debug包8948c51a4902077b…，内842×641/外412×732各24步实际首页管理入口、刷新读取、个股/两层Back、完成管理/底部入口状态、原位置/焦点保持通过；两张管理实际单图分别查看。84 owner文件即时安装前后同/首次安装保持，76保护SHA和原3草稿2自选/空checkpoint保持，无新业务事实写入/宿主置前。App后台内屏研究、9550撤销，home-watchlist-management-verification.json汇总。Native未添加/移出证券或输入新草稿；添加/移出失败及草稿正值保持是隔离行为/浏览器证据。上一批home-market-shortcut-verification.json证据继续适用；全页面全状态视觉收口、普通AI执行及候选、可靠金融来源等完整目标仍欠。下一主线核对剩余设置/AI配置页面共用布局与返回，保留凭据读取边界，不把无金融源的模拟器空态称正值金融验收。

## 2026-10-19 首页波动入口与返回

首页按home-native-v1核对两列配对与外屏纵排，本批保留其布局、原报价未知值和原记录。修复首页“波动环境”仅导航市场而沿用旧分类的问题：实际触发按钮经MobileHome传入工作区，按owner/普通来源捕获首页位置和焦点，以独立entry revision选择波动环境。原市场内来源Back优先30、首页来源Back15；按钮底部首页或系统返回恢复原首页按钮/位置，不新增常驻入口。普通底部市场入口仍保留自身分类。Native首轮又发现从来源返回后再进快捷入口复用185px旧滚动、分类被遮；浏览器补断言先红，现同时重置该次市场阅读书签，保留其他入口的普通阅读状态。三宽完整首页→其他市场分类→快捷入口→来源→两次返回/底部返回/重复进入及原市场两屏来源回归通过；TS/离线构建通过。最终后台隔离AVD Debug包1c24bdda164cb342…，内842×641/外412×732各25步真实点击、物理Back、重复入口顶部、分类保留、首页几何/位置/焦点通过；首页和波动页内外四张实际单图分别查看。87文件即时更新前后同、首装保持，76保护SHA及原3草稿2自选/空checkpoint保持，无新业务事实写入、无凭据或宿主置前。App后台内屏研究、9550撤销；home-market-shortcut-verification.json汇总。此批是首页快捷入口和原布局/返回核对，并非重新设计首页或全应用完成；行情可靠来源、普通AI执行/候选及所有页面全状态收口仍欠。研究筛选上一批证据research-index-filter-verification.json继续适用。下一主线继续自选/首页管理入口和相关确认页的整页核差与真实返回。

## 2026-10-19 研究目录筛选与稳定布局

研究目录按确认稿保留公司/基金、操作栏、五列目录和最近记录两模块。原筛选在表格前插入搜索行导致整页移动，关闭又隐藏生效关键词；现ResearchIndexFilter复用原query/onQuery，在纯白普通圆角原生dialog浮层中输入、清除和完成，选中标记不改按钮宽度，不新增常驻入口。浮层随visualViewport/软键盘/滚动避让、48px操作，Esc/外点/按钮和Android Back关闭，preventScroll回原触发点；原索引查询/读取/失败保留与研究记录字节未改。扩充原ResearchDirectoryRefresh三宽检查：开关几何、实际过滤与清除、关键词保留/生效标记、焦点与Back、边界通过；原详情两屏返回、TS和离线构建通过。原生搜索输入会先消费Esc的实际问题已补显式处理，不放宽断言。当前后台AVD包97a0422913519cdd… Debug，Native内外各16步真实输入/完成/重开/清除/系统Back通过；软键盘压缩视口时浮层实际在界内，两张单图分别查看。86 owner文件即时安装前后同，76保护SHA及原3草稿/2自选/空checkpoint保持；无新业务事实写入/凭据/宿主置前。App后台内屏研究、9550撤销。research-index-filter-verification.json汇总。前序数据与同步/隐私布局及来源/备份返回证据source-privacy-pages-verification.json继续适用。此批仅研究目录筛选交互与布局稳定，不称整页全部状态或全软件最终视觉确认；全页面/全状态收口、普通AI执行及候选、可靠金融来源仍欠。下一步继续以完整页面对照确认稿核差，不重跑未改的已绿全集。

## 2026-10-19 数据与同步、隐私与授权页面组

数据与同步、隐私与授权已复用共用内容标题、卡片内距/圆角/间距；访客隐私页无私人操作控件，普通四模块无需账号与资产解锁。已归档来源打开定位标题，按钮/Android Back恢复数据与同步原滚动及实际触发点焦点；备份子页返回数据与同步，不再跳设置索引。原来源读取、隐私保存/失败/回执不符及草稿保护保持。三宽3组整页浏览器、原隐私4项交互、原来源两屏回归、已登录隐私两屏隔离布局及TS/离线构建通过。当前后台AVD Debug包c7cb8a24e573b188…，Native内外各31步通过，两页四张实际图分别查看；76保护SHA、原3草稿/2自选/空checkpoint保持。无新业务写入或宿主置前；App后台内屏研究、9550撤销。Native本批仅访客页面/导航，未读取凭据、开启私人资料、保存隐私或恢复备份；正值私人状态只属隔离浏览器证据。实际同步状态未提供，未显示虚构已连接状态。source-privacy-pages-verification.json汇总。整体目标尚未完成：全页面/全状态视觉收口、普通AI执行及候选、可靠金融来源等仍欠；下一步按完整页面收敛确认稿匹配，停止零散布局补丁和无新增风险的重复验证。

## 2026-10-19 数据备份、监测与任务页面组

WorkspaceContentHeading统一三个页面及规则编辑的内容标题、图标与说明，内18/外16；监测卡片复用surface-pad/radius/canvas-gap，入口说明精简但来源未知状态保留。OrdinaryBackupSummary分四项主计数/可展开其余统计，明确0与旧备份缺项；原创建、预检取消和确认回调不变。规则页真实图发现打开停在中段，补真实触发点/namespace-source滚动书签、DOM提交后的入场定位；按钮/物理Android Back先关编辑并恢复来源焦点/滚动，保持挂载的规则/理由草稿，隐藏页面不消费Back。16项交互、三宽3组浏览器（412正值草稿两种返回保留）、原任务7场景及TS/构建通过。最终包b980e16ccf0e245a…；Native内外各26步三页/规则入场与真实返回通过，三页六单图分别查看、76保护SHA保持。当前原草稿阻止备份/切换，未清理草稿；Native只读状态/导航，未选择文件或恢复/写规则/运行任务，正值预检取消与写入边界限隔离UI证据。maintenance-pages-verification.json汇总，完整目标未完成。

## 2026-10-19 决策快照、历史阅读与原保存表单

Reader日志章节、编辑历史、档案统一ResearchDecisionHistory/Body，摘要按真实阶段/recorded_ms/原版本显示，原始记录折叠。引用严格匹配原ID/完整范围/记录人/冻结指纹，错误或缺失不替换最新版本；执行依据仅匹配同scope公共事实的原指纹。打开原版本/来源后可关闭，完整字节/标识保留。私人快照表单沿原理由/阶段/上下文/复选框及唯一research_decision回调，用共用字段/操作尺寸，普通研究/只读不新增保存入口。内屏摘要半宽缺陷经实际图发现，补全宽容器并由断言红绿证明；内双列外单列。7项检查、三宽4阅读/档案/表单场景及原App关联返回3通过。最终包56112d679f500df9…，Native内外各28步仅现有公开历史空态/真实日志读回及返回；没有私人正值资料注入或新快照保存。76保护SHA保持，明细及保存正值仅隔离DTO和原回调证据，未知提交恢复未专项验证。汇总research-decision-history-verification.json；完整目标未完成。

## 2026-10-19 研究编辑整页：资料、对照与发布审阅

原文→证据→候选沿原组件和稳定key，保存/准备/发布/回执恢复不迁移写者。WorkspaceDisclosureSummary统一主分组/三个资料表单箭头，仍由原details拥有展开状态；灰底与触控轮廓一致。对照字段/版本内双列外单列；ResearchPublicationReview显示拟发布版本、理由、时间，复用ResearchFactReview读候选与按原指纹核对证据，明确未发布，完整预览/正式版/证据集合记录折叠。10项检查/3宽浏览器及Native内外各28步通过；最终包693f91a4150a9c70…，76保护SHA保持，无新业务事实。Native未发布新资料；发布成功/异常及预览证据来自原DTO和原调用链隔离回放。原全DOM计数测试改为实际进入编辑、分别精确断言阅读层/编辑层各2正式来源，单次提交/双版本引用保持。汇总research-editing-review-verification.json。剩余决策快照/只读历史及全软件全状态继续，不称整套完成。

## 2026-10-19 研究档案分类与共用阅读

ResearchArchiveList按原文/证据/候选/正式版本/决策/其他保留全部事实，主行中文分类、标题及时间，长标识/完整记录折叠。原文证据及正式版本沿原阅读器和冻结来源，候选Reader/档案共用ResearchCandidateBody，档案不重复标题，也不把历史候选一律称待发布。默认不挂载正文，展开/关闭跟随同圆角灰底，内外40/44px触控。最终包5460804729a9925d…，三宽浏览器、原Reader/TS/构建及Native内外各25步通过；原资料76SHA保持。完整事实与最终截图见research-archive-list-verification.json。正式发布类Native未覆盖，整体目标未完成。

## 2026-10-18 两个公司指标布局与提醒设置完整返回

包`aad559fb42607f46…`。盈利汇总约95px，现金主历史帧112px；响应字号/间距保留4项预期、6项现金字段与完整原历史/来源。移除现金标题Y偏移。旧`approved-pages.css`高特异度覆盖曾让Native个股外壳变20px内距/16px圆角；仅降旧后备特异度后，最终恢复共用16/14。浏览器真实自选包装与Native均有红绿证据。

提醒设置沿FinancialSourceActions→SecurityOverview→OrdinaryWatchlist→原指标监测。监测→后台任务→监测→原指标，或系统Back，恢复同owner/namespace/source的原证券/指标/滚动/焦点。Native还发现离开自选时列表书签被清除；现仅对这次合法往返保留，换范围/真正离开仍清理，最后回列表原行焦点也恢复。不新增规则或金融写者。

现金6、预期原控制器录入10、证券15、提醒三宽、原列表阅读三宽及TS通过；最终离线构建exit0，Native内外各38步原来源/监测/任务/指标/列表完整返回通过，4张指标图实际查看。87即时owner/首装、76保护SHA及原3草稿/2自选/空checkpoint保持。`financial-page-verification.json`、`financial-page-owner-check.json`汇总。

独立预览：[盈利内屏](../.runtime/ui-implementation-20261014/native-financial-page-earnings-inner.png)、[盈利外屏](../.runtime/ui-implementation-20261014/native-financial-page-earnings-outer.png)、[现金内屏](../.runtime/ui-implementation-20261014/native-financial-page-cash-inner.png)、[现金外屏](../.runtime/ui-implementation-20261014/native-financial-page-cash-outer.png)。Native仍缺财报/预期来源，非空数值和录入只沿隔离原控制器/Runtime证据，不称实际来源接通。继续下表其余页面细查与入口覆盖，整体未完成。

## 2026-10-19 历史引用和冻结来源共用阅读模块

ResearchStudySources与ResearchPublicationSources共用SourceGroup/SourceItem及原ResearchDocumentBody。默认一行摘要显示分支/版本、引用数量和待核对，普通圆角中性灰及明确展开箭头；移除重复长题名和Thesis界面术语。证据正文先读，原文按需展开，标识/指纹/提取版本/精确页段与原件信息保留于技术折叠；其他文档阅读器默认顺序保持。折叠初始不挂载正文，不发归档读取；不翻译或覆盖原始档案文本。

旧scope/冻结指纹守卫保持。逐条派生引用核对原件SHA，补多条引用共享原件时的反例，避免另一条有效引用借出其原件。源码不改变存储、写者或发布规则。来源、冻结版与Reader3合同通过；三宽浏览器3覆盖历史与冻结引用、实际证据和原文逐字一致、完整指纹、元数据、展开/关闭位置及无业务写入；旧问题/日志3、阅读36和TS通过。

当前包d604607ce6afd797…，内外各23步Native实际历史来源、证据、原文、完整校验、折叠及原阅读/目录返回通过。四图分别查看：[内屏摘要](../.runtime/ui-implementation-20261014/native-research-source-collapsed-final-inner.png)、[外屏摘要](../.runtime/ui-implementation-20261014/native-research-source-collapsed-final-outer.png)、[内屏原文](../.runtime/ui-implementation-20261014/native-research-source-original-final-inner.png)、[外屏原文](../.runtime/ui-implementation-20261014/native-research-source-original-final-outer.png)。76保护SHA、原草稿/自选/checkpoint保持，App后台内屏研究。research-source-reading-verification.json汇总。Native当前研究无正式发布版，冻结版阅读仅原事实合同/浏览器证据，不扩称Native。下一项整理原文/证据/候选档案一览的内部字段与重复展开层，完整目标未完成。

## 2026-10-19 问题表单与普通关联日志去向

问题定位原ResearchQuestions composer，恢复来源只读时定位问题列表；普通日志改接原JournalPageWorkspace，私人仍复用其原关联区域。正文/日期分开，已知来源类型中文，标识/完整时间/原来源折叠，动作复用WorkspaceFormActions；原控制器和唯一写者不变。Native截图发现表单标题被品牌栏遮住，已按可见顶缘+16px修正，三宽先红后绿。

普通日志按catalog+instrument筛选，不冒称同Thesis精确关联。来源复用自选笔记owner/namespace/source记录，返回恢复原页签/滚动/真实按钮；手动离开与换范围清除旧来源，现有草稿不卸载。完整App三宽3场景、正常/只读同异无证券6、旧笔记3、触屏36/阅读36、问题与Reader4、TS和离线构建通过。本批采集包c862692c0c58df7a…（当前包见PROJECT_STATUS）；内外各31步实际问题定位、原日志非空读取/记录/列表/来源返回，共用标题不跳。76保护SHA及原草稿/自选/checkpoint保持，App后台内屏研究。只读和问题新写入/失联核对仅组件/浏览器证据。

四图分别查看：[问题内屏](../.runtime/ui-implementation-20261014/native-research-question-destination-final-inner.png)、[问题外屏](../.runtime/ui-implementation-20261014/native-research-question-destination-final-outer.png)、[关联日志内屏](../.runtime/ui-implementation-20261014/native-research-related-journal-final-inner.png)、[关联日志外屏](../.runtime/ui-implementation-20261014/native-research-related-journal-final-outer.png)。research-destinations-verification.json汇总。编辑层引用来源仍重复长题名且含Thesis术语，下一项统一来源摘要/元数据，保留原证据。完整目标未完成。

## 2026-10-18 研究阅读与编辑的触屏返回

读取原研究后，“问题”“日志”和页头传递实际点击按钮；不依赖触屏浏览器是否自动给按钮焦点。原rAF回调可能早于系统Back触发的React显示提交，恢复改在useLayoutEffect内，按storage/owner/catalog/证券/Thesis/分支核对。普通可见编辑层Back40先回阅读；待确认与选择层仍优先，隐藏页面不抢返回。原编辑器仍挂载，未增加写者、丢弃动作或修改源记录。

阅读操作和页头动作统一中性灰胶囊/黑灰文字/轮廓内焦点，外屏44px；只读问题/日志明确“查看”。三宽正常/只读36条触屏往返、原阅读36布局/加载失败保留/原表单检查、相邻5测试及TS通过。最终离线构建和后台同包更新通过，本批采集包9a9a9b95db3efb7e…（当前包见PROJECT_STATUS）。Native内外各23步，三个进入点返回保持原页签/滚动/实际按钮，之后回目录；76保护SHA及原草稿/自选/checkpoint保持。只读场景为浏览器证据，未注入Native来源或新记录。

四张图分别查看：[问题内屏](../.runtime/ui-implementation-20261014/native-research-touch-5-inner.png)、[问题外屏](../.runtime/ui-implementation-20261014/native-research-touch-5-outer.png)、[日志内屏](../.runtime/ui-implementation-20261014/native-research-touch-6-inner.png)、[日志外屏](../.runtime/ui-implementation-20261014/native-research-touch-6-outer.png)。截图内英文标题为原测试档案内容，不翻译/覆盖已存原文。research-touch-verification.json汇总；下一项仍需把“问题/日志”的共享编辑入口定位到相应内容，不把此次返回修复称完整研究流程交付。

## 2026-10-18 研究AI任务记录沿普通领域读取

研究原“AI任务记录”现进入独立ai-records二级页，不再进入N02后台任务。复用WorkspacePageHeading、secondary-workspace-content、AiTaskRecords及原secondaryTrail；列表/详情/来源两级返回、范围换入隔离、失败保留与重启后返回研究均有定向证据。公共读取通过原Store只读来源和原AI事实重放，不挪用私人库；旧源缺AI表为实际空记录，不创建文件。严格可选DDL与原备份审计支持有记录的只读恢复，不新增任务写者。

实际Native发现读取按钮继承旧橙底，已修正共享AI历史按钮中性灰胶囊、黑灰字/灰色空态，焦点/按压跟随轮廓。842/412两屏最终各15步，两次进入/按钮与系统返回及表面/无溢出通过；两张主图分别查看：[内屏](../.runtime/ui-implementation-20261014/native-ordinary-ai-final-inner.png)、[外屏](../.runtime/ui-implementation-20261014/native-ordinary-ai-final-outer.png)。本批采集包a40318b178e3010d…（当前包见PROJECT_STATUS），76保护SHA及草稿/自选/checkpoint保持，App后台内屏研究。完整证据ordinary-ai-verification.json。

非空任务详情、失败保留、完整范围验证和备份恢复由隔离原事实/Runtime/三宽浏览器证明；Native仅现存无任务状态。不称S07创建、模型外部执行、候选处理、复核包或完整N03已完成。13页确认图表仍保留各自原包证据，不因本次更新冒称所有旧截图来自当前包。

## 2026-10-18 13张确认页面的分开预览与最近验证包

本节采集时隔离AVD Android Debug QA包`aad559fb42607f46…`（当前包见PROJECT_STATUS）。五份最新清单13张PNG SHA已核。个股/盈利预期/现金质量使用本次新包截图；其他10页布局源码未变，复用`37f0ad9729428a72…`两屏实际导航证据，不冒称所有图来自新包。均无横向溢出或预览样式，候选图/废弃版本不在表内。13页共26张内外屏入口截图已分别实际查看。此结论限当前可见入口状态，不覆盖全部滚动内容、非空私人资产或所有加载/失败状态；原资料保持，仍未完成全软件验收。

| 页面 | 确认基线 | 当前内屏 | 当前外屏 | 本批实际对照 |
|---|---|---|---|---|
| 首页 | [确认图](design-previews/20261014/home-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-home-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-home-outer.png) | 内外屏入口已对照；缺失数据保持未知 |
| 市场 | [确认图](design-previews/20261014/market-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-market-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-market-outer.png) | 内外屏入口已对照；缺失数据保持未知 |
| 公司研究 | [确认图](design-previews/20261014/research-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-research-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-research-outer.png) | 内外屏入口已对照；AI任务记录已另接普通历史读取与返回，见上节 |
| 自选 | [确认图](design-previews/20261014/watchlist-gray-capsule-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-watchlist-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-watchlist-outer.png) | 内外屏入口已对照；原排序及关注笔记返回证据保留 |
| 个股概览 | [确认图](design-previews/20261014/B03-stock-overview-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-financial-page-stock-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-financial-page-stock-outer.png) | 当前包内外屏可见入口已对照；来源/原列表返回通过，行情缺源 |
| 盈利预期 | [确认图](design-previews/20261014/B03-earnings-expectations-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-financial-page-earnings-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-financial-page-earnings-outer.png) | 当前包内外屏已查看，缺源保持；非空录入仅隔离原控制器 |
| 每股现金质量 | [确认图](design-previews/20261014/B03-cash-quality-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-financial-page-cash-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-financial-page-cash-outer.png) | 当前包内外屏已查看，缺源保持；非空录入仅隔离原控制器 |
| 资产·盈透 | [确认图](design-previews/20261014/assets-ibkr-native-v4.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-ibkr-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-ibkr-outer.png) | 内外屏锁定态已对照；非空持仓仅隔离浏览器证据 |
| 资产·基金 | [确认图](design-previews/20261014/assets-fund-integrated-native-v6.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-funds-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-funds-outer.png) | 内外屏锁定态已对照；非空持仓仅隔离浏览器证据 |
| 个人中心 | [确认图](design-previews/20261014/personal-center-native-v1.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-personal-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-personal-outer.png) | 内外屏入口已对照；原进入及返回证据保留 |
| 全部功能 | [确认图](design-previews/20261014/all-functions-native-v2.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-all-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-all-outer.png) | 内外屏入口已对照；按最新裁决移除组合、基金归资产，不恢复旧图入口 |
| 设置 | [确认图](design-previews/20261014/settings-overview-native-v2.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-settings-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-settings-outer.png) | 内外屏入口已对照；原进入及返回证据保留 |
| 账号与安全 | [确认图](design-previews/20261014/account-security-native-v2.png) | [内屏](../.runtime/ui-implementation-20261014/native-confirmed-13-security-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-confirmed-13-security-outer.png) | 内外屏入口已对照；私人资产保护保持 |

日志不是额外确认稿，沿研究列表映射：`journal-confirmed.css`内屏26/34/10/8/22五列、响应字号/图标和行高；外屏公司/主题各占整行，类型/版本/时间底部三列顶对齐。`JournalPageView`只加时间文字容器及中文版本标识，不改原回调、UTC时点或记录。三宽正常/只读6场景覆盖长名称、长主题、完整时间和滚动/搜索/焦点返回；原Journal5测试及TS通过。Native内外各21步原日志读取、按钮和系统Back返回通过，实际查看[日志内屏](../.runtime/ui-implementation-20261014/native-journal-list-inner.png)与[日志外屏](../.runtime/ui-implementation-20261014/native-journal-list-outer.png)。

主页面系统Back实际出现原草稿保护，再次Back取消回原研究，无崩溃；未确认退出，历史销毁路径仍未验证。没有为验退出丢弃旧草稿。`journal-list-verification.json`、`native-confirmed-13-inner/outer-receipt.json`和`journal-list-owner-check.json`为本批证据。13页内外屏入口首轮对照已完成。入口覆盖发现研究“AI任务记录”实际进入“后台任务”，当前包物理点击已复现，见native-ai-records-wrong-route-receipt.json；普通AI历史域尚缺，不能挪用私人历史或伪造空列表作为完成。该公共历史读取/详情/返回现已修复，见本页N03增量；普通AI执行/候选及其余下钻仍欠。整体目标未完成，不扩展无关深层金融功能。

## 2026-10-18 自选排序与关注笔记沿原日志入口

`watchlistSort.ts`只拥有显示排序：完整小数比较、未知置后/稳定同值、三态循环，不写自选或金融事实。WatchlistPageView列头提供aria-sort和当前状态，长数字在所属列换行。当前Native仍无报价，非空数值排序仅隔离浏览器验收。

关注笔记复用原OrdinaryResearch→JournalPageWorkspace→TypedDecisionPanel，不另建便笺表或第二保存者。入口说明在日志中记录关注理由，返回沿原自选owner/namespace/source、滚动与实际按钮；切换范围或离开相关页面丢弃旧定位，原编辑/只读/保存门禁保持。研究共用标题/四分类位置不变，临时来源块在其下方。

包e85c97e54cf11b8d…；浏览器排序/笔记各三宽、原阅读三宽、原Journal五测试、公共首页一测试及TS通过。Native内外各22步实际三态/原日志读取/按钮返回/系统Back；76保护文件及草稿/自选/checkpoint保持。详见`watchlist-functions-verification.json`。

| 页面 | 独立内屏图 | 独立外屏图 |
|---|---|---|
| 自选排序 | [内屏](../.runtime/ui-implementation-20261014/native-watchlist-sort-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-watchlist-sort-outer.png) |
| 关注笔记原日志 | [内屏](../.runtime/ui-implementation-20261014/native-watchlist-notes-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-watchlist-notes-outer.png) |

实际视觉检查笔记内屏与排序外屏；笔记读取的长公司名/时间列偏挤，下一批收紧原日志列表。当前不称整套界面交付完成。

## 2026-10-18 个人与设置四张确认页共用布局

`workspace-page-heading.css`拥有二级标题；个人与设置各自拥有卡片、分组及行高的响应规则。内屏842与外屏412二级标题均72px，宽屏按比例过渡至105px，返回触点44px。保留原导航回调、账号管理和私人资产保护，不新增独立基金/组合页。

浏览器三宽33检查及About两屏通过；Native内外各17步实际进入四页和返回，四页同宽标题几何一致。包c28e9afb92f3c91f…；76保护文件及原草稿/自选/checkpoint保持。实际视觉查看下表个人/全部功能/设置内屏与账号安全外屏，其他截图为自动截图和几何证据，未冒称全页视觉已验收。

| 页面 | 独立内屏图 | 独立外屏图 |
|---|---|---|
| 个人中心 | [内屏](../.runtime/ui-implementation-20261014/native-personal-settings-personal-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-personal-settings-personal-outer.png) |
| 全部功能 | [内屏](../.runtime/ui-implementation-20261014/native-personal-settings-all-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-personal-settings-all-outer.png) |
| 设置 | [内屏](../.runtime/ui-implementation-20261014/native-personal-settings-settings-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-personal-settings-settings-outer.png) |
| 账号与安全 | [内屏](../.runtime/ui-implementation-20261014/native-personal-settings-security-inner.png) | [外屏](../.runtime/ui-implementation-20261014/native-personal-settings-security-outer.png) |

本批收据：`personal-settings-checks.json`、`native-personal-settings-inner/outer/finish-receipt.json`。整体目标仍未完成，下一项主入口功能欠项和确认页逐页收尾；不追加深层金融范围。

## 2026-10-18 资产确认页共用几何与样式归属

2026-10-18资产基金v6/盈透v4布局：当前9c420d33ad6d9ecb… Android Debug QA已后台同包保数据更新。基金与券商汇总共用响应字号、内边距、操作块和两模块间距；四项汇总完整，内屏卡片130px、外屏210px最小高度预留收益日期说明，三个来源切换不推移持仓区。旧confirmed-layout与approved-navigation的资产布局规则降为零特异度后备，修复Native实际出现的2/4px内距及间距覆盖；不是只在预览中对齐。浏览器12菜单/分析返回与来源汇总一致性（包括旧CSS最后加载）、券商持仓6及基金持仓6场景通过，完整小数和原记录保持，离线构建exit0。最终包Native内外各26步核盈透/东方财富/基金的来源导航、汇总高度/持仓起点及更多三分析实际进入/系统Back返回，两屏同宽三个来源几何相同，单页图独立保留。85即时owner/首装保持，最终76保护SHA、3草稿/2自选/空checkpoint不变，App后台内屏研究、9550撤销。asset-page-proportion-verification.json汇总。Native仍为未解锁资产/未知金额，不验证私人账户写入；非空持仓/长小数仅隔离浏览器证据。关注笔记/排序及旧HomePresentation测试1失败欠项保留；整体目标未完成，下一项核对个人中心/全部功能/设置/账号安全四张确认稿。

| 当前Native页面 | 内屏独立预览 | 外屏独立预览 |
| --- | --- | --- |
| 基金 | [查看](../.runtime/ui-implementation-20261014/native-asset-page-funds-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-asset-page-funds-outer.png) |
| 盈透 | [查看](../.runtime/ui-implementation-20261014/native-asset-page-ibkr-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-asset-page-ibkr-outer.png) |
| 东方财富（沿共用映射） | [查看](../.runtime/ui-implementation-20261014/native-asset-page-eastmoney-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-asset-page-eastmoney-outer.png) |

基金fund-assets-confirmed与券商broker-assets-confirmed拥有模块表面和响应尺寸；confirmed-layout、approved-navigation只提供低优先级旧结构后备，不能反向覆盖模块内距/间距/圆角。来源页签、四汇总指标、上下图标小字的入口、两块白色承载面共同沿此配方；最小高度预留说明，长金额仍自然换行，不固定裁切。五字入口允许内容适配到80px，未硬压64px裁字。券商隔离预览补齐实际受控来源导航上下文后才比较模块高度；浏览器另将两份旧CSS最后加载，复现Native打包顺序。两轮Native红灯分别显示模块底边/间隔差和旧section选择器内距覆盖，均改责任层后验证，未放宽相同几何断言。原Ledger、基金份额/成本/确认与估算市值、收益写者和分析回调均保留；表格长精度数据可自然换行，详细来源与原入口返回沿旧链。

## 2026-10-18 自选与个股确认页响应布局

2026-10-18自选与个股确认页布局：当前21e0b3197904b43b… Android Debug QA已后台同包保数据更新。自选内屏行高、Logo、走势图/涨跌块和区块间距随宽度收紧，去除首尾独立行高；长公司名/代码可换行，≤360窄屏身份上、报价下。个股移除身份上移偏移，收紧内屏图表/指标/功能入口间距，外屏44px返回按钮、身份/报价网格及逐行指标避免标签挤压。原回调与业务读写者未改。SecurityLayout三宽15场景及HomeWatchlistReading三宽通过：期间/页签几何、来源读返、长名称、筛选和原添加草稿闭环；离线构建exit0。最终包Native内外各28步核自选→个股、期间、来源系统Back、盈利预期/现金入口与列表原行焦点恢复，四张单页图独立保留。86即时owner/首装保持，最终76保护SHA、3草稿/2自选/空checkpoint不变，App后台内屏研究、9550撤销。watch-security-page-verification.json汇总。欠项：关注笔记没有提供onNotes，仍禁用；当前无排序回调/价格，排序未纳实际操作，未称完整功能；HomePresentation旧结构合同1失败仍保留。整体目标未完成，下一项继续资产基金v6/盈透v4整页匹配，再收拢功能欠项。

| 页面 | 内屏独立预览 | 外屏独立预览 |
| --- | --- | --- |
| 当前Native自选 | [查看](../.runtime/ui-implementation-20261014/native-watch-page-fit-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-watch-page-fit-outer.png) |
| 当前Native个股概览 | [查看](../.runtime/ui-implementation-20261014/native-stock-page-fit-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-stock-page-fit-outer.png) |

WatchlistPageView沿原CompanyName呈现；内屏延续确认稿五列，外屏隐藏走势图，≤360再拆成身份/报价两层，不省略名称或价格。StockOverviewView延续确认稿内屏三指标/双功能入口；外屏指标标签左、原值右逐行排列。所有入口仍使用原回调，没有新账本或来源。浏览器长名称和添加写入仅隔离localStorage；Native不新增或修改证券。原股票身份偏移红灯已修，旧自选边界测试原本通过；窄屏改为上下层后将不重叠断言改为实际二维关系，保留无裁剪与原流程断言。Native无价格来源，不用确认图数值补数据；关注笔记和排序禁用未冒称可用。

## 2026-10-18 研究目录与最近记录的响应布局

2026-10-18研究目录层级与原入口返回：当前60c08c6d57e8489c… Android Debug QA已后台同包保数据更新。外屏公司、主题上下排列，资料/状态/日期同一行且列宽固定；最近研究记录纵向排版，完整错误说明预留两行避免撑高。内屏保留确认表格并去除逐列偏移。目录及最近记录把实际触发按钮传回原流程，按身份/资料源/证券声明记录滚动与焦点，按钮和系统返回共用恢复；切换范围或隐藏不抢旧焦点，原读写者不变。浏览器三宽布局/重读稳定＋两宽短视窗原入口返回、原目录合同1项通过；离线构建exit0。最终包Native内外各26步检查四页签同坐标、真实最近记录进入、按钮/系统Back还原原位及焦点；两屏图分别查看。85即时owner及首装保持，最终76保护SHA、3草稿/2自选/空checkpoint不变，App后台内屏研究、9550撤销。research-row-layout-verification.json汇总。此前HomePresentation旧结构合同1失败仍保留；全应用未验收完成，下一项继续自选与个股确认稿的整页匹配。

| 页面 | 内屏单页 | 外屏单页 |
| --- | --- | --- |
| 当前Native研究目录 | [查看](../.runtime/ui-implementation-20261014/native-research-rows-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-research-rows-outer.png) |
| 当前Native原记录返回位置 | [查看](../.runtime/ui-implementation-20261014/native-research-row-return-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-research-row-return-outer.png) |

ResearchIndexView/CompanyName继续拥有目录和最近记录的共用呈现。外屏身份上、主题下、元信息同列；最近记录公司上、时间与标题下。普通灰底和原行点击范围保持。OrdinaryResearch只记同范围的原触点，未新增写者或改已有研究。图中英文为原有本机记录，未翻译或覆盖其内容。三宽浏览器覆盖长错误说明；两宽入口返回测试使用440px短视窗形成真实滚动，Native另核实际842×641和412×732。初始夹具的JSX/Native上下文配置问题已修；实质红灯为旧焦点丢失与窄屏失败提示撑高，分别修复。第一次Native等待选择器匹配两行导致等待失败，收窄为唯一行；折叠后保留的阅读位置用实际滑动回顶部验页头，未注入DOM或放宽断言。

## 2026-10-18 市场确认页比例与外屏分类

2026-10-18市场确认主页面比例修正：当前9afc00d7146dbd96… Android Debug QA已后台同包保数据更新。波动环境内屏报价卡由固定142px改为随宽度收紧（842宽实测104px），卡片内边距、上下分区及底部指标间距同步按确认稿比例收紧；保留外屏双卡和原缺源状态。412外屏五分类同一行、最小按钮宽44px，图例按钮44px；期间/图例切换不移动趋势标题。原页签、来源和规则回调、数据及写者不变。MarketReadingLayout浏览器两宽通过，覆盖卡片比例、外屏分类/触控、趋势稳定与原来源/两级阅读返回滚动焦点；旧固定卡片断言先红后绿。离线构建exit0，最终当前包Native内外各16步核实际期间/图例/时段切换、来源打开及系统Back恢复原滚动/按钮焦点，两张主页面图已分别查看。87即时owner SHA及首装保持，最终76保护SHA、3草稿/2自选/空checkpoint相同；App后台内屏研究、9550撤销，无新业务写入或宿主置前。market-proportion-verification.json汇总；原生缺数据无曲线，不填确认图示例值；非空序列和所有状态尚未整体验收。此前HomePresentation旧结构合同1失败仍保留，未在本批重跑或修饰为通过。整体目标未完成；下一项对照研究主页面确认图继续逐页匹配，先布局、再必要点击返回，不扩展金融子表逻辑。

| 页面 | 内屏单页 | 外屏单页 |
| --- | --- | --- |
| 当前Native波动环境 | [查看](../.runtime/ui-implementation-20261014/native-market-proportion-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-market-proportion-outer.png) |
| 当前Native来源返回位置 | [查看](../.runtime/ui-implementation-20261014/native-market-proportion-return-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-market-proportion-return-outer.png) |

## 2026-10-18 首页两组对应布局

2026-10-18首页按确认稿修正两组对齐：当前433d6edf466a7dff… Android Debug QA已后台同包保数据更新。首页内屏由左右独立堆叠改为同一两行网格：市场工具/今日研究为第一组，我的关注/待办提醒为第二组，左右标题及右栏内容边线对齐；间距随内屏宽度收紧，外屏保持工具→关注→研究→提醒的单列顺序，原数据、入口和写者不变。浏览器842/412/320核布局、原研究入口返回焦点/滚动、换源隔离及无溢出通过。HomePresentation旧合同1失败：仍查找已移除的市场温度/AI今日重点结构及旧私人资料文案，未修改或宣称全绿。离线Android构建exit0，当前包Native内屏12步通过，外屏首页布局/独立图及提醒中心实际进入返回通过。外屏首次返回量测在滑动停止前采样，修正为稳定触点前读取原位后复核通过，未放宽返回容差或改生产返回逻辑；首次dumpsys冷启超时后确认系统未锁正常复查，未重启AVD。86即时owner/首装保持，最终76保护SHA、3草稿/2自选/空checkpoint不变；App后台内屏研究，9550撤销。home-paired-layout-verification.json及UI_LAYOUT_MODULES保留单页图。整体目标仍未完成；下一项继续市场确认主页面的整页布局匹配，先布局、再必要点击返回，不扩展金融子表逻辑。

| 页面 | 内屏独立预览 | 外屏独立预览 |
| --- | --- | --- |
| 当前实际Native首页 | [查看](../.runtime/ui-implementation-20261014/native-home-paired-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-home-paired-outer.png) |

记录数量决定自然内容高度，空记录不填充确认图示例数据。内屏相同行标题同步，外屏沿原DOM单列顺序；共用品牌栏/底部导航与来源返回不变。

## 2026-10-18 日期控件类别统一（局部完成）

2026-10-18共用日期控件收尾，转回整页视觉主线：当前39c05bd92d162008… Android Debug QA已后台同包保数据更新；85即时owner SHA及首装保持，最终76保护文件SHA相同，3原草稿/2自选/空checkpoint保留，App后台内屏研究、9550撤销。68处原静态日期字段统一到共享呈现，73处组件位置/42消费文件；保留原控件值、原标签、秒与小数精度、校验和写者，不做时区转换，普通UTC原文字段仍为文本。标准内38/外44px，精细时间两行52px；继承禁用灰态及日历标签断行已修。原20合同、六组浏览器55场景、TS和离线构建通过；最终当前包Native内外各32步，实际日期选择取消原值保持、页签与来源返回通过，外屏日历图已单独检查。详见date-controls-verification.json。整个目标未完成，禁止将本批控件检查当整页验收。用户再次指出节奏偏慢：下一项必须回到13张确认稿与五个主界面逐页差异修正，内外屏分开预览，先布局、再必要点击返回；暂停扩展金融子表逻辑或追加无关回归。

| 页面与证据层 | 内屏单页 | 外屏单页 |
| --- | --- | --- |
| 原证券来源空表（Native） | [查看](../.runtime/ui-implementation-20261014/native-date-controls-utc-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-date-controls-utc-outer.png) |
| 财经日历（Native，缺源状态） | [查看](../.runtime/ui-implementation-20261014/native-date-controls-calendar-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-date-controls-calendar-outer.png) |
| 原观察编辑器（Native，未保存） | [查看](../.runtime/ui-implementation-20261014/native-date-controls-local-inner.png) | [查看](../.runtime/ui-implementation-20261014/native-date-controls-local-outer.png) |

日期控件由WorkspaceDateTimeField统一灰底、实际点击范围、中文日期/24小时和禁用状态。日期与分钟字段38/44px；细秒字段52px双行保留原精度。原datetime-local、date输入和业务转换不变；动态text类型不强制改成日期。保护资产表单并未逐项进行Native业务写入，不外推为全应用验收。

## 2026-10-18 市场事件、阅读与编辑器共用布局

2026-10-18市场事件共用布局与稳定切换：当前2582ae03b5af7e7f… Android Debug QA已后台同包保数据更新，86即时owner SHA/首装保持；最终76保护SHA及3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。MarketPageView波动内容与子模块现在固定同一挂载位置，修复跨波动页卸载事件详情/编辑器的问题；日历/产业观察复用WorkspaceSectionHeading、RecordFields、ListToolbar/Query/Filters和ResearchSelect，保留列表DOM、日期、搜索、状态及原行滚动/焦点。useWorkspaceSourceReading新增仅此消费者启用的隐藏保留选项：隐藏不抢返回或焦点，返回模块不强制跳阅读顶部；换来源仍丢弃旧详情，默认消费者行为不变。编辑器沿原表单和保存/修订写者，返回标题、内38/外44字段与普通灰底统一；清除新section触发的旧嵌套边框。两日期字段复用新增WorkspaceDateTimeField显示中文日期/24小时，保留原datetime-local编辑、校验和值解析；来源地址占位改中文，无新业务流程。三宽浏览器核深行返回、日期/状态/搜索、0%原值、隐藏返回隔离及来源失效，并在真实MarketWorkspace核原编辑器DOM和非空草稿跨波动页保留；原事件/普通观察两份交互合同、相邻来源两宽及TS/离线构建通过。Native五页签几何初轮内/外通过；最终当前包内39/外47步核原有观察详情/原行返回、状态弹层选择/取消、编辑器跨页签及实际日期选择返回取消原值保持。分别查看Native观察外屏与最终中文日期编辑器；内屏五页签图为同批日期优化前ad299…包，最终外屏和观察/编辑器图为当前包。未新增/修订观察或打开外部链接；非空日历/深列表/非空草稿及换源异常为隔离浏览器证据。market-events-shared-verification.json汇总，逐页图见UI_LAYOUT_MODULES。其他日期输入仍待逐页复用，全目标未完成；继续确认主界面剩余差距，不扩金融子业务。

| 页面与证据层 | 内屏 | 外屏 |
|---|---|---|
| 市场概览（Native） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-overview-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-overview-outer.png) |
| 宏观与风险（Native） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-risk-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-risk-outer.png) |
| 波动环境（Native确认稿） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-volatility-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-volatility-outer.png) |
| 观察与信息源（Native） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-sources-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-sources-outer.png) |
| 财经日历（Native来源未接入） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-calendar-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-calendar-outer.png) |
| 产业观察目录（Native原记录） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-observations-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-observations-outer.png) |
| 观察详情（Native原记录） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-observation-reading-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-observation-reading-outer.png) |
| 新建观察与中文日期（Native未保存） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-editor-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-editor-outer.png) |
| 状态弹层（Native） | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-status-popup-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-market-shared-status-popup-outer.png) |

以下为前序包和当时证据。

## 2026-10-18 首页观察提醒与精确详情

2026-10-18首页观察提醒与精确详情：当前c0a923565987aa58… Android Debug QA已后台同包保数据更新，84即时owner SHA/首装保持；最终76保护SHA及3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。首页待办区复用原watch_view读取本地观察提醒，关闭/未到期延后沿原规则过滤，核同任务同提醒本人处理，按时间展示最多两条；空态限定本地观察提醒，不概括私人金融等所有待办。加载/失败/真空态分开，同来源重读保留旧记录，换身份/来源丢弃旧行与迟到回包。点击携原任务/提醒编号；原OrdinaryResearch/WatchPanel重新读回后核对精确详情，目标缺失明确提示，不用其他提醒替代。详情返回原列表、二级页返回首页原行焦点及滚动，Android返回同层级；同类二级来源恢复原触发点。内外屏提醒行沿确认稿并支持长标题换行，无新常驻按钮、业务写者或实际通知权限请求。三宽浏览器核关闭/延后、外来处理、迟到/失败/空态、精确及失效目标、页面/Android返回；原待办/观察15测试、相邻首页研究三宽、TS与离线Android构建通过。Native两屏各19步核原空态、首页全部提醒/顶部通知、返回位置与焦点及新bundle；分别查看非空隔离布局/详情及Native最终内屏空态。Native原收件箱为空，非空精确详情证据仍为隔离合成传输，未发布处理或注入提醒。home-reminders-verification.json汇总，逐页图见UI_LAYOUT_MODULES。全目标未完成，继续确认主界面剩余差距，不扩深层金融表单。

| 页面与证据层 | 内屏 | 外屏 |
|---|---|---|
| 首页提醒区（Native原空态） | [单页预览](../.runtime/ui-implementation-20261014/native-home-reminders-current-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-home-reminders-current-outer.png) |
| 全部提醒（Native原空态） | [单页预览](../.runtime/ui-implementation-20261014/native-home-reminders-list-current-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-home-reminders-list-current-outer.png) |
| 首页提醒行（隔离非空传输） | [单页预览](../.runtime/ui-implementation-20261014/home-reminders-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/home-reminders-outer.png) |
| 精确提醒详情（隔离非空传输） | [单页预览](../.runtime/ui-implementation-20261014/home-reminder-reading-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/home-reminder-reading-outer.png) |

以下为前序包和当时证据。

## 2026-10-18 首页研究记录与外屏排版

2026-10-18首页研究记录与外屏排版：当前77c17b41ceec9360… Android Debug QA已后台同包保数据更新，86即时owner SHA/首装保持；最终76保护SHA及3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。首页今日研究接当前关注声明的原ordinary_security_overview只读概览与buildResearchStudyIndex，各公司最近研究按时间排序最多显示两家公司，原标题不改写。点击沿原首页公司研究入口，返回同一研究行与滚动，和同名关注行区分；首页挂载保留，重读中不清空，失败保留同范围旧行，换来源/身份清旧行并拒绝迟到或范围不符回执。内屏沿确认稿横排；Native实看外屏并排过挤后已改公司信息上、主题下、箭头靠右，相关首页按钮外屏44px。三宽浏览器来源/迟到/失败及完整Workspace入口返回、原两屏首页关注/自选回归、TS和离线Android构建通过。Native两屏各14步用原记录核显示、入口、原行焦点/滚动返回、按钮尺寸及新bundle，无溢出；分别查看内屏首页与最终外屏研究行。没有新增研究/报价或改写原资料。这里只打开原公司研究上下文，不冒充精确研究版本直达；异常来源证据为隔离传输。home-research-verification.json汇总，逐页图见UI_LAYOUT_MODULES。全目标未完成，继续主界面与确认稿剩余差距，不扩深层金融表单。

| 页面与证据层 | 内屏 | 外屏 |
|---|---|---|
| 首页（Native原记录） | [单页预览](../.runtime/ui-implementation-20261014/native-home-research-overview-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-home-research-overview-outer.png) |
| 研究区域（Native原记录） | [单页预览](../.runtime/ui-implementation-20261014/native-home-research-records-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-home-research-records-outer.png) |
| 公司研究入口（Native原上下文） | [单页预览](../.runtime/ui-implementation-20261014/native-home-research-destination-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-home-research-destination-outer.png) |

以下包号和截图保留为前序增量证据。

## 2026-10-18 提醒与任务共用列表、精确详情和返回

2026-10-18提醒与后台任务：当前e2109763283a0f95… Android Debug QA已后台同包保数据更新，84即时owner SHA/首装保持；最终76保护SHA及3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。提醒列表与详情分开，相关任务筛选实际生效，精确提醒编号关联历史与已读预览；后台任务阅读复用useWorkspaceSourceReading，原草稿DOM、滚动及行焦点保留。内外屏列表/详情、字段、工具栏与普通圆角沿共用模块，未改原存储/预览确认写者。浏览器7场景、原5合同及TS通过；离线Android构建exit0。Native两屏各39步核研究通知、首页全部提醒、个人中心提醒/任务入口及原位置返回；另各16步用原有任务核详情、按钮/Android返回和行焦点，核新bundle且无溢出。分别检查Native内屏提醒、外屏任务目录和任务详情。Native收件箱为空，非空提醒筛选/精确历史/预览取消证据为隔离合成读传输，未发布已读或变更任务。ordinary-reminder-verification.json汇总，逐页图见UI_LAYOUT_MODULES。全目标未完成；下一步回到全部主界面与确认稿的剩余差距收敛，不扩深层金融子项。

| 页面与证据层 | 内屏 | 外屏 |
|---|---|---|
| 提醒列表（Native原空收件箱） | [单页预览](../.runtime/ui-implementation-20261014/native-ordinary-reminders-current-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-ordinary-reminders-current-outer.png) |
| 任务目录（Native原有记录） | [单页预览](../.runtime/ui-implementation-20261014/native-ordinary-tasks-current-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-ordinary-tasks-current-outer.png) |
| 任务详情（Native原有记录） | [单页预览](../.runtime/ui-implementation-20261014/native-ordinary-task-reading-current-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/native-ordinary-task-reading-current-outer.png) |
| 提醒详情（隔离合成读传输） | [单页预览](../.runtime/ui-implementation-20261014/ordinary-reminder-detail-inner.png) | [单页预览](../.runtime/ui-implementation-20261014/ordinary-reminder-detail-outer.png) |

前序功能审阅包与其余包号以下保留为当时证据，不代表当前安装版。

## 2026-10-18 功能审阅按模块分类与搜索

2026-10-18功能审阅分类与搜索：当前ecd2982ae78cf261… Android Debug QA已后台同包保数据更新，87即时owner SHA/首装保持；最终76保护SHA及3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。目录按原11模块分类，98稳定功能ID保持，公开97项（原工程项仍隐藏），搜索功能/入口/说明、空态和结果数量接共用列表控件；筛选不改本人决定。12个标题改简体中文，普通说明用简短产品摘要，原工程声明保留。实际AVD发现系统选择框未展开，现复用ResearchSelect触屏弹层，纯白/48px选项/边界避让及Android返回取消，未改保存写者。三宽真实Identity浏览6场景核分类无遗漏重复、筛选草稿/未显示决定完整保存及拒绝回执重试；共享选择器三宽、8访问/回执测试及TS通过。两屏各14步实际分类选择、取消、搜索空态、清空及个人/研究返回核新bundle通过，控件几何保持；分别查看Native内屏目录、外屏分类和外屏弹层。公开浏览不要求登录；Native私人审阅保存未验，成功写入证据仍为隔离合成传输。feature-review-browse-verification.json汇总，逐页图见UI_LAYOUT_MODULES。全目标未完成，原业务欠项/全部页面状态保持，下一项继续未出图全局页面与主入口剩余差距，不扩深层金融子项，保留WIP。

旧相邻回归曾因隐藏备份提示触发DOM断言格式化导致Array buffer失败，进程已退出；现比较可见错误文字并限定单项时间，原版本与完整决定断言保留。原8项最终全部通过，不增加Node内存上限。系统选择框未展开原因未推定为全平台故障，触屏只复用已验证共享选择器。

| 状态与证据层 | 内屏 | 外屏 |
|---|---|---|
| 功能目录（实际App，公开只读） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-feature-browse-all-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-feature-browse-all-outer.png) |
| 基金分类（实际App，公开只读） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-feature-browse-funds-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-feature-browse-funds-outer.png) |
| 分类弹层（实际App） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-feature-browse-popup-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-feature-browse-popup-outer.png) |
| 原审阅保存及返回（真实组件、合成传输） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/feature-review-browse-private-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/feature-review-browse-private-outer.png) |
| 公开搜索与中文说明（真实组件） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/feature-review-browse-public-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/feature-review-browse-public-outer.png) |

## 2026-10-18 券商持仓详情与共用持仓卡片

2026-10-18券商持仓主界面：当前0bf7ae50511d4133… Android Debug QA已后台同包保数据更新，85即时owner SHA/首装保持；最终76保护SHA及原3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。盈透/东方财富点击证券进入原快照的独立持仓详情，原精确数值不转换；复用WorkspaceSectionHeading/RecordFields及useWorkspaceSourceReading，按钮/Android返回原行焦点与位置，账户来源入口保留，换身份/账户/来源范围清理旧详情。基金与券商外屏共用workspace-holdings卡片几何，内屏仍各自表格；未知行情不造值。功能审阅补现有持仓详情说明并清理15条废弃组合/独立可视化入口说明，稳定功能ID及本人决定不变。三宽两券商6场景、基金共用6场景、整页Identity/Workspace/Ledger两屏资产返回、公开功能审阅2项及TS通过；离线Android编译通过。两屏各20步实际资产来源/三分析返回/个人中心功能审阅返回核新bundle通过，Native入口目录废弃路径0；实际查看外屏券商卡片、内外详情及Native功能审阅内屏。私人持仓数值成功链仅为隔离真实组件/合成传输；Native仍资产锁定/缺资料，不称Native金融成功读取。broker-holding-verification.json汇总，独立预览见UI_LAYOUT_MODULES；前批基金双市值列与七页详情/设置证据保留。下一项回到全局主入口和未出图页面的剩余布局/中文入口差距，避免扩展金融深层子项；全目标未完成，保留WIP。

| 页面与证据层 | 内屏 | 外屏 |
|---|---|---|
| 盈透持仓列表（隔离真实组件，合成资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-ibkr-list-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-ibkr-list-outer.png) |
| 盈透证券详情（隔离真实组件，合成资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-ibkr-detail-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-ibkr-detail-outer.png) |
| 东方财富持仓列表（隔离真实组件，合成资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-eastmoney-list-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-eastmoney-list-outer.png) |
| 东方财富证券详情（隔离真实组件，合成资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-eastmoney-detail-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/broker-holding-eastmoney-detail-outer.png) |
| 功能审阅（实际App，公开只读目录） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-broker-holding-review-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-broker-holding-review-outer.png) |

## 2026-10-18 基金持仓主界面市值列与筛选

2026-10-18基金主界面对照确认稿v6：当前d864c4c4b9096cd0… Android Debug QA已后台同包保数据更新，84即时owner SHA/首装保持，最终76保护SHA及3草稿/2自选/空checkpoint保持，App后台内屏研究/9550撤销。基金持仓恢复确认市值、估算市值两独立列，内屏六列/外屏五字段卡片；沿原精确账户读取与详情返回。原reader的estimated在官方净值时只是收益计算基准别名，显示层不再把它重复当独立估算；无估算金额保持未知，未用估算净值造值，原reader/账本/收益算法不变。平台筛选修正被通用表单覆盖的宽度/方向与图标位置，图标在灰底内垂直居中，外屏44px和管理操作等分。三宽含遮蔽共6场景/4持仓类型、来源和同名不同账户返回、重读/失败保留通过；原估值7合同、TS及离线Android编译通过。两屏各15步资产三来源/更多三分析返回核新bundle通过；实际Native仍为锁定/缺资料，成功持仓数值与卡片证据为隔离真实组件/合成传输，不冒称Native金融成功链。fund-market-columns-verification.json汇总，逐页独立预览见UI_LAYOUT_MODULES。前批fa22028…七详情/设置检查保留。下一项继续券商主表与其余确认稿入口的实际差距，停止深层基金子项扩展；全目标未完成，保留WIP。

| 范围与证据层 | 内屏 | 外屏 |
|---|---|---|
| 持仓六列/五字段卡片（隔离真实组件，合成传输） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-market-columns-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-market-columns-outer.png) |
| 基金资产（实际App，未解锁） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-fund-market-funds-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-fund-market-funds-outer.png) |

## 2026-10-18 当前App收口与独立预览

原AVD通过专属隐藏控制台正常退出请求后退出，原userdata、无快照/无窗口重开，ADB和端口恢复，具体底层失联原因未确认。冷启76保护SHA及旧包核对保持。最终79e8405f7c15c2a7… Debug QA已后台同包更新，85即时SHA/首装保持；主设备、真实金融数据、凭据及宿主前台未操作。

首轮实际资产图发现身份锁定消息与AssetAccessNotice重复覆盖操作区。仅在已有解锁引导的访客/系统锁定资产页去掉重复private_identity状态，错误/操作反馈与保护不变。三宽浏览器和最终两屏Native无重复状态、解锁入口存在断言通过；原始图native-mainline-current-assets-inner.png与最终图分开保留。

最终两屏各30步主页/分类/个人中心→全部功能→Android返回、各15步资产三来源/更多收益配置风险→Android返回通过。最新bundle真实WebView，ADB输入，CDP只读/截图，无样式/数据注入。资产为未解锁/缺资料态，分析未知，不当成功金融执行。结束76保护SHA及原3草稿2自选/空checkpoint保持，后台内屏研究/9550撤销。mainline-native-verification-20261018.json汇总。

2026-10-18确认稿详情与设置增量：当前fa22028da7511743… Android Debug QA已后台同包保数据更新，87即时owner SHA/首装保持；最终76保护SHA及原3草稿/2自选/空现金checkpoint保持。个股概览、盈利预期、现金质量、个人中心、全部功能、设置和账号安全，两屏各18步实际入口/按钮与Android返回通过。发现并修正旧security-overview及ordinary-watchlist标题规则越界覆盖财务模块：盈利24→18px、趋势标题16px/间距20px，现金三个标题23→18px；三宽15浏览器检查及新bundle Native断言通过。七页逐页独立图见UI_LAYOUT_MODULES；实际查看盈利内外、现金内、设置内及个人外。App后台内屏研究/9550撤销。confirmed-native-verification-20261018.json汇总；仅这批页面入口/布局检查通过，资产锁定/缺资料态和全部业务状态仍不等于完成。停止深层基金扩展，下一项按总控核剩余确认稿差距及公共主流程；全目标未完成，保留WIP。

前序主页面截图对应79e840…，以下新增七页对应fa22028…；每个链接仅展示单页实际App，不是新增确认稿：

| 页面 | 内屏 | 外屏 |
|---|---|---|
| 首页 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-home-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-home-outer.png) |
| 市场 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-market-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-market-outer.png) |
| 自选 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-watchlist-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-watchlist-outer.png) |
| 公司研究 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-research-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-research-outer.png) |
| 研究·估值 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-valuation-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-valuation-outer.png) |
| 研究·机会观察 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-opportunities-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-opportunities-outer.png) |
| 研究·日志与会议 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-journal-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-journal-outer.png) |
| 资产·盈透（未解锁） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-assets-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-final-assets-outer.png) |
| 资产·基金（未解锁） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-funds-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-funds-outer.png) |
| 资产·东方财富（未解锁） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-eastmoney-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-eastmoney-outer.png) |
| 更多·收益分析（缺资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-more-returns-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-more-returns-outer.png) |
| 更多·配置分析（缺资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-more-allocation-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-more-allocation-outer.png) |
| 更多·风险分析（缺资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-more-risk-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-mainline-more-risk-outer.png) |

| 个股概览 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-stock-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-stock-outer.png) |
| 盈利预期（未知值） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-earnings-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-earnings-outer.png) |
| 每股现金质量（缺资料） | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-cash-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-cash-outer.png) |
| 个人中心 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-personal-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-personal-outer.png) |
| 全部功能 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-functions-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-functions-outer.png) |
| 设置 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-settings-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-settings-outer.png) |
| 账号与安全 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-security-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-confirmed-final-security-outer.png) |

## 主模块统一参数 — 2026-10-17当前增量

`WorkspaceModuleHeading`接原研究/市场/自选/已登录资产保护标题，不接管导航或状态。标题字阶只读page-title-size，行高1.3；分类前后间距由page-title-gap/page-heading-gap拥有。首页无额外模块标题，资产金额概览继续采用原金额摘要类别，二级设置继续WorkspacePageHeading，阅读返回继续WorkspaceSectionHeading。不同类别保留确认结构，不能用同一大标题强行替换所有内容标题。

首页、市场、自选、研究、估值两内容面、基金两内容面和券商两内容面使用同一surface-pad/surface-radius。已去掉市场/自选固定24px顶部、基金21px独立内距及估值/资产外屏16px圆角覆盖；资产摘要底部与业务区顶部的语义间距仍归该类别。内842、外412与320窄屏的标题/内容面/导航几何回归通过；基金与两券商菜单、分析返回和表面参数通过三屏12场景。市场两级来源返回、首页公司入口与自选返回/草稿保持通过；原账本和回调不变。

最终Native包b6bee07a… Android Debug，内/外各18次实际ADB页面/分类切换，页头、内容面与公共外壳几何不变、滚动归零且无横溢出；研究每个分类按钮矩形另作比较。源码浏览器先红市场标题下移13.8px、基金内距混用；Native外屏红灯发现估值圆角仍16px，补入FinancialControls回归后修到共享14px，重新更新最终包并通过两屏。独立Native原图分别保留，实际查看市场内屏/自选外屏，不将几何自动比较称全部页面已获最终视觉确认。module-heading-verification.json汇总范围；加载/失败/只读、长文本/字体放大及未覆盖下钻继续逐项验收。

### 本批独立Native预览

以下为实际App单页截图，不是设计确认稿；每个链接只展示一页。

| 页面 | 内屏 | 外屏 |
|---|---|---|
| 公司研究 | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-research-inner.png>) | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-research-outer.png>) |
| 估值 | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-valuation-inner.png>) | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-valuation-outer.png>) |
| 机会观察 | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-opportunities-inner.png>) | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-opportunities-outer.png>) |
| 日志与会议 | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-journal-inner.png>) | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-journal-outer.png>) |
| 市场 | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-market-inner.png>) | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-market-outer.png>) |
| 自选 | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-watchlist-inner.png>) | [查看](<C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/native-module-final-watchlist-outer.png>) |

## 账户历史列表与明细 — 2026-10-17

Ledger原“期初依据与已确认记录”入口保持，内部统一LedgerRecordHistory：期初、现金Record/Revise/Reverse、买卖和成交冲销共享同一列表/详情。列表内屏按类型/金额或数量/时点对齐，外屏分行；行灰底、12px圆角、按压/焦点/裁切同轮廓。详情复用WorkspaceSectionHeading/RecordFields，内双列/外单列。来源原文、原始字节、完整标识在原始依据折叠内；长数字原样换行，未知不补零，冲销标明非新买卖，不另算现金/成本。

从真实触发按钮记录当时main滚动与焦点，详情定位共同阅读边距；明确返回及Android Back恢复原行/偏移。列表DOM保留；范围绑定identityOwner/location/account，记录原值发生变化、离开页面或关闭历史时清旧阅读。原账户录入表单DOM与dirty/preview/unknown门禁不改；正常草稿阻止直接换账户，测试先继续编辑并核对原值，再只清自己的合成输入后换账户，不越过保护。

只读测试发现原真实缺陷：恢复库禁用可写库的economic checkpoint，但run和snapshot仍分别按未ready拦截。economicReadBlocked现在统一这两处，仅可写库受原检查点状态约束；只读沿原Read→ledger.read，不启用写者。三宽9浏览器场景中，normal/readonly各8类记录共48条明细读取/来源/精度/返回、无来源/证券映射缺失、脚本文字不执行、只读无录入、换账户及关闭历史隔离通过；另3个可写pending场景仍不发read。读取路径只发open/fund_view/file_receipt/read，原快照与归档JSON保持。原LedgerEntryLayout四场景建立/预览/取消/确认/回执仍通过；TS和离线构建通过。截图初次聚焦旧输入导致列表预览位置不对，现拍摄前先聚焦历史summary并核坐标，不把该夹具修正计为产品返回修复。

Native最终b548d6d5… Debug QA已后台保数据更新，84即时文件/首装保持，76保护文件保持；新bundle两屏公共壳检查通过。没有Native身份/金融资料入站，账户历史成功链仍只有隔离浏览器证据。原3草稿2自选/全空恢复点保留，App后台内屏研究/9550撤销。ledger-record-verification.json汇总，完整软件尚未完成。

本批为实际组件的隔离浏览器单页预览，不作为确认设计稿或Native金融验收：

| 内容 | 内屏 | 外屏 |
|---|---|---|
| 历史列表 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/ledger-record-list-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/ledger-record-list-outer.png) |
| 记录明细 | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/ledger-record-detail-inner.png) | [查看](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/ledger-record-detail-outer.png) |

## 基金持仓摘要、确认字段与来源返回 — 2026-10-17

资产内基金的FundHoldingsPanel嵌入阅读采用FundHoldingPerformance＋FundHoldingFields，取消嵌入详情中的重复横向表与灰卡套卡；原非嵌入来源读取合同保留，无恢复独立基金中心/组合入口。摘要内四列、外两列；确认份额、成本、已实现盈亏、分红权益、历史订单净值/日期、未确认申请共用RecordFields内双列/外单列。金额按原字符串；ready中已知0明确0，blocked/unknown不补0，遮挡保持。权益不是现金到账，待确认申请不增加确认份额。原账户/目录/基金/订单/算法/指纹在来源折叠内，未增加金融运算或来源。

列表保留挂载，保存真实event.currentTarget、完整owner/account/catalog/fund键与点击时滚动；同名不同账户、两种行按钮返回不会按名称误找第一行。进入详情对齐共同阅读边距，离开模块清旧定位；被新读取移除的持仓不再恢复旧目标。计算订单仍沿FundProfitOrdersView原top-layer、完整summary/group/offset校验；触摸入口先聚焦真实按钮，原模态负责明确返回时恢复该按钮/偏移。订单Back优先80，持仓40，先回详情再回列表。

同来源重读保留原行及原筛选，busy/error明确上次读取，状态放内容末端，避免插入标题/字段前；离开、关闭非嵌入阅读或换父级location key清旧读取，取消迟到回包。三宽×显示/遮挡6场景验证四类持仓/同名账户隔离/0与未知权益、未匹配来源按钮禁用、原订单来源Back、列表DOM/焦点/滚动、重读/失败行与控制矩形不动、离开后不回填旧记录，只有读取操作。原持仓5项（明确storage/旧Native DTO回放）及原收益两屏完整阅读、遮挡、FX未知、订单更正/分页返回检查通过，TS/离线构建exit0。独立内/外预览已实际查看。

最终9de212a1… Android Debug QA后台同包更新，85即时文件/首装保持、76保护SHA保持，原3草稿2自选/全空恢复点保持；两屏新bundle公共研究壳通过，App后台内屏研究/9550撤销。没有本轮Native基金成功身份/持仓/订单来源验收。完整证据fund-holding-layout-verification.json；全软件全状态仍未完成。

本批单页为隔离浏览器实际组件预览，不是新增确认设计稿或Native金融数据：

- [基金持仓明细·内屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-holding-fields-inner.png)
- [基金持仓明细·外屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-holding-fields-outer.png)

## 基金账户现金来源、原件阅读与历史比较 — 2026-10-17

FundAccountCash复用WorkspaceFormSection/Actions/RecordFields、共用标题和ResearchDocumentBody。来源选择与现金输入分组，内屏双列、外屏单列，字段38/44px；原账户/原件标识与版本指纹折叠。原件独立阅读，明确返回恢复点击时滚动、真实按钮焦点和原输入DOM；切走基金业务页签清阅读定位，隐藏页不拦截Back。FundWorkspaceContext新增当前业务页签，原持仓页同样遵守实际活跃范围。

预览/历史共用FundCashComparison，金额与差额直接用原DTO字符串，不新增金融运算；已匹配/差额/未知区分，历史保留当时与当前比较。取消预览沿原revoke且保留输入，确认未知时仍锁定，完整/错属/精确by-id核对沿原回执校验。独立现金事实入口沿原Ledger，不自动填差额、不自动入账。

三宽×正常/确认回包丢失/只读9场景、原现金来源5、原持仓5与持仓布局6通过，TS/离线Android构建exit0。旧Ledger交接测试原先未点击懒加载对账入口而失败，改为真实点击后保持原账户/空金额/空依据与无自动入账断言。两张隔离实际组件预览已分别查看，来源英文为原测试DTO字节，未改写来源。截图滚动到按钮并检查其完整位于导航上方。非新增确认设计稿。

41673b857a0242cc… Android Debug QA后台同包更新，85即时文件/首装保持。更新前发现原AVD已退出；按同userdata、无窗口/无快照既有参数重开，冷启76保护SHA与旧包核对通过。新bundle内外屏公共壳检查通过，原3草稿2自选/全空checkpoint及76保护SHA保持；App后台内屏研究、9550撤销。Native金融成功身份/现金来源链未执行；浏览器成功流程不等于Native金融验收。fund-cash-layout-verification.json汇总。下一项基金交易确认的共用布局；完整目标未完成。

## 基金申请、确认预览与订单历史 — 2026-10-17

FundOrderPanel沿原写者接WorkspaceFormSection/Actions/RecordFields：申请信息、确认原件、本地撤回与终止原件分组，内双列/外单列、38/44px，普通灰底圆角。预览与历史复用CandidateFields，确认资料与当前/冻结持仓用相同字段类；金额/份额原字符串，不新增运算。来源标识、版本、算法、原件格式说明按需展开；候选摘要按种类/日期/状态展示，不以内部长ID当标题。申请/估算/终止输入为UTC日期控件，内部原毫秒字符串与请求Number值不变，0.100秒准确保留。来源原文字节不翻译或改写。取消/明确复选/结果未知/精确核对沿原流程，未增加平台下单、普通现金或成交写入。

FundOrderLayout.browser三宽×正常/丢失回包/只读9场景通过；同DOM草稿/业务页签矩形不动、字段38/44px、预览内双列/外单列、取消保留、一次明确保存、错属核对不清输入/精确核对清表、未知不填0均通过。原草稿/解析/Android文件选择/赎回22通过、原基金业务切换两屏通过，TS/离线Android构建exit0。相邻文件选择测试的最小候选fixture没有anchor；新阅读字段改为来源待核对，未改任何写入判断。两张独立实际组件预览已看，非Native金融/新增确认稿。

本批APK哈希见fund-order-layout-verification.json，Android Debug QA已构建，**尚未更新到模拟器**。既有AVD此前退出，本轮沿既有无窗口/无快照参数重开；当前launcher39580/qemu28204进程存活、日志启动完成，但无5580/5581监听，ADB设备缺失，原因未确认。没有重启ADB服务、清数据、重建AVD或新建第二实例；保留当前进程等待transport恢复。上一可验证安装仍为41673b85…；本轮重开后包与owner无法读回，不能称新包已安装或Native界面已验收。下一项结算与现金衔接共用表单；订单原件独立阅读/返回与本批Native仍欠，完整目标不缩小。

## 基金结算、现金衔接与共用原件阅读 — 2026-10-17

FundSettlementPanel接WorkspaceFormSection/Actions/RecordFields：结算原件、现金衔接方式、预览与历史金额采用同类字段，内双列/外单列、38/44px。外层禁用fieldset只承载纵向流程；实图发现旧业务fieldset两列把录入/预览并排，已按直接外层选择器纠正，新增预览完整在录入下方、两区同宽同左缘的断言。原始金额/费用/差额字符串不变，缺费用/未解释差额仍未知；创建与关联现金继续由原choice判定，不新增金融运算或写者。设备时区日期主显示保留毫秒，UTC原始值/标识折叠；原开发式“基金价值尚未进入总览”替换为真实口径说明，原件来源字节保持。

useWorkspaceSourceReading只管理本地阅读定位，WorkspaceRawSourceReading复用共用返回标题/字段并按原raw字节显示纯文本。订单独立确认/终止原件与结算来源/预览/回执原件共用；业务控制区保留挂载，阅读时隐藏，返回恢复点击时主滚动和实际按钮焦点。切出确认页签、变scope、来源消失/指纹变化或关闭根details会清旧定位，隐藏页面不抢Back；不自动取源、分页或确认。只读回执同样可读原件，原归档/确认/回执判断保持。

结算三宽×正常/丢失回包/只读9、订单三宽9（新增原件/同DOM返回）、原结算恢复/Android原生文件选择/解析隐私/草稿15、原业务两屏切换通过；TS/离线Android构建exit0。解析隐私旧测试改为实际“查看原文→返回”后检查相同原字节，不删原错误隐私/禁止发布断言。初次浏览器fixture错误使用仅顶层JSON排序比较嵌套choice，改用原sameFundDraft精确结构比较；未改变生产校验。内外两张实际组件图已分别检查，源英文/1970日期为旧隔离Native DTO，不是生产样例、新确认稿或本轮Native执行。

本批APK哈希见fund-settlement-layout-verification.json，Debug QA已构建但未安装。现有launcher39580/qemu28204仍活，ADB仍无emulator-5580；本轮没有重启、新建或清数据，没有创建9550转发或激活宿主窗口。上一可验证已装41673b85…仅历史证据，当前包/owner未重新读回，Native成功身份/结算/原件链仍未验证。完整目标不缩小；下一项基金期初持仓/待确认申请的同类布局，并保留Native transport缺口。

## 基金期初两次审阅与原件返回 — 2026-10-17

FundOpeningPanel接WorkspaceFormSection/Actions、共享FundOrderCandidateFields/ProjectionFields和原件阅读。录入内双列/外单列、38/44px；来源份额/日期在固定编辑组后展示，不把选中来源的长信息插入控件之间。候选/待最终核对/最终确认采用共同字段，期初明确成本与份额，隐藏不适用的估算/分红空行；版本缺失显示未提供，不猜旧算法。一般文字不恢复独立组合入口，保存后指向资产内基金。两次复选、取消、归档继续核对、精确唯一回执与原写者保持，未增加申购/现金事件或成本推算。

已确认声明与本人期初核对原文沿相同阅读hook；主表单保留DOM，点击返回/系统Back恢复实际按钮、点击时滚动与输入，切出确认页签不抢Back。本人生成的核对原文在阅读页明确区别于平台回单。只读待确认列表保留来源查看，去除原先仍显示的生成/归档继续操作；只读预览不显示发布操作，未改公共四页账号边界。

FundOpeningLayout三宽×正常/两阶段回包丢失/只读9通过；覆盖候选与最终两次审阅、两次取消保留成本、已归档原文继续、两阶段错属/精确回执、原件字节/滚动/焦点/同DOM、隐藏页不截Back、只读无prepare/archive/finish。隔离成本19.75与10份×净值2不同，验证不推算成本。原草稿/原生文件选择协议/解析隐私11、订单三宽9、TS/离线Android构建exit0。两张独立组件图已看；本次期初浏览器为基于原生命周期测试的隔离IPC fixture，不称Native核心新回执或真实金融验收。

本批Debug QA已构建未安装，哈希/细分证据fund-opening-layout-verification.json；固定APK输出替换上批构建，不额外复制缓存。现有39580/28204在本轮起始仍活、ADB无设备，本轮未重启/新建/清数据、未激活宿主或建9550。上一已验证安装41673b85…只是历史，本轮包/owner仍未读回，Native成功期初链未验证。下一项待确认申购来源/人工裁决的同类布局；完整目标保持。

## 待确认申购来源与本人选择 — 2026-10-18

FundPendingSource/Adjudication复用共同表单、操作、字段；录入/比较/预览/历史按相同模块组织，内双列/外单列、38/44px。来源版本/精确编号查询折叠，主区只留金额、截止、状态、原文定位与本人理由；协议代码、指纹、完整范围前缀按需读。Unknown界面改中文未知，原金额/超大整数文本与协议校验不变；不推算0、不改来源冲突/本人选择非权威语义。预览取消复用原revoke、保留输入，未知结果继续锁定后完整精确核对；没有新增订单/结算/现金写者或常驻入口。

WorkspaceArchivedSourceReading沿原ResearchDocumentBody显示归档文字/提取与元数据，不替换原件验证；共用阅读hook新增capture/show，将异步读取的返回原点保存在点击时，变scope/离开后迟到回包不重开。父来源区折叠先改变原生open、后发toggle通知，实测隐藏裁决阅读仍以90优先级吞一次Back；可见性资格作为原dispatcher的可选谓词，仅当前活跃/实际可见的阅读层参与优先级，原调用方默认保持。共同阅读与Cash源复用workspaceSourceIsVisible，关父区立即让给业务20优先级。同步effect试改未解决，已完整撤回；临时浏览器栈插桩已删除。

另实测来源→订单时父Ledger聚焦早于确认页懒挂载，订单详情不展开。改为FundAssetWorkspace收到明确orders/settlement展示目标后，在挂载后的共用openRevision处理展开/聚焦；原Ledger重复焦点effect移除，草稿/原业务/回执保持。

三宽×来源/本人选择×正常/丢回包/只读18通过，包含点击时滚动/焦点/同DOM、原件精确绑定、迟到回包、关父区Back、自然发现旧版本、取消保留、错属/不完整/精确恢复及无订单现金写入。原来源/裁决/现金26、现金布局9、真实Workspace退出保护三宽3通过，TS/离线Android构建exit0。原Native DTO为隔离浏览器回放，非新Native金融执行。四张内外组件图按页分开检查；样例定位/理由英语为原DTO字节，不翻译或写回归档。

MobileBack.interaction旧三项在改动前后都是0/3，同失败名对照fund-pending-mobile-back-baseline-comparison.json；包含旧全部功能返回预期/已废弃资产可视化名称，另一个未决草稿返回未进入预期状态；当前不称全套返回已绿，后续按确认导航更新验收。新真实退出保护浏览器3与18新流程均绿，不能覆盖此历史红项。

新Debug QA已构建未安装，hash与完整收据fund-pending-layout-verification.json；固定APK输出替换上批3df97e3d…，未额外复制整套缓存。39580/28204仍活、ADB列表空，本轮未重启/新建/清数据/置前宿主或建立9550。最后可验证安装41673b85…仅历史，当前owner/package未读回，Native成功金融身份/来源链未验证。下一项待确认赎回与实际现金来源的同类布局；整体目标未完成。

## 待确认赎回与实际现金来源 — 2026-10-18

FundPendingRedemption/FundActualSettlement复用WorkspaceFormSection/Actions/RecordFields、fund-pending-layout及WorkspaceArchivedSourceReading。来源选择/数值依据/比较/历史按共同模块组织，内双列外单列、38/44px；来源下拉用序号、名称/金额，完整声明/基金/现金/原件/指纹在已选来源标识中展开，历史标题使用保存时间，收据仍可核对。中文未知及已知原因映射只改显示，不改原协议校验、十进制字符串、超大整数截止或计算；份额不换现金，共享现金只核一次，各结算分配不合计成多笔现金。

两页接原共同阅读hook：保留控制区挂载，原件独立阅读；返回恢复点击时滚动、触发按钮焦点与原输入DOM。异步历史原件沿原account/profile/owner/SHA绑定验证后展示；换业务页后迟到回包不重开，关闭父区后Back实际回持仓，不由隐藏阅读拦截。取消来源预览沿原revoke保留输入；待核对结果继续锁定，完整/错属/精确核对沿原回执，不自动重写。readonly只读历史，不显示录入确认。没有新账本、订单、结算或现金写者。

三宽×两页×正常/丢回包/只读18、原赎回/实际交互20通过，失败/跳过0；TS/离线Android构建exit0。原交互继续覆盖现金归属/去重/分页、未确认/跨账户声明排除、缺金额与超大整数及错原件拒绝；浏览器重放旧Native DTO，不代表本轮Native成功金融执行。四张实际组件图分别检查，不改写来源英语或原件字节。fund-independent-layout-verification.json汇总。

2e34e4718f07d825… Debug QA只构建未安装；原39580/28204仍活而ADB无设备，本轮未重启/新建/清数据/置前。最后已验证安装41673b85…仅历史，当前owner/package未读回。历史MobileBack三项0/3保持未验收；前序共同阅读/退出证据复用，不因本批18绿而掩盖旧红。下一项基金平台/来源管理布局，完整目标未完成。

独立预览是隔离浏览器实际组件，不是新增确认设计稿或Native数据：

- [赎回来源·内屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-independent-redemption-inner.png)
- [赎回来源·外屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-independent-redemption-outer.png)
- [实际现金来源·内屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-independent-actual-source-inner.png)
- [实际现金来源·外屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-independent-actual-source-outer.png)

## 基金平台、账户配置与声明来源字段 — 2026-10-18

FundPlatformStatus只呈现原FundView，不拥有连接认证或账户状态；本地历史配置/独立账户分组、中文状态、标识按需展开。FundPanel配置与归档接WorkspaceFormSection/Actions，声明接RecordFields，内双列/外单列38/44px。平台和账户同排，别名和理由同排，权限/明确确认独占行；原三类选择/禁用/草稿替换回调保持。导入字段规格折叠，主区保留文件、权限与原归档动作；未新增常驻入口。

声明范围/状态中文化，份额/净值/日期按共同字段读，原范围/UTC整数/标识/指纹/算法折叠。原件与原始JSON/抄录文本仍由原组件/原字节呈现；解析反馈、成本未知和差异语义不改，去掉旧组合总览表述，不增加金融运算。实际图发现旧section多套一层border和24pxpadding，移除后字段同左缘，并增加几何回归。未知原因保留原标识可展开核对。

三宽×正常/配置丢回包/只读9、六文件原交互20、相邻赎回/实际来源18通过，失败/跳过0；TS/离线Android构建exit0。初次成本测试缺原快照环境路径，按原要求传g09-cost-native-snapshot.json后通过；不是重新生成金融结果。浏览器含慢读/失败保持DOM/值/布局、草稿替换取消、配置错属锁定/精确恢复且单次写入、声明原文/取消/明确确认/精确读回、只读无写。四图分别检查，旧来源及配置在隔离传输中回放，不当新Native金融执行。

45faf2d70e9257dc… Debug QA已构建未安装，fund-platform-layout-verification.json汇总。本人39580/28204活而ADB空，本轮未重启/清数据/置前；最后已验证安装41673b85…仅历史，当前owner/package未读回。优先恢复本人AVD连接并检查当前bundle，再接原件归档/手抄/OCR布局。历史Back三项0/3、其他域与全应用全状态缺口保持，完整目标未完成。

以下每个链接仅一页实际组件预览，不是新增确认稿或Native金融数据：

- [账户配置·内屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-platform-config-inner.png)
- [账户配置·外屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-platform-config-outer.png)
- [声明来源·内屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-platform-source-inner.png)
- [声明来源·外屏](C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou/.runtime/ui-implementation-20261014/fund-platform-source-outer.png)

## 切换行为

- 同级研究分类：先定位共同顶部再显示目标；原分类选中、内容读状态和草稿由原所有者管理。不要把上一页滚动值直接套到下一页。
- 进入详情/编辑：从详情顶部阅读；明确返回时恢复原列表/阅读偏移与触发焦点。离开模块、换账号/普通资料来源或目标失效时丢弃旧返回位置。
- 加载、空态、失败与筛选：保持标题、分类、工具栏原位；状态只改变内容区。保留可用旧数据和真实失败信息，不用清空页面遮盖失败。
- 内外屏切换：只改变列数、换行与触摸尺寸，不更换业务组件或重复创建来源/账本。滚动区预留稳定滚动条，关闭浏览器滚动锚定导致的意外位移。

## 本轮落实与剩余验收

研究四页已复用同一标题结构；本轮将分类从独立实现接到共享页签，移除研究页对公共品牌栏/导航/搜索的重复覆盖。公司研究加载提示移入内容槽，避免读取时顶开表头。浏览器验收覆盖两个屏幕宽度下研究四页切换、每个分类按键矩形、筛选选中宽度、搜索/空态和日志编辑返回。

估值模型、盈利预期指标/年度、现金质量期间/趋势年限/趋势指标现共用`WorkspaceSectionTabs`，不再各写选中样式；外屏最小44px。三宽18组验证选中/键盘/焦点/尺寸稳定，`financial-controls-browser.json`仅是布局预览组件证据，不能证明财务来源与数值已接通。

目录读取已落实同范围保留原行，失败标明上次读取内容；owner或完整声明变化时立即隔离旧内容。两屏实际组件浏览器核对了初读、返回重读等待、失败的标题/工具栏/表头/行/最近记录位置，收据为`research-directory-refresh-browser.json`。

共用`ResearchSelect`已补内容尺寸/可视视口变化避让、无滚动焦点恢复；三屏验证长列表、键盘选择与关闭，收据`research-select-layout-browser.json`，仅组件隔离浏览器证据。

资产“更多”统一`useAnchoredDisclosure`与`workspace-action-menu.css`：原details及回调保持，统一定位/大小变化避让、方向键、Esc焦点返回及外部关闭；白面、常规字重、普通圆角行与同轮廓反馈。基金离开/锁定、券商换来源或owner关闭旧菜单，父级资产概览只处理自己的菜单，不重复接管券商子菜单。

`AssetMoreLayout.browser`三屏四入口12场景通过；两券商与资产概览逐个进入收益/配置/风险并返回原资产偏移。基金预览仅证明菜单布局/关闭，其onAnalysis为预览回调，不计入功能闭环。券商隔离组件来源为空，仍是原实际分析页与返回流程，不证明真实金融来源。原`AssetAnalysis.interaction`13项及TS通过；首轮裸innerWidth导致13项失败，改window属性后恢复，未修改原13项断言。收据`asset-more-layout-browser.json`；盈透内屏和基金外屏独立图均已查看。

基金来源阅读现采用原`FundSummaryPanel`＋共用返回标题/字段/操作，`FundAssetWorkspace`只负责阅读状态和原位置焦点：不再强制切换到对账；来源页隐藏概览操作及业务区但不卸载。原范围编辑草稿和业务组件生命周期保留，退出/保护态清理来源定位。

`FundAnalysisReturn.browser`两屏三类分析6路径及来源返回2路径通过（原组件组合、隔离空来源；挂载输入连续性样本不是实际交易草稿验收）。原`FundProfit.browser`两屏2场景保持绿：收益来源/遮罩/缺汇率/币种切换/计算订单/持仓返回。TS通过，来源内外屏独立截图查看；当前无Native或真实金融数据证明。最初来源与业务同时显示的回归先红后绿。

估值更多也接`useAnchoredDisclosure`，通过selector定位原版本表单；仅当菜单原控件aria-controls精确关联ResearchSelect对话框时，才将其作为子层处理。原版本、价格观察和来源操作保留；表单操作灰底400字重44px；长公司名不挤压价格标签。

`ValuationMenuLayout.browser`三屏先复现内屏菜单底部约726px超出641px，再验证修复后的屏内定位、归档版本选择且父层保持、键盘关闭、来源返回原偏移/可见更多焦点，仅原valuation_view读者。原资产菜单12场景、估值交互1、完整估值浏览器两屏2场景及TS通过。收据`valuation-menu-layout-browser.json`、`valuation-menu-regression/valuation-workspace-browser.json`；内外独立图最终查看，无Native/真实金融数据证明。

真实访客工作区的资产来源导航已去重：Guest业务组件拥有唯一来源栏，外层只给非访客保护占位提供共用AssetSourceTabs。全部功能基金快捷入口与设置/归档/录入/恢复/功能审阅文案统一“资产→基金”，不改原funds ID。两屏实际工作区路由、唯一来源、五导航、四公共页检查通过，收据`asset-entry-routing-browser.json`，独立图已查看。

功能审阅保护态转换会清私人草稿/状态并拒绝旧保存回包；按navigationOwner重建组件避免同版本跨身份继承。PublicFeatureReview2/FeatureReviewAccess2/纯组件回执2通过。IdentityGuest4、WorkspaceNavigationResume8通过；旧测试按实际首页图和可见入口更新，原私有读取/错误/门禁断言保留。**宽身份财务回归仍19/27，8失败；完整回执集成第3项失败、后续中断；未将专项绿当完整交付。** 访客资产保护提示和个人返回旧布局现已落实：AssetAccessNotice只提供一处原验证入口，灰底常规字重/内36外44，空态不重复登录按钮，来源区与提示仅父级16px间距，Guest画布沿canvas-gap。真实工作区两屏验证跳转原账号页、两级返回原基金来源；IdentityGuest4及TS过。AssetAccess首次5/8；随后按真实设置分组/安全展开/研究一级估值入口更新，补浏览器RAF及运行错误捕获后8/8通过。原私有授权、撤后台、迟到及无效回执断言保持；显式engineering注入仍只允许验证后挂载，普通产品不恢复工程入口。

关于页共用`WorkspacePageHeading`及二级白面，内三列/外单列元数据；父级给实际返回目标，个人入口只有一处返回个人中心，原设置入口仍返回设置。诊断保持折叠只读，缺少构建信息明确未嵌入。`AboutLayout.browser`两屏唯一标题/返回、105/72px页头、无主品牌/导航、诊断展开/关闭及实际返回通过；PublicFeatureReview2/TS过，独立内外图查看。

功能审阅页复用二级页头/白面，长功能状态/理由默认折叠，入口两行预览可展开全文，内双列/外单列，公共目录不留私人选择空列。保存/放弃与结果在共用操作区，原回执/冲突/原版重试及保护态清理保持。共用secondary-workspace-page显式清margin/border/background，修复section继承旧通用白框/24px上距，与div宿主一致。

`FeatureReviewWorkspace.browser`两屏真实Identity＋原写者、隔离IPC错误回执拒绝/保留草稿/原revision重试/精确回执成功/返回，以及公共目录只读单列/折叠/无溢出通过。FeatureReviewReceipt原前3项（含原失败Identity集成）已用当前入口绿；其第4项偏好完整映射保存尚未完整验，不称全集。PublicFeatureReview2/FeatureReviewAccess2/About两屏/TS过，内外最终图查看，无Native/真实设置写入。

其余保护态、复杂弹层、全部长文本/字体放大状态及当前Android安装版仍须分别核对。不得从上述专项检查推定全部页面、真实数据或Native已完成。

报表口径/AI/隐私设置复用共用字段、操作、白面，币种中文名保留原代码。真实Identity旧Ledger设置曾位于共用页头前，使AI/隐私切换页头向下约1410px；现只在data组显示旧面板，其余组隐藏但保留挂载/草稿与来源portal。PreferenceSettings.browser两屏三组页头/白面几何一致、跨组币种草稿与原四次偏好保存/完整审阅映射、返回通过，TS绿，独立图查看。数据备份组仍需统一，旧FeatureReviewReceipt第4项DOM夹具未结束已终止，不称全集通过；真实浏览器证明单列记录。无Native或真实资料验证。

数据与备份模块：共用设置页头后依次普通资料、私人库/备份恢复、偏好配置。SettingsDataPortal只放置原Ledger持有组件，永久目标保持挂载/草稿，旧Ledger设置外壳不再占位。RecoveryPanel复用字段区/操作区，内双列/外单列38/44灰底，文件选择按钮同轮廓；错误去Error前缀保留原因。SettingsDataLayout.browser两屏真实Identity/原Ledger、隔离锁定open与recovery_list、跨组原草稿/DOM保留、页头/首卡坐标与无溢出通过；非真实恢复/备份生成证明。Backup4/RecoveryResearch1/Configuration7/Ordinary9共21、AssetAccess8、TS和前序偏好两屏过。独立settings-data[-recovery/-configuration]-inner/outer图逐张检查，无Native更新。旧账本其他设置还需按新分组重整，工程模拟/旧固定模型文案不可恢复。

账号恢复/登录设备子页沿account-security-native-v2层级、共用页头/白面/动作；设备列表独立呈现原回执，长名称/状态/撤销分列，全局li边框和上距显式清除。设置草稿注销取消后回实际功能审阅/报告币/监测组，金融/文件不确定优先级保持。根请求反馈曾处理中推页头50.09px；workspace-operation-feedback改固定状态区，来源只读提示仍原流。AccountSessionLayout.browser实际Identity隔离两屏访客/成员4场景：坐标/延迟busy、原devices/check/revoke、禁用与长名、恢复/登录返回及两设置草稿原拦截/返回通过；原configuration status仅空读取。TS/公共4/保护8过，独立设备/恢复/处理中图实际查看，无Native/真实会话操作。旧宽身份8/DOM生命周期夹具缺口不据此取消。

登录入口：Identity原提交/授权/清理不变，去旧双栏介绍与重复开发说明，改共用字段/操作；连接原因details、已授权身份原key与禁用、密码恢复原入口保留。错误固定反馈改非拦截文本，键盘聚焦可滚动/Escape失焦；原request_reset/reset_password结果不再误按private_identity隐藏，boot锁定提示仍不进入公共页。IdentityEntryLayout.browser两屏×ready/offline4，原失败回执/敏感输入清空/离线范围/键盘与点击/坐标/返回/无finance通过；AccountSession4场景、原CredentialFailure1、公共4/保护8/TS过。仅合成失败路径，不证明成功登录/真实重置/Native；独立登录内/失败外/恢复外图已看。

盈透连接模块（C02）：数据与同步原资产/文件组提供既有券商连接子页，SettingsBrokerPortal永久目标只改变原Ledger凭据组件的DOM位置，原identity/unlocked/!readonly条件与原SDK写者保持。标题/白面及Return/MobileBack回数据与同步；共用字段/操作，内双外单38/44，状态与可见Token文案中文，内部引用/选择器保持。原功能审阅ibkr_token_private_store同ID同步名称/路径。BrokerConnectionLayout.browser真实Identity/Ledger/原组件+隔离IPC两屏访客成员4：先读/确认set/delete/同owner引用/清输入撤确认、返回原DOM草稿、访客无凭据请求、空财务仅open/fund_view及无溢出过。原Broker5、保护8/公共审阅2/TS过，独立内外图查看，无真实凭据/安全存储/券商服务或Native证明，连接与完整查询配置仍未完成。

本次会话自动观察归C06通知/执行范围，经永久SettingsSessionPortal迁原Ledger组件至通知设置，公共指标/提醒入口无新门禁。通知权限由原SessionNotificationControl验证后的回执投影，重读/外owner/保护态未知；卸载后迟到回包generation忽略。原状态/停止/授权/不重提协议保持。任务卡内双外单，标识/原失败原因与长系统授权范围折叠可读。设置分组宿主清旧section外框/内距/上距，白面由子模块持有；首白面154→105内、外72（先红后绿），已有preference卡排除。SessionNotificationLayout.browser真实Identity/Ledger隔离两屏访客成员4、原读/停历史保留/权限/跨组同DOM/外owner拒绝通过；无OS enable/真实任务。原Scheduler2/Notification11、保护8/公共4/TS和相邻Broker4/AccountSession4通过，独立会话/通知控制内外图查看，Native未更新。

AI服务配置（MC-17/C05）：原AiPanel可选settingsOnly由原Ledger持有，通过SettingsAiPortal首次进入AI页才挂载，此后跨组保留；原职责/风险/准备阶段与AiServiceConfiguration一套状态，不恢复模拟任务或旧固定总链文案。ServiceSettingsContext.route沿原identity_ai_route读取；保存API/引用/回执未另建。共用字段/操作，内2外1、38/44，中文状态和费用未知。读失败/保存未知提供主动重读、旧回包按routeKey含重读版本忽略，不自动再保存。AiSettingsLayout.browser真实Identity/Ledger原配置隔离两屏AI开关4：惰性读/原草稿节点/精确元数据保存保留其他职责/错误回执拒绝禁重发/主动重读/关闭只读/无外发无凭据写通过。原AI16/保护8/偏好两屏/TS过，独立开/只读/字段图查看，无Native/真实Key/调用验收。任务创建与调用记录的完整新布局仍缺，不以配置完成外推整套AI。

公开后台任务（N02）：OrdinaryTaskDirectory消费原watch_view，内三列外任务/时间+状态/箭头，灰选中普通圆角76px；原单选状态与隔离存储不另建。OrdinaryWatchPanel任务阅读复用共用SectionHeading/RecordFields，完整原标识/链留来源展开；表单共用Section/Actions，隐藏不卸载；原点击时滚动/焦点/草稿节点返回，MobileBack一致。原prepare/confirm/未知/取消保护和收件箱选择不变。OrdinaryTaskLayout.browser真实Guest工作区/原OrdinaryResearch只读SDK+原隔离Native归档两屏有/空4：私资锁定无私账本、原JSON不变、仅accounts/watch_view/valuation_view/typed_decision_view，原稿/行焦点/滚动/灰选中/无溢出通过；原选择9/业务4/TS过，独立列表/详情内外逐张看。研究“AI任务记录”仍误导普通任务页，公开AI任务/调用记录未接，不以本批完成替代，不能改成私有登录门槛。

共用阅读标题补长文本规则：标题min-width:0/任意长词换行，返回按钮不收缩且不换行；当前身份AI任务详情去旧section边框/内距。AiTaskRecords在原私有设置AI页主动ai_view读取，不是公开研究AI记录；同身份、作用域和迟到回包隔离，详情/原行焦点滚动返回，无写入/重试/外发。只读恢复状态强制服务编辑只读。原G20隔离归档两屏×开/关/只读6场景、长标题返回槽和无边框断言通过；归档前后未改。TS、AI16与记录隔离2绿；同一Node test调用曾报Vite HMR端口占用警告但18项全部通过，后续DOM套件仍按串行运行。重新检查四研究页及共用外壳两屏20项、研究阅读三宽36项均过；图逐张查看，未合图。真正公开AI记录API/schema仍缺，本批不替代。

个股走势期间现复用WorkspaceSectionTabs，保留原quotePeriod/onPeriod。SecurityLayout.browser三宽15条含全部期间点选后矩形稳定、外屏所有可见共享分类至少44px/组16px、来源原滚动/焦点返回及无横溢出；旧26/32/44混用先红后绿。内外/320px独立图实际查看。原SecurityOverview4、TS、HomeWatchlistReading两屏真实公共组件返回/草稿/原自选写者、MarketReadingLayout两级来源返回/分类、WorkspaceListLayout两屏20含公共主页触控高度均通过。原归档/真实数据/Native未操作，仍缺全状态验收。

已归档来源（C02）复用RecordFields/FormActions：元数据/历史和口径折叠，内双区域/外单列动作36/44、中性灰普通圆角；原读者/分页/回执隔离不变。宿主data-sync移两条旧按钮覆盖，实测44px/normal字高先失败后修。SourceFileOrigin仅当前来源详情→holdings临时返回；Owner/保护态/离开路径失效，原滚动与触发焦点恢复，Android Back同路，不改变FileFlow独立草稿/确认。SourceSettingsLayout.browser原Identity/Ledger/FileFlow+隔离只读SDK两屏入口返回、读/失败/重试矩形、元数据、精确文件打开、两种返回、原对象未变通过；独立图查看。TS/原来源2/AssetAccess8/导航8通过。目标FileFlow仍旧投资终端布局，空账户夹具检查点状态不证明Native完整文件导入；下一批必须落实其原流程新布局，不能用来源列表绿替代。

文件核对（归档来源路径）：FileFlow两白面来源文件/映射核对，共用字段/操作36或38/44，新导入/格式帮助与原件元数据折叠，移除16条无关静态开发审阅，资产估算文案保留原回调。SourceFileReadingContext仅布局投影，原Ledger控制器/草稿挂载，隐藏旧头/账户维护/账户总览及无关区；已有人工preview保持可确认，账户结果导航退出文件专用呈现。返回栏与内容面等边距，真实checkpoint错误仍可见。原36与AssetAccess8/TS过，最终copy对应3项过；SourceSettings两屏旧头隐藏/两卡/字段高/边距/源ID/返回绿，FileFlowLayout两屏原同形合成映射→预览→取消保映射→理由复选逐行决定确认→回执重读不重复确认，36/44无横溢出。初浏览器夹具多加confirmed顶层误失败，核原decisions形状后绿，生产协议未改。独立原入口与确认预览内外截图查看。活动报表/现金/证券定义复杂状态和非归档路径旧Ledger仍需落实，Native/真实数据未验。

活动报表现金：原ActivityCashImport/Compare统一FormSection、Actions、RecordFields；主界面显示金额/候选与结果，原文SHA/时间口径/原入账及冲销事件来源折叠，原source/owner/time/receipt/uncertainty/确认控制器不改。ledger-receipt默认flex导致混排，模块显式block。共用操作组外屏stretch让同排长短按钮等高（实测44/56红→同高绿）；共用日期date/time/datetime字段固定共享高度（实际FileFlow中38/40红→38绿，外44）。TS/原现金4/文件36通过，最终现金4/相关文件11通过；ActivityCashLayout最终原FileFlow/V5同形合成样本内外完整预览取消/显式入账/冲销回执/只读差额比较/改依据失效、原对象不变/无横溢出绿，FileFlow基本两屏回归绿。独立预览/冲销/比较图逐张看。仅隔离样本传输，不称Native或真实金融写入；原文长表与全异常状态仍缺。

活动报表原文：ActivityStatementSources仅FileSummary投影替换FileFlow重复块，四类共用Tabs，旧v3两类/v4三类/v5四类；FileFlow原完整ID/SHA/parser key隔离。内表格外字段名行卡，完整十进制/币种/行号保留，不排序求和或写账；只读区域滚动/焦点轮廓与DOM保持，不卸现金业务草稿。null/缺失/可识别空行/未识别和汇总明确分开，不能空数组推定原文不存在。FileFlow通用button样式排除共享分类，避免10px动作角覆盖999px选中。原36过，英文Data/Order测试改核9个源单元格原值；最终原文2/现金4/TS过。实际FileFlow两屏10场景（完整/缺失/null/空/v3）验证长56行和长小数/跨币、只读分类/键盘/矩形/滚动节点保留/现金草稿/原对象不变与全部现金流程；初工具分类放浮动导航下面导致点击避让位移，放安全可见区再测，非产品修复。独立activity-source-positions-inner/outer.png已看；无Native/真实金融证明，其余录入/全部异常仍缺。

账户期初/事件：Ledger复用FormSection/Actions与预览RecordFields，原input构造/decimal文本/required/readonly/busy/preview/confirm/receipt scope不改；内2列38/36外1列44。只隐藏与外任务标题重复的组标题（group aria保留），账户概览/工具栏白面，口径折叠；取消旧终端重复头。SettingsSourceReturnContext仅UI已有返回栏布尔，归档账户路径唯一返回标题；默认账户页返回资产。原自跳按钮实接原已保存来源控件focus且保账务草稿。旧ledger-preview dl display:block让computed grid列数无效，核查后明确display:grid红→绿。LedgerEntryLayout.browser真Identity/Ledger+隔离SDK合法空经济检查点读取，两屏有效/错令牌4场景期初/焦点/来源返回同DOM草稿/预览取消/显式确认/回执读、错属不替换/取消锁/正确回执恢复与不重confirm；原文件对象不变，事件五类型只布局无横溢出。原预览6/保护8/来源两屏/TS过，独立图已看，无Native或真实金融证明。证券修订及全事件写入/未知状态仍未完成。


证券修订及历史（MC-19界面、原证券身份发布合同）：SecurityRevisionPanel与FoundationHistory改共用FormSection/Actions/RecordFields，内38/36双列、外44单列、普通圆角白灰；解释与来源JSON折叠，完整版本列表只显示真实已知字段，不从当前映射补造历史证券名/日期。原security_history/foundation_recover与发布指纹、owner、proof、版本完全核对保留。SecurityRevisionLayout.browser真实Identity/Ledger原入口+隔离SDK，两屏valid/migration/lost/readonly8场景：替换草稿显式丢弃、取消保值、确认checkbox、同上市修订与新上市revision1、丢失响应后错误发布指纹继续锁定/精确回读才清草稿、不重复发布、只读历史；控制台/页面/响应无错误，receipt security-revision-layout-browser.json，内表单/外预览/外历史独立图看过。发现刷新choices直接取新revision可把旧字段套新版本，新Scope行为测试先2红，选择身份时冻结selectedRevision；已知旧版本禁止新prepare/publish但保草稿/预览和cancel，显式丢弃重选才按新版本。SecurityRevisionScope2+原FoundationDraftLifecycle9串行11绿；静态证券合同/TS0。共同FX历史只共享布局，尚无FX浏览器图，不外推完成。

来源历史（C02，只读原链）：SourceHistory分来源/回执和历史现金两个白面，FormSection/Actions/RecordFields共享38/36/44；状态槽保留、原始字段/SHA/逐行确认折叠。新增sourcesLoaded/cashLoaded仅区分未读和读空；原file_sources分页、file_receipt精确file_id/epoch、cash_reports/错误路径不改。金额始终源字符串，matched/difference中文状态，未知reason仍显示；原始状态/账户/fileid可展开。SourceHistoryLayout.browser真实Identity/Ledger原设置归档账户路由+隔离SDK，两屏×normal/readonly4场景通过：读取中/有回执/无回执/读取失败再读，分页控件矩形不移，元数据完整、现金大数小数/未知/空状态，零金融写入且源对象不变。实际computed发现根节点同权重被旧ledger-shell section覆盖白底1px边框，根选择器增加section权重，最终透明0border/24gap断言绿；两白面分开预览，不把截屏滚动的标题遮挡当产品布局。收据source-history-layout-browser.json、source-history-files/cash-inner/outer.png。当前只源码/浏览器，未部署Native。


成交/负债现金配对（MC-19维护界面，原配对业务合同）：TradeCashPanel/LiabilityCashPanel共用FormSection/Actions/RecordFields与CashPairingSummary/Comparison（仅报告计数/前后投影，不计算现金），cash-pairing-layout.css同38/36双列、外44单列/计数三列、白面普通角/灰控件。来源ID、现金root/event和汇率观察/context/path折叠；状态、原十进制金额、未知、时点与fx_issue保留可见，孤立关联按原数组显示，不解释成资金变动。可见FX字段中文化，aria沿原名称并补select固定名称，避免label包含动态option导致定位失效；原草稿/读取/prepare/confirm/cancel代码未改。
CashPairingLayout.browser原组件+真实共用样式，两屏×trade normal/cross/readonly与liability normal/readonly/blocked=12；另原Identity/Ledger实际设置/归档账户/账户选择→TradeCashPanel两屏=2，共14场景exit0，收据cash-pairing-layout-browser.json。读失败/重读矩形与输入保留；配对preview/cancel保draft/checkbox显式confirm/撤回preview+confirm；cross指定3600秒与EUR,USD原助手转3600000ms，无手填汇率；只读和blocked只有read；原对象不变、无横溢出、无console/page/HTTP错误。实际来源返回再入同DOM/值，再走原写者；源金额不转换。初实际夹具read返回null snapshot造成自动read循环，日志明确定位后补原read合同完整Snapshot并限制<=2次，生产读取无改；Ledger包装错误为原通用错误，浏览器按原包装验证，不改业务错误层。直接壳补实际ledger-entry-layout.css以匹配外边距，截图等待read真正结束，不捕处理中。内trade form/外liability preview图实际独立查看；原TradeCashPanel1/LiabilityCashPanel2/tradeCashRead1/liabilityRead6串行10项与TS过。结果只证明隔离合成传输与真实原组件/入口，不证明Native持久化；取消失败/未知确认全恢复、全事件、FX视觉及其他维护工具尚缺，不能称全界面完成。


负债历史与事实（MC-19维护布局、原版本化历史/精确恢复合同）：LiabilityPanel的读取、历史声明/修订/撤回、追加事实、冲销、历史/事实预览和结果核对接FormSection/Actions/RecordFields，liability-layout.css统一38/36内双列/外44单列、普通角灰白；指标内4外2，比较内双外单且各侧指标2列。长依据全行，原始记录/历史事件保留SavedFoundationRecord，精确ID折叠；非可用投影显示未知，不用0代替。原controller/helpers/请求/JournalDraft/only exact foundationRecord clearing均不改。恢复section去旧1px边框，保留可见不确定/锁定原因。
LiabilityLayout.browser直接原组件+真实样式，两屏normal/lost/readonly6场景最终exit0：normal读blocked→声明preview/cancel保输入/明确勾选confirm→借入preview/cancel/confirm→冲销preview/confirm→历史修订/撤回，原history null固定未知；4类型切换不移字段，读失败再读保值矩形，日期字段38/44。lost fact保存响应丢失，错误同ID但完整内容不同的record继续锁定/禁止取消并保金额，只发一次confirm，精确owner/query/event回读才清空；readonly零字段零writer只read；源对象未改/无横溢出/console/page/响应错误。fixture投影为固定样本不是金融引擎，未改原账本。初reverse确认后preview先隐藏而load尚未返回，旧列表断言提前失败；等待原load完成再断言，并非修改业务。结果核对的role为alert，测试按真实role检查。原LiabilityPanel2+FoundationDraftLifecycle9串行11项/TS0。receipt liability-layout-browser.json；liability-{history-preview,form,fact-preview,recovery}-{inner,outer}.png独立，内form/外fact-preview/recovery实际查看。应用资产路由沿原Ledger第578行保持，本批未做全应用资产入口浏览器验收，也无Native/真实负债写入；取消请求失败的完整恢复仍待，不能外推全软件全异常完成。


行情快照（MC-19维护及阅读，原快照选择/冻结合同）：MarketQuotePanel接FormSection/Actions/RecordFields，market-quote-layout.css统一字段内38/外44、操作36/44；目标、知识截止、公司行动口径/理由、来源选择、只读已存ID分组。导出MarketQuoteDetails共享读取布局，价格/质量/覆盖/时点/日历/公司行动可见，证券/输入ID/原始质量/指纹在折叠内；未知枚举主区不直接暴露原始英文，原值仍可核对。候选双列/外单列，原excluded/limited/selected/256限制/分页与run/clear/matchesMarketQuoteReceipt不改；开发版本策略文案改业务描述，原输入策略不改。MarketQuoteLayout.browser原组件+真实样式两屏normal/blocked/lost/readonly8场景exit0：accounts读失败/重读保理由矩形、报价和日历分页精确选择集合、不允许勾选excluded，prepare→cancel保选择/理由→复选显式confirm→同ID完整快照正常重读；blocked不能confirm，lost错误完整内容继续锁/保输入/不能cancel，精确foundationRecord恢复后清草稿且publish仅一次；readonly仅snapshotread，SHA和完整来源折叠可读，源对象不变、无横溢出/console/page/HTTP错误。初datetime fill秒格式被Playwright判malformed，改合规分钟输入后绿，生产utc解析未改。receipt market-quote-layout-browser.json；market-quote-form/preview/snapshot-inner/outer.png独立，内form/外preview已查看。仅直接原组件隔离SDK，无全应用入口/Native/真实金融证明。

跨币参数与汇率归档（C02原文件归档/MC-19共用模块）：CurrencySummaryPanel原状态/控制器/sha/command_id/1KiB/许可与精确fx_archive_receipt不改，新增跨币参数FormSection与Actions，currency-maintenance-layout.css；汇率原文归档共享字段/操作，中文filepicker触发原fileInput.current.click、原input/ref/onChange保留。技术JSON keys在格式帮助内，字节不翻译，回执反馈中文化；草稿标签去旧“组合”改资产。FoundationHistory证券+汇率同foundation-history-records卡，security旧class兼容保留；FX可见名称汇率，卡显示币种对/依据，ID/原JSON仍完整折叠。FoundationDraftLifecycle旧permission通过file.parent找checkbox过度绑定结构，改用新增稳定aria“确认汇率文件权限”，行为与断言未减；按钮名称同步中文。FxArchiveLayout.browser原CurrencySummary+真实样式两屏normal/lost/readonly/empty/foreign10场景exit0：真实filechooser事件选合成JSON→权限/理由→原bytes+command_id归档+精确回执清原input与草稿；lost错hash锁定/只写1次，exact恢复；readonly/empty/foreign onlyhistoryread，合法owner/historyscope、完整原文、读取失败清旧结果/再读恢复，外身份不展示。中文picker初位于label内导致名称包含父文本，明确aria名称后真实chooser通过，未绕过点击；Promise.all避免未处理事件等待。日期/参数/理由38/44、picker38/44，内2外1，历史卡内2外1；源对象不变、无横溢出/console/page/HTTP错误。receipt fx-archive-layout-browser.json；fx-archive-form/history-inner/outer.png独立，内form/外history实际看。原FoundationDraftLifecycle9串行+TS0。完整跨币复杂Result/冻结报表仍欠，不能把参数和FX验收外推全汇总/全Native；未操作设备/真实数据/凭据。


跨币资产/净资产及冻结历史（MC-19阅读、原summary/frozen source合同）：CurrencySummaryPanel.Result与LiabilityOverview共用RecordFields/Actions/financial-report-read.css，内账户双列外单列、字段内2外1；FinancialConversionRead仅展示原amount/rate/status/IDs，不重算FX/金额，状态中文映射依core fx_reporting ConversionStatus的native_currency/direct/explicit_path/not_available，未知原状态/issue在来源折叠保留。原Decimal文本/交收现金/未交收影响/term本金/源字段保持，主未知不归零；完整资产报表记录保留原JSON。LiabilityOverview去废弃“组合页”指引，改账户维护，原精确账户callback保持。
原两份重复history map合为同一“冻结净资产历史”入口，一个item内包含原Result frozen、来源元数据和精确同fingerprint的LiabilityOverview；错指纹只显示资产/缺净资产，旧legacy口径继续提示而不拿新估值替代，历史不传当前账户操作。实际外图发现重复灰面和逐层缩进，history内financial-report-read去padding/background，最终padding0断言绿。当前summary read/freeze/expected_net_worth/invalidations/保留history与草稿原状态机未改。
CurrencyReportLayout.browser原组件/真实样式两屏normal/unknown/readonly/stale/mismatch10场景exit0：原query/资产+net指纹显式freeze，Decimal 120.625/110.500/16.875等原字符串、原币/直接状态、pending/term来源；账户/行情/负债callback精确ID；过期禁freeze及当前动作、错net来源不dispatch freeze；单历史两记录、旧口径提示/净资产缺失、frozen无动作、标识可展开、read失败保历史/展开/隐藏FX草稿并retry。只读只summary_read/history，源对象不变、无横溢出/console/page/HTTP错误。初测试对已闭合FX disclosure用可见role定位超时，按真实用户展开读取草稿后再关闭，未改生产状态。收据currency-report-layout-browser.json、currency-report-current/history-inner/outer.png，内当前/外历史实际分别看。
既有LiabilityOverview第二条测试基线即因旧英文Unknown断言1/2红，改中文未知并将合成拼接段落断言改dt/dd字段精确值，不恢复英文；两个旧Native DTO前端回放测试同样按新字段断言资产/负债/本息，仍保留原数值/来源ID/指纹及冻结操作，不触发Native。最终LiabilityOverview2+SummaryHistoryPrivacy1+FrozenNetWorthNative1+CrossCurrencyNetWorthNative1串行5绿/TS0；Summary隐私测试未展示假敏感标记且保原草稿/收据。只浏览器隔离传输及旧隔离DTO回放，非本轮Native计算或真实账户验收。含fund_entitlements_v4/FundPortfolioRows与范围维护复杂布局本批未覆盖，其他维护与全异常/Native继续，不外推全软件完成。


基金统计范围与报表分项（MC-19资产内基金、原精确范围合同）：FundPortfolioScopePanel保持原run/recover/edit/uniqueFundReceipt/sameFundDraft/JournalDraft，表单接共享Section/Actions/RecordFields，fund-scope-layout.css同时覆盖普通与embedded保留fund-scope-mapping类。目录/名称依据/账户与精确基金持仓/预览/核对分区，归属待核实仍disabled、文件回执账户仅预选；多份证据只计一份精确持仓，跨账户不合并。来源标识折叠，source账户名称可能重复，改以account.id作article key、固定字段名避免RecordFields duplicate key。FundPortfolioRows主区份额/来源NAV/份额估值/在途净额/端点/报告币金额、净值状态/日期/时效独立字段，原exact(add(value,neg(pending)))不改，来源ID/原JSON折叠，缺口中文可见；空范围不表示基金为0或完整。旧“组合基金分项”改范围内基金分项，无新导航。
FundScopeLayout.browser两屏normal/lost/readonly/embedded/unknown/empty/integrated14场景exit0：原scope view/prepare/finish精确cash/groups/理由/确认，cancel保输入选择，publish正常唯一同内容读取、lost同ID错label锁定/不能cancel/保draft→exact恢复且只publish一次，readonly仅view、归属未核实禁选、回执账户预选、普通/嵌入字段38/44/操作36/44；相同来源账户名无React警告。已确认scope联原CurrencySummary并发送fund_entitlements_v4、精确scope与7天NAV时效，再由原Result→FundPortfolioRows展示；known份额100.0000/NAV2.2/原份额220/在途3.125/端点223.125与report currency值原样保留，unknown/empty不补零，原记录可展开，源对象不变/无横溢出/console/page/HTTP错误。只直接原组件+真实父样式/隔离SDK，不是全App基金路由或Native计算证明。
实际首轮看图发现checkbox受旧ledger input全宽339.609×42影响、文字竖排，新增18×18及文字宽>100断言先红；根因修至共用workspace-form-layout.css checkbox18×18/flex/主题前景，FundScope局部只文字flex/顶端行距且field inputs排除checkbox/radio，防旧全宽再次覆盖。最终Scope14+LiabilityLayout6+FxArchiveLayout10串行30场景exit0（53022），独立内范围/外preview/外fundrows与最终修正图实际看。原FundPortfolioScopePanel读取合同1因新增折叠原JSON含技术code，更新为保留raw code且移除闭合details后的主区无code；空提示“组合金额”改“范围金额”。fundSummaryRead7/TS0通过，原核心数值断言未改。receipt fund-scope-layout-browser.json，fund-scope-form/preview/rows-inner/outer.png。后续收益/其他维护/全部入口和异常仍待，不外推全软件完成。


收益审阅与历史（MC-19资产更多、原来源/期间/冻结合同）：PortfolioReturnsPanel/PairInputs/ReturnResult接FormSection/Actions/RecordFields、returns-layout.css，内38/36外44、内双列外单列；期间、分类依据、within来源、Pair费税、外部流前后完整估值、审阅与coverage分组，现金流/proof/fullIDs收来源折叠，原归档行button回调不变。Pair另一腿显示现金流序号/金额/币种，实际other ID不变；optional估值aria中文化，匹配测试同步。ReturnResult主区复用returnRatePresentation精确百分比，status严格诊断/原小数比率/误差预算和完整report仍折叠，不改求解；内部转账原币费税和系统冻结FX分别字段。临时preview“取消收益预览”接原cancel（不加常驻入口、不改写者），取消保输入/选择；原真编辑仍作废preview并重置人工审阅。history目录日期/币种/冻结状态，ID折叠，原FrozenContribution保持，尚待该子模块布局。FrozenReturnHome/旧CurrencySummary首页可见“进入组合/查看组合来源”等指引改资产，内部回调/API不改。
ReturnsLayout.browser两屏external/pair/within/readonly/lost/coverage12最终82858 exit0：普通不带会议context且1年默认from/可编辑期初，会议context锁定from；来源严格query/known/from，原归档fileid/hash/line回调，外部流points和原feeTax helpers两腿互选/同USD借方金额序列化不手填FX，PIL非发行人分红警告保持；explicitcancel保review说明/分类、重新preview+真编辑invalidate/重审、explicitfreeze和只读历史，lost原history指纹/时间核对只publish1次，coverage owner/scope/sourcefingerprint/精确refs绑定，源不变/无横溢出/console/page/HTTP错误。feeTax细区去旧边框computed0。初相同fill不触发onChange按真实编辑再还原；只读误传会议context隐藏history，改非context并先展开原details，不改生产UI条件。receipt returns-layout-browser.json；returns-flow-form/preview/history-inner/outer及returns-pair-form-outer.png独立，内flow/外pair/外history已看；未将全应用路由或Native当已验。
原ActivityCash10中2个preview fixtures缺required flows会使原ReturnIncome.filter也崩溃，补回与原read同flows/queries/issues；生产guard未放宽。PIL两个脚本需要NF_PIL_NATIVE_DTO：先误用旧SDK producer的m3-native-pil-readonly-frozen-option-proof被冻结producer断言拒绝，按证据切至.runtime/android-identity-qa/service/m3-native-pil-actual-mobile-freeze-01a11e06.json，无断言降级/原文件改写。最终同正确旧收据串行ActivityCash10+PILNative2+PILFrozen2+TransferDraft1+RatePresentation2=17全过/TS0；只旧Native DTO前端回放非新Native。范围/来源/草稿generation、正常冻结/失联保护、XIRR/TWR数学不改。全贡献细项与其余维护、完整App/Native/真实金融仍待，不外推完成。


冻结六类金额细项及读取操作（MC-19收益历史阅读、原冻结reader合同）：FrozenContribution中FeeTaxCashResult/InterestCashResult/DividendCashResult/TermInterestResult/TradeCostResult/TransferCostResult共用FrozenReadingContext/FrozenReadItem/RecordFields+frozen-money-read.css；小计优先、原币/报告币分列、source及原proof prose/完整JSON折叠，原金额文本/known status条件/issue/不可相加边界不改。根七读取动作改共用Actions，FrozenReadAction用真实busy/label/handler，CSS不可见伪元素预留idle/loading两种文本尺寸，DOM textContent/accessible name仍只有当前真实标签；两屏2列，内36/外44最小高，长字自然换行，加载不推移工具栏。不新计算、不写金融，6 reader和7独立busy/generation/源切换重置逻辑原样。
FrozenMoneyLayout.browser实际FrozenContribution原控制器+6真实readers，2屏known/unknown/failure/stale8场景exit0：合成DTO绑定原action/id/期间/币种，6个已证明/未知报告由原validator接受，保小计-2.500/利息4.250等原字符串；原source/汇率详情开关，unknown无item/不假0，7个失败请求逐个defer→loading矩形完全同→reject恢复同形；stale原trade回包不覆盖新冻结，随后新ID正常读，no finish/no write/源对象不变/overflow0/console/page/HTTP错误。日期仅浏览器合成数据从100/200纪元改2026业务日便于看图，原合同和源码时间逻辑不改；视觉看后把小计移到上下文前，源金额未动。截图frozen-money-actions/term-inner/outer.png分开，内操作/外定存最终图看过。原6 reader合同Node串行6个subtest与FrozenContribution旧完整SSR合同全过/TS0（原事实与金额/proof断言保留）。收据frozen-money-layout-browser.json。这里只六类金额阅读和动作区，ContributionResult/MixedFactorsResult/GeneralFactorsResult尚旧布局；不外推全贡献/全App/Native验证。


账户贡献与因素阅读（2026-10-17，MC-19资产更多）：ContributionResult/MixedFactorsResult/GeneralFactorsResult采用同一frozen-money-read/RecordFields/items，依次为总额、分项、必要边界、完整来源。原富证明组件保留为OriginalRead，只做呈现分层，原exact/JSON/source/可加总校验不动；不新增金融写者。未知维度保持未知，包括旧报告未提供的分红/费用，不假0。主要缺来源原因与不可重复相加警告保持可见。原期间值主区用固定UTC中文日期，原始证明仍保留ISO/IDs。
FrozenFactorLayout.browser两屏三类known/unknown共12场景exit0；账户贡献通过原FrozenContribution及readFrozenContribution绑定精确action/id/期间/币种，mixed/general为单独原阅读组件合成报告，不冒充完整因素validator/Native证明。核原金额2.125、未提供值/未知、proof开关回原字段矩形、源不变、overflow0/console/page/HTTP错误；截图frozen-factor-{contribution,mixed,general}-{inner,outer}.png分别独立，内general/外contribution最终日期图实际查看。相邻FrozenMoneyLayout8场景因日期共用重跑通过，原contributionRead合同9+FrozenContribution完整SSR合同/TS0。收据frozen-factor-layout-browser.json。未验证Native部署、复杂因素来源完整路由、其余维护工具及全App最终视觉，不外推全软件完成。


定存维护（2026-10-17，MC-19资产维护/原已确认现金合同）：TermDepositPanel八fieldset内容接WorkspaceFormSection，十三原按钮组接Actions，原legend文本为组标题；禁用fieldset/controller/read/preview/cancel/confirm及UTC转换不变。5个原select补明确中文aria-label，避免option文字混入选择器名称。DepositReconciliationCard主字段接RecordFields，原件与修订史原样；四类纠错预览共用DepositCorrectionComparison，原值→新值/本金/开户/现金/到账分列，完整原prose及现金根/归档凭证收折叠，原字段/计算不改。term-deposit-layout.css去旧边框/阴影，主面白/分项浅灰，内字段38/外44、复选18、双列/单列；未恢复旧组合入口。
TermDepositLayout.browser原组件+合成request，两屏normal/readonly/failure6最终exit0：八表单逐开合/字段grid/38或44/checkbox18、原始来源展开关闭、开户人工纠错preview/cancel保输入/repreview显式同token确认仅1次、原确认现金登记本金50.000/结清利息1.250及到账51.250、只读无表单、首次读失败刷新恢复且动作位置不变；源样本不变/无横溢出/console/page/HTTP错误。最初未加aria的select标签包含options导致精确定位超时，补明确中文名称后通过，不降业务条件。截图term-deposit-{open,preview,settle}-{inner,outer}.png分开，内登记/外纠错预览最终图实际看；预览初看仍旧框，修共用字段/来源折叠后重跑绿。原定存3合同+UTC/更正/同token不确定回执7=10全过/TS0，相邻FrozenContribution完整SSR合同过。收据term-deposit-layout-browser.json。浏览器不是Native或真实账户财务证明；完整Ledger入口/返回、全纠错异常和其他维护工具仍待。


资产维护分类集成（2026-10-17，MC-19资产管理）：Ledger原定存与负债管理入口内部接WorkspaceSectionTabs（定存/负债/负债现金配对），不新增外部常驻入口。maintenanceTab仅UI状态，原termDepositTarget effect定位定存；原WorkspacePanel按分类惰性访问，访问后保DOM，Term active也接分类。LiabilityPanel/LiabilityCashPanel新增可选embedded=false，Ledger传true时同位置h2/取消重复summary，独立默认保原折叠。ledger-entry-layout.css以workspace-ledger覆盖真实portfolio宿主，而非仅holdings的ledger-account-workspace；原三模块各白框内距在此宿主去重。
AssetMaintenanceLayout.browser真实Ledger+原3子组件，复用前序TermDepositLayout固定合成DTO；补齐Ledger需要的cash event.evidence/context/id与完整ScopeInventory cash/groups/scopes。未改业务校验，也未以空对象伪装跨币/收益成功（这两类未提供而显示未读/失败）。两屏实际原管理summary进入→三个共用分类，读取原term/liability/liability_cash动作，分类全部按钮坐标尺寸完全相同、一个可见内容槽、内层padding0/无横溢出/console错误；定存说明与负债历史时点原DOM和值跨分类及portfolio/watchlist/portfolio参数路由保持，原源不变，显式read白名单/no write。源代码分类并不代表整个Identity/AndroidBack入口验收；提醒跳转选中逻辑源码已接，未本轮Native激活。独立asset-maintenance-{term,debt,cash}-{inner,outer}.png，内term/外debt已看；receipt asset-maintenance-layout-browser.json。原负债/配对/定存合同与UTC交互14、AssetAccess8+WorkspaceNavigationResume8=16全过/TS0。旧导航夹具HMR端口24678 warning后测试exit0，不当产品失败。下一步完整Identity资产入口/返回及剩余维护，不重复本批绿集，无设备/安装/真实金融/凭据。


完整App资产路径（2026-10-17）：新增AssetAppReturn.browser，原Identity/InvestmentWorkspace/Ledger全树+相同固定合成定存/现金、完整DTO传输；实际底部资产/首页按钮和资产来源盈透、更多→收益/配置/风险→返回资产或nanfeng:android-back事件（非设备按键），原菜单返回关闭。三次分析返回均还原main.scrollTop及more.summary焦点/同来源；actual管理summary/定存说明原输入节点和值跨首页/资产与维护分类保持，只读显式白名单含原summary/history/market/AI读，不写事实。部分未知汇总不凑总额，未提供history/market/AI保持未读或失败，不把UI能进入当财务数据链成功。菜单onToggle与mobileBack effect在两帧渲染就绪后验收，首次即时发返回早于注册不能当稳定状态；未改产品menu状态链。
看原App独立图发现范围账户“1”与单位“个”被全局small:block拆两行；在三类analysis都加实际高度<=28断言先红，再AssetAnalysisPanel small.asset-analysis-unit+asset-analysis-confirmed.css精准inline修复，内外绿。不改账户计数表达式/日期/来源/金融计算。AssetAppReturn两屏最终exit0/TS0，图asset-app-{收益分析,配置分析,风险分析}-{inner,outer}.png；内配置/外风险旧单位红图及修后内配置已单独查看，最终PNG均重生成。原AssetAnalysis13过，AssetHierarchy初2红为已废弃h1/asset-visual-entry/旧dialog名/文字返回的静态选择器，机械改当前资产概览h2/原更多收益分析/资产分析dialog/aria返回按钮，未移除账户选择/closed维护/读取次数/未知/短屏编辑断言；最终两suite18全部通过。receipt asset-app-return-browser.json。无新Native/设备/安装/真实来源/凭据，完整goal仍欠其他功能和全界面最终验收。


资料库状态/健康检查（2026-10-17，设置数据与备份）：Ledger vault-status-workspace共用RecordFields/Actions，身份/打开状态/账户数主字段，本地路径仅折叠；DatabaseHealthPanel接共用字段/动作，结果状态、中文UTC时间/范围与原schema/ISO明细分开，范围边界保留。原check request/字段白名单/有效时点/未检查项/generation/错误不显示原异常等不改。database-health-layout.css内双字段/外单字段、36/44动作、busy两标签单槽预留。
DatabaseHealthLayout.browser原Identity/InvestmentWorkspace/Ledger data portal完整两屏；原只读database_health请求、pending时返回设置再进入仍同DOM/同request、失败/verified/损坏/无效分别展示、明细开合/错误脱敏、原close锁定去结果且禁检查、原files未变/无溢出console。实测前后按钮y+main.scrollTop增加62先红，定位并非按钮或滚动误差：上方OrdinaryBackupPanel在全局busy时插ordinary-backup-blocked造成全panel加62。给其可选transientBlocked=false（只呈现），InvestmentWorkspace仅busy且无dirty/uncertain时传true，不插重复短暂原因；blocked原值/disabled/handlers完全保持，固定全局request feedback仍在，真实dirty/uncertain原因仍展示。最终browser断言普通备份按钮仍disabled且按钮所有矩形同，11原健康/备份/只读测试均绿，包含原blocked解释/返回且无写；原SettingsDataLayout两屏/TS0。健康测试读取历史G16原DTO是前端回放，非本轮Native校验。
receipt database-health-layout-browser.json；图database-health-verified-inner/outer.png单独最终已看；初图因拿已滚出视口的heading bottom计算偏到恢复区，改max(main.top,heading.bottom)定位再生成。red pending原图保为历史，不当最终完成图。完整goal/真实金融/Native缺口保留，无设备安装凭据操作。


盈利预期原始快照（2026-10-17，MC-19 W02/四指标及ADR_EARNINGS_REVISION_READ）：本批先补既有ordinary_estimates→原普通概览→TS source reader→原SecurityOverview数据详情链。Tauri OverviewRequest可选estimate_query默认None，原read-only Store回estimate_view scope/checked_ms/snapshots及可选原core outcome；未来known/asof与异scope拒绝，不新建表、不读私库。old Rust直接构造5处补None，不改旧语义。ordinaryOverviewRead新增typed估值快照与独立estimateError，严格sourceid/SHA/同scope/原件取得时点、质量、Decimal、重复、币种财年/IANA；错源不损坏既有research，缺版本能力!=真空记录。
EarningsSnapshotSources复用RecordFields、原数据详情/来源返回；源币与EPS单位原样，中文标准财年/会计显示、原标签在明细，源标注按source IANA/本机取得明确本机区，不把listing币替代报告币。每页20条，25条fixture验证下一页5/前页20且不额外读。原值不是当前预期/修正；主EPS/收入年度与7/30/90/趋势仍未接，不补示例/财务0。SecurityOverview useMobileBack(active&&sourcesOpen,closeSources,55)补来源Back优先，原scroll/focus/key保持，不退出整张个股。
固定D缓存存储6通过（最初2个旧Rust逗号let语法修正；初5/6 v4备份缺valuation_facts→仅stage副本显式调用原valuation_schema/decision_schema/ordinary_watch_schema/review_schema，后两pub(crate)只模块可见；原source字节不写、严格template不放宽）。普通备份lib13绿。Tauri lib新overview contract1验证8.20→8.61/30日核心5、过去known缺当前/未来和外scope拒绝、全sqlite字节同，并输出earnings-overview-contract.json；5旧直接构造补None后原overview2过。EarningsOverviewContractRead实际新Rust回执→原TS reader通过，核心规范值为8.2（未擅加0），原document8.20字节保留；初JS预期8.20错为规范串，按真实原回执逐字核验改测，不改数值实现。
Node读合同8+原证券4、SecurityLayout三宽15、EarningsSourcesLayout两屏known/empty/unsupported/foreign/paged10/TS过，原SDK只ordinary_security_overview一次，不写/源不变/无横溢出console；按钮+Android事件回原滚动焦点，metadata开合。图earnings-sources-inner/outer.png分别看；浏览器用新增同scope合成原件/2026快照，保旧实际Native源字节，不伪称新真实行情。RPC lib/回放非App Native安装。公共AI N03仍缺执行/记录域，未借private synthetic或普通跟踪冒充。下一主线主区修正/完整源录入与查询口径，完整goal未完。

盈利预期主区与共用布局复核（2026-10-17）：前段“主区仍未接”为上一批历史。现原ordinary_security_overview返回estimate_current及7/30/90 estimate_revisions，保留原单窗口字段。核心read_current/read_revision共用dated_points/nearest的PIT、完整口径、源日历、冲突/质量；缺基期不隐去可用当前值，零/负值原样。TS对精确query echo/版本/三窗口/核心算法与Decimal/source/PIT交叉核验，拒局部坏回执。原SecurityOverview控制器显式读取，不自动计算修正；年/指标/来源/截止变化使旧结果失效，迟到回复忽略，失败保留同查询旧结果。来源回主区按触发控件视口位置锚定，避免结果内容变高后错位。中文会计/单位标签共用earningsSourceLabels，原标签仍可展开。
实际图发现摘要列内拥挤，改四列minmax、列内换行与长值折行；外屏两列。历史不足移图标题，不挡坐标轴；稀疏快照图只读原观测，不补插值。Rust核心11/Runtime1、实际RustDTO→TS3绿；盈利预期两屏五状态10（原单位阈值与UTC截止、当前8.61/30日5、7/90历史不足、失败/坏回执/迟到/换年、列内边界/来源返回）、原来源10/证券4/三宽15/TS绿。研究WorkspaceLayout两屏20同坐标/滚动切换回归通过。独立earnings-current-inner和earnings-query-outer图实际看过；本批无Native部署/设备/真实金融。完整采集UI、其余财务链、公开AI、全状态验收仍欠。

现金质量与公司指标共用操作（2026-10-17）：FinancialSourceActions统一盈利预期/现金质量数据详情、提醒设置、查看研究三个原操作，原class保留页间距，financial-source-actions.css拥有控件尺寸/灰底/图标/外屏三列44px；删除两页重复规则，无新写者/账号门禁/假提醒功能。现金质量标题及分类自然换行、金额/股数/比率完整折行；长精度隔离值先红（inner越列），修复后原值不裁、无邻列覆盖。CashQualityLayout三宽×长值/原SecurityOverview=6场景：原public overview只读、未知无伪数、三组分类矩形不移、来源按钮和Android事件回原位置焦点、研究携原证券声明、原对象不变/无横溢出。长值仅组件展示夹具，原入口仍未接财报，不称财务功能通过。独立cash-quality-original-inner/long-outer图分别看；相邻EarningsRevision10/FinancialControls18/SecurityOverview4与TS绿。测试入口初虚拟JSX未转换，换原React.createElement后正常；正式组件无对应错误。无设备/Native更新/真实数据，完整现金质量财报/PIT/同期公式与图表仍缺。

资产分析共用读取反馈/恢复（2026-10-17）：AssetAnalysisPanel原同一组件用于收益/配置/风险。history/feedback绑定owner+原报表fingerprint/query/账户声明，render立即隔离旧key；effect按该稳定key/读取能力/显式重试版本触发，原renderer刷新不重启pending。无current清busy，原generation/unmount/同scope过滤保持。初读双来源原子成功替换，失败不伪作空；分页失败保留旧记录并仅重试同offset。原页失败才显示“重新读取分析”，固定反馈槽内48/外88，不在公共标题/工具栏插提示。新交互3+旧13=16绿；首轮两项红为无重试/owner未依赖后修，新增分页fixture最初缺sources结构已按原ReturnFrozen合同补正，未放宽生产。旧错误断言文案保留“分析读取未完成”。曾断言DOM对象导致失败输出膨胀，原句柄88700已中断，改布尔断言后快速终态；不扩大堆。AssetAnalysisReadLayout原AssetOverview更多入口两屏×初读失败/分页失败=4：实际摘要/标题/反馈/账户卡矩形不移、保留20条并offset20重试到21、分类/返回、原源对象未变/无写入/无console或横溢出。内外asset-analysis-read-failure图分别看；TS通过。仅源码/隔离浏览器，无Native/真实金融。

盈利预期手工快照（2026-10-17）：EarningsCapturePanel位于原数据详情折叠区域，复用FormSection/Actions/RecordFields与38/44字段；核对区取消旧全局section嵌套边框，中文财年/单位/会计共用labels，完整原件/口径标识折叠。useEarningsCapture挂原SecurityOverview，不因关闭来源阅读丢草稿；同key刷新保留公共概览快照，作用域变化仍隔离。选择同证券Original，手填全部来源/财年字段→核对→返回修改保值或勾选确认→原Store API→严格核回执并重读原来源列表→原锚点返回。未知/坏回执不清冻结或重新造ID，可读回/同ID重试；原恢复能力位禁止编辑，普通访客无资产门禁。
存储所有者仍ordinary_research::Store；唯一新API ordinary_estimate_capture复用原capture_estimate，原Controller拒恢复写，前端无recorded字段。ID规范/核心边界详ADR_EARNINGS_REVISION_READ。功能审阅新增对应项，所有原handler平台分支注册，非全平台Native构建证明。storage6/Runtime保存1（真实隔离备份恢复只读、字节保持）/原overview1绿。Rust回执→JS3/原reader8/证券4/公共审阅2共17、录入两屏五态10/来源10/修正10共30及TS通过；保存后原列表精确1条8.61，字段38/44、取消保值/显式勾选/同ID恢复/返回触发位置不移。独立earnings-capture-review-inner/outer分别实际查看。最初旧日志误读已向用户纠正，本批以12673终态exit0和最终回执为准；最后Node91033与新增读回断言重测均exit0，无活跃句柄。无Native更新/真实金融/凭据/安装。可靠源自动采集、现金质量整链、公共AI及全状态仍欠。

实际隔离Native更新与两屏收口（2026-10-17）：已核5580/Fold35/no-window/no-snapshot-load/save与D盘userdata，不新建/重启/清数据。CE最初锁定，正常System UI keyguard_long_press bounds上滑显示唯一pinEntry，再既有QA fixture正常解锁一次；unlock-owned-fold.py补wake与正常手势fallback，未显示/修改任何口令，已解锁幂等不再提交。不是绕过系统验证。
第一b61c7078…包经原离线x8664入口build24327 exit0、同签名保数据覆盖85 owner一致。Native真实触控两屏研究4页同坐标/首页市场自选各8图5frame、证券两屏各7图8检查及16空表字段38/44过；76保护域字节同。实际看外屏发现capture展开标题空白过大，浏览器新增共享16px gap断言先红64px；earnings-capture.css显式root/group/h4 margin修正后10场景绿。最终build61894 exit0，最终7d9c87bb2dd74cb4d73b5dbf2c4cee38e4d5ee61b20f8da49e8f6205f6c7525a Debug QA（非Release）1141612785 bytes，经native-capture-spacing-20261017-update.json确认86 owner即时同、首装时间未变。
最终Native final-security-outer/inner两收据分别93026/13055 exit0：原概览/盈利/现金/财报/指标、来源及返回、空录入16字段38/44，新增只读headingGap原生16.0000038/15.9999847。finish实际两屏研究恢复到内屏，同维度共享矩形相等；原3草稿规范快照SHA、2自选留存验证通过。native-final-owner-check逐项76保护域SHA一致；native-final-verification核安装base.apk SHA等于当前包与模块匹配。已看native-unified-research-inner、native-final-capture-form-outer等独立图，未合图；主界面QA原有Synthetic原文标题未改写。收尾脚本初默认GBK读中文JSON失败后UTF8修复实际exit0，未掩盖产品或构建错误。
所有Native导航为真实adb触控，CDP仅只读/截屏，无DOM模拟点击、无SDK替身；保护域无业务写入，未Native确认新快照。没有物理主设备、仪器/connected测试、真实服务/凭据更改/发布或宿主窗口置前；只保数据覆盖明确授权隔离QA包。调试forward9550按serial/PID精确撤销，App/AVD保留后台内屏研究索引。当前全部句柄终态，仍欠Native新写入/全状态、历史系统Back FORTIFY、现金链/自动源/公共AI/旧宽回归，完整goal未完。


## 2026-10-17 共用证券阅读返回与中性灰 Native增量

- 共用securityBackLayers明确detail100/source110，保留原dispatcher与业务回调；来源先关闭、原详情页/滚动/真实触发按钮焦点恢复，再返回自选原行。实际触控事件记录currentTarget。
- security-overview.css共用hover旧暖灰统一#e9e9e9，先红后修；SecurityOverview组件5/5、EarningsCaptureLayout浏览器10场景通过。
- 最终ba90982c… Debug QA后台同包保数据更新。native-system-back-fixed-inner/outer-receipt.json：两屏真实ADB点击/keyevent4，原详情scroll366.857/575.238，按钮焦点和rgb(233,233,233)保持，再返回US:SYNRESEARCH:USD:stock原行。截图native-system-back-fixed-source/list-inner/outer.png分别保留，内屏source已独立查看。
- native-system-back-final-20261017-update.json：84 owner更新即时前后相同/首装保持；native-system-back-final-owner-check.json：76保护文件逐项相同；native-system-back-final-finish-receipt.json：3草稿2自选保留，后台内屏研究索引。没有Native新业务写入。
- 历史根页面Back FORTIFY崩溃未重验；不外推全软件全状态完成。


## 2026-10-17 共用草稿退出确认 Native增量

WorkspaceConfirmDialog接原退出保护，使用原生dialog top-layer、Esc取消、Tab循环和关闭恢复焦点；原确认退出/回执恢复流程保持。统一420px上限/外屏16px边距、纯白18px圆角、灰底胶囊/红色危险前景、触屏48px，删除workspace-settings旧独立橙边按钮。仅本次退出确认已接，注销内联确认与其他不同类别弹层不冒称已替换。

WorkspaceConfirmDialog.browser.mjs原Workspace/报告币真实输入/关闭边界先红后绿，842/412/320三宽焦点、布局、取消保输入、失败保值/显式destroy回调通过；workspace-confirm-dialog-browser.json。TS通过。SettingsDraftLifecycle交互8项3过5失败，用临时Vite前置transform还原旧确认框作独立基线，仍同5失败；基线临时文件已清除，未覆盖用户源码。详见workspace-confirm-lifecycle.log与workspace-confirm-lifecycle-baseline.log。

native-confirm-dialog-build.log exit0，当前c58c72e7… Debug QA非正式发布；native-confirm-dialog-20261017-update.json确认84 owner即时一致和首装保留。native-confirm-dialog-receipt.json：内842×641弹窗420×224.39/外412×732弹窗380.19×216.39，外边16px，modal与安全按钮焦点、48px、中性灰、无横溢出；实际Back打开/内Back取消/外点击继续编辑取消，两屏独立native-confirm-dialog-inner/outer.png已看。native-confirm-dialog-owner-check.json为76保护文件不变，3草稿2自选前后保持，无业务写入或宿主置前。

根级Back探测被现有普通研究草稿保护消费，PID保持且无crash；没有选择丢弃，历史FORTIFY未复现/未解决。本次不宣称Native退出销毁或全软件全状态通过。App后台内屏研究索引，无活动构建/测试，精确回收9550调试转发。


## 2026-10-17 现金质量来源、录入和读取共用布局（已更新隔离Native）

确认稿CashQualityView与共用证券页/来源返回不改。原此前未知值的原因已确认是缺公司财报快照/核心，而非布局CSS。本轮新增crates/core/src/cash_quality.rs与ordinary_cash_quality Store扩展，原ordinary_security_overview现金读取/查询和ordinary_cash_capture确认API；合同见ADR_CASH_QUALITY_SOURCE_20261017.md。金额/股数单位归一、年度/独立季度/TTM实际天数权重、PIT/来源/行业/负值等保证归确定核心，UI不得自行补算缺值或假趋势。

当前52项专项0失败：cash-quality-core-final.log为13，cash-quality-storage-verified.log为10+6，cash-quality-backup-verified.log为13，cash-quality-runtime-final.log为10。cash-quality-source-verification.json已从实际日志核数；cash-quality-runtime-contract.json仅真实Runtime临时合成来源回执，非Android/真实财报证据。原初Runtime8过2失败均已处理：首次普通决定确认缺表为实际写者故障，现表/首行同确认事务、readonly拒绝；WatchView旧测试改为明确来源建立后只读，保留无源不能擅自建库的断言。原5项前端设置夹具失败仍不在本批解决范围。

后续源码已接CashQualityView与数据详情：CashSourceControls/CashSnapshotSources复用financial-source-block，盈利预期对应读取区/快照列表同步使用；字段与financial-capture-panel共用左缘、表单尺寸、标题间隔，移除读取区旧内框/额外缩进。期间共用父状态，前端不计算财务指标。人工记录沿原Store，预览明确确认后提交；未知回执同步恢复点、同ID查回/重试，缓存已保存必须有当前来源同记录证明。只读允许查看/查回，拒绝写入。新功能只在功能审阅与低频数据详情登记，没有增加常驻导航。

cashQuality.contract5、CashQualityCapture浏览器12场景、相邻capture3/security5/review2、EarningsLayout10/CashLayout6及TS通过。Cash浏览器含确认/取消保值、丢回执、请求中刷新、只读、读取失败保结果、缓存saved但来源缺记录等，采用实际Runtime临时来源/结果回执，不能当Native成功写入。Runtime同一快照帧读取/计算10项通过。

最终05640029874374e1f842e19e0bb9de66c0f845e9e247830c5b196f731aec40f0 Debug QA已后台同包更新，85 owner即时保持/首装保持；最终native-cash-quality-final-inner/outer-receipt.json实际两屏ADB检查：21字段38/44px、标题16px、读取/录入左缘差0、空表原文校验、主页/读取期间同步。两次系统Back先回来源触发点（滚动518.476/951.619、焦点与中性灰保持），再回原自选行。最终内屏表单、外屏校验截图分别查看。76保护文件逐项SHA保持、3原草稿2自选保持；仅一个全空编辑恢复点，无新财报事实写入，未操作真实金融数据/凭据或宿主置前。已恢复后台内屏研究并精确撤销9550转发。

Native尚未实际成功保存新财报；3/5年趋势与EPS比较仍选择/占位，增长/CAGR、实际历史EPS及可靠自动源与全状态仍欠。前序5项设置夹具失败与根级Back历史FORTIFY缺口继续保留，不称完整S04/全软件完成。详细当前状态统一以PROJECT_STATUS首项为准。

## 2026-10-17 后续：现金质量历史图表与状态区域统一

CashHistoryView是证券财务图表模块，沿已确认现金质量的右侧趋势区；复用原WorkspaceSectionTabs，不新增主导航。3/5年、EPS/FCF使用同一个208px内容区域，缺源提示和有值图表尺寸一致，下方现金构成不随选择跳动。历史表沿图下折叠入口，去除继承的整块灰底/内框，只有摘要控件保留中性灰轮廓；外屏44px，键盘焦点同轮廓。内外屏两张实际趋势图分别保留native-cash-history-trend-inner/outer.png，已逐张看。

历史沿read_cash_history、原Store及ordinary_security_overview的同一快照帧；5个日历年实际端点、3年截止、完整系列与as_of/known约束。每点复用原现金核心；年度/独立季度/TTM不混淆，缺失/断档断线，负值保留。线性日期和数值轴、零基线及刻度，表格保留实际十进制值；不前向填充、制造EPS或新账本。实际稀释EPS源缺失，切换后明确缺源，保持原区域/返回流程。

现金核心16、Runtime11、前端回执合同6、三屏历史浏览器（842/412/320）及原capture12、TS通过。历史浏览器使用cash-history-runtime-contract.json真实Store确认/Runtime回执，仅SDK传输边界替换；有值正负/缺CFO/断档和3/5年过滤均检查，不能当Native真实财报。最初Runtime编译缺测试证券id已修；一次筛选名无匹配的0测试不算通过，最终ordinary_research::11项实际执行。

247ba3ad27bb4b84… Debug QA已后台更新，86 owner即时保持/首装保持；Native两屏四种切换的208px区域及下方坐标恒633.994/1013.637，缺源提示、21字段38/44px、左缘差0、16px标题、空表校验与两次系统Back通过。外屏首次验收取点早于触控目标停止滑动，现改为目标稳定后/实际tap前记位置，并同时核滚动与按钮位置、焦点；保持2px阈值，产品未改。最终inner/outer/finish收据与cash-history-verification.json已核。

76保护文件SHA/原3草稿2自选/原全空编辑恢复点保持，无新业务写入或宿主置前。App后台内屏研究，精确撤销9550转发。Native无可用历史财报、尚未成功保存新快照；EPS同基期比较、增长/CAGR、现金/利润柱图、股数变化、可靠自动源及全软件全状态仍欠，继续沿原图表区完成，不称全软件完成。

## 2026-10-17 后续：现金/利润与股数对照共用图表模块

FinancialHistoryPlot统一主FCF/share趋势、现金/利润柱图及独立股数曲线的线性日期/数值轴、零线、精确标题、负值与缺失规则。原现金主确认图结构不变；新增对照位于原数据详情折叠分组，默认收起，不加常驻导航。3/5年共享父状态；金额同报告币单纵轴，股数独立，不以双轴制造背离。利润不可比时不绘制利润；CFO缺失仍保留同期间真实股数。全部值来自原已校验cash_history，不新增金融计算/Store/API。

CashHistoryComparisons内屏双列、外屏纵排，每图208px，标题/图例/原始数共用财务布局。折叠阅读与录入共享financial-source-sections，邻接不叠双线；图例不继承列表线框/内边距，接近零刻度的极值标记避让。原始数沿同回执、保留十进制文本、每页20实际端点；默认折叠。功能审阅已同步。未将未出图的数据详情映射称为新确认稿。

现金合同8（含零/缺失/负柱、独立股数连续性和不可比利润）、历史/对照三屏842/412/320、现金录入恢复12、盈利布局10、现金布局6、证券5、审阅2及TS通过。旧现金布局要求上一版空态文案且全DOM计数，现核当前可见frame与无假点，原返回/焦点断言保持。核心16/Runtime11沿前序证据，本轮Rust未变。正负/缺CFO/断档/股数有值图只在隔离实际Runtime回执的浏览器层检查。

最终71313f5752827bc7… Debug QA已后台同包更新，84 owner即时保持/首装保持。native-cash-comparison-final-inner/outer-receipt.json实际展开、3/5年切换、原始数开合、空表原文校验、两次系统Back通过；内2列/外1列、208px、字段左缘差0及分隔线0px底边通过。原始数收起时后续录入组位置差<1px；展开再关闭恢复原处。主趋势切换/21字段38或44px/16px标题/期间同步、返回滚动与实际触发按钮位置/焦点保持。最终内屏对照/外屏股数两图分别已看；原始3草稿2自选与全空checkpoint保持，76保护文件SHA逐项未变，无新事实写入/宿主置前。cash-comparison-verification.json为汇总，App后台内屏研究，撤销9550。

Native无历史财报，本次只证缺源/布局/交互，成功新快照保存、真实EPS/同基期比较、增长/CAGR与每股增长分解、可靠自动源及全软件全状态仍欠；下一项沿原现金核心/回执落实正值可比增长及跨零/负值状态。完整goal active，保留WIP。

## 2026-10-17 后续：同比/复合增长与股数分解

CashGrowthSummary接原数据详情对照折叠，不改现金质量主确认稿或新增常驻入口；3/5年与原趋势/对照共用父状态。同比/长期两组内屏双列、外屏纵排，字段沿WorkspaceRecordFields等距对齐读取区；去除旧灰卡内边距。百分比主显示最多4位（非零不精简成0），原始数保留核心8位、期间总变化、复合变化、端点显示值、绝对变化及转正/转负等状态。原始数/公式按需展开。浏览器图发现8位断行后才做上述精简，核心率未改。

cash-growth-v1沿原快照和查询，年度1/3/5、季度或TTM4/12/20连续间隔，每四季度350–380天；BigInt有理数和整数根求同比/CAGR，8位百分比一次舍入。FCF/股数/每股值独立，不除已舍入每股/TTM股数或简单相减增长率。跨零/负值/期初近零不出常规率，股数仍可读；中间负值/字段不足附端点复合警示，不作评级。实际来源、范围、期间链及主当前结果在前端核对，增长坏回执/读失败不清掉原当前和历史。来源、Store和备份版本不变，详ADR_CASH_QUALITY_SOURCE_20261017.md。

增长核心8/原现金16、普通Runtime12、增长DTO与显示4、增长浏览器11（两屏正值/转负/只读/坏增长隔离/读失败保留及320窄屏）、相邻历史/对照3屏、现金录入恢复12、盈利10、证券5、审阅2及TS通过。cash-growth-runtime-contract.json来自原Store明确确认、PIT旧知识读取、新观测转负及备份只读恢复；SDK仅在浏览器传输边界替换。有值图不等于Native真实财报。

当前2a004b724be1a5fa… Debug QA已后台同包保数据更新，85 owner即时前后同/首装保持。native-cash-growth-inner/outer-receipt.json实际3/5切换、增长原始数开合、原表单及两次系统Back通过；增长两组内2列外1列、字段左缘0/无灰底padding、缺源6字段—，原始数关闭时后续录入组位置差<1px。原趋势/对照/21字段38或44px/16px标题、期间同步/空原文校验与返回实际滚动/按钮位置/焦点保持。最终两张Native增长图分别已看；cash-growth-verification.json汇总日志。76保护文件SHA/3原草稿2自选/全空checkpoint保持，无新业务写入、无宿主置前，后台内屏研究/9550撤销。

Native无财报，仅证明缺源/布局/交互，未执行成功的新财报保存或有值增长；实际稀释EPS/同基期比较、可靠源、公开AI域、历史根级Back/旧宽回归及全应用全状态仍欠。下一主线核对并处理研究AI任务等公开入口的账号边界/归属，不缩小完整goal，不恢复废弃入口，保留WIP。
