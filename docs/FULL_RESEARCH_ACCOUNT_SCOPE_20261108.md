# 研究与账户分析范围入口

本页用于追溯范围编号和对应验收要求。下方逐轮记录及“当前增量”按各自日期理解，产品路径按 [MC-19](MASTER_CONTROL_PLAN.md#mc-19)，最新证据按 [项目状态](PROJECT_STATUS.md)。旧记录所述的功能审阅属于当时界面。

---

151当前增量：已存私人日志的冻结估值增加精确版本跳转与返回原日志，沿已有估值阅读页与原数据所有者。缺版本、异身份、读取失败不代入当前版本；同公司保留估值输入，跨公司须明确确认且成功读取后才替换，当前预览/未决保存阻止跳转，迟到回包不能消费后来的日志目标。来源页写入日志操作接共享胶囊，原无障碍名保留。功能审阅同步。 完整生产InvestmentWorkspace+Ledger，经实际mobile Runtime及临时加密Store：正常表单保存含研究/估值/机会的日志，Runtime冷开逐字段一致；之后正式发布同系列估值v2，日志仍保持v1研究、v1估值及原机会观察。已存日志→精确旧研究→原日志、→精确旧估值→原日志通过。15相关检查（7新增）通过，前端TypeScript/Vite完整构建通过。320/412/842来源正文无页面横向溢出、来源动作胶囊几何通过；4图联系表已读。 合成身份、证券、来源、OS钥匙和资产授权状态；Chrome显式RPC适配器→实际mobile Runtime/加密Store，不是Identity登录壳、Android原生桥、真实身份/真实两研究组。机会观察初始合成记录沿Runtime prepare/finish保存，不冒冻结组合表单验收。私人机会原记录独立回跳、私人日志/会议全部列表详情编辑层级、全部模型跨页、真正在途IPC取消仍缺。Windows、长帧/Doze、账户A–D/本金/风险/日期/真实绑定缺口不减；旧工作台11失败与SecurityOverview缺原回执保留。 全65仍31done/34pending；完整逐项见151/requirements.json与all65-software-acceptance-audit.json，50检查点不是全动作验收。

150当前增量：私人估值与机会接入已有概览、模型/版本阅读、列表及单条详情；研究页去掉重复账户工具栏，账户管理/锁定原资产与设置入口保留。修正320窄屏公司选择被压成竖长条；功能审阅同步。 完整InvestmentWorkspace+Ledger经实际mobile Runtime/临时加密Store，私人正式估值→日志精确引用→估值来源→日志原输入保留；正式保存的合成机会观察→日志保留原观察及估值ID，已有草稿先确认替换。旧Ledger无法显示概览为红，新布局同链绿；320/412/842估值与机会六截图无横向溢出，联系表已读。20相关交互通过，最终前端构建通过。 合成身份、证券、OS钥匙、资产状态及显式Chrome RPC适配器；非Identity登录壳、Android原生桥/真实身份/真实两研究组。机会用于交接的观察经Runtime直接prepare/finish保存，不冒本轮冻结组合表单验收。已存日志完整冻结来源→精确研究/估值→原入口返回、全部模型跨页和完整私人编辑视觉仍缺。Windows、长帧/Doze、账户A–D/本金/风险/日期/真实绑定缺口保持；旧工作台11失败、SecurityOverview缺原回执保持。 全65仍31done/34pending，逐项见150/requirements.json；50检查点不是全动作验收。

149当前增量：私人研究公司与实际打开的正式版本由Ledger传入估值/机会，未编辑表单自动引用精确版本，已有输入和未决保存不覆盖。跨公司复用原替换确认；私人成熟窄屏确认改短单行胶囊并显示目标公司。私人日志返回研究恢复原阅读/编辑层级及已打开版本，日志草稿保持。功能审阅同步原估值条目。 完整InvestmentWorkspace+Ledger经实际mobile Runtime/加密Store：两合成公司、同公司正式v1/v2，自动关联公司与精确v1；编辑中读取v2保原v1引用，跨公司拒绝替换保原PE草稿，核对丢回包只保存一次并清检查点，清空已保存草稿后跨公司自动读取，锁定/隐私隐藏撤下私人内容且普通仍可用。私人正式研究→日志精确引用→返回原版本阅读→日志原输入保留，红转绿。320/412/842替换确认单行无溢出，4图联系表已读，浏览器0错误。 合成身份、证券/来源/OS钥匙与资产状态；Chrome显式适配器→实际mobile Runtime/加密Store，不是Identity登录壳、Android原生桥、真实身份/两研究组。私人估值/机会到日志的全部来源往返、日志已存来源返回、全部模型跨页、完整私人阅读/编辑视觉仍缺；Windows、长帧/Doze及账户A–D/本金/风险/日期/真实绑定不减。普通同范围148通过本轮不重跑；原工作台11既有失败与旧SecurityOverview缺原回执仍保留。 全65仍31done/34pending，完整逐项见149/requirements.json与all65-software-acceptance-audit.json。下一闭环：继续完整50/全65/A–D/11/17/25。下一实际闭环优先完整私人Workspace估值/机会→日志及已存日志→精确冻结来源→原入口返回，核对私人估值/机会整页层级是否仍沿旧工作台而与五主界面基准脱节；随后全部账户逐动作。149研究公司/v1-v2/PE未决与日志返回已绿不重跑同范围。下一Android候选从当前源码重建验签，禁冒用142。

148当前增量：恢复InvestmentWorkspace私人研究/估值/机会/日志原Ledger容器激活；外层披露与内层private-research样式分离，原授权/隐私门禁保留。估值换公司确认改共享可读单行胶囊，继续编辑返回原编辑任务而非留在选择公司页。私人研究/估值已由面板负责的失败不在Ledger重复保留，精确恢复后旧错误结清；私人研究区去重复账本标题。功能审阅同步原估值条目。 完整生产InvestmentWorkspace普通两合成公司目录/正式研究→估值→机会→返回6检查；PE草稿跨公司拒绝替换回原表单，候选回包丢失跨研究/机会返回精确核对，原编号仅保存一次。私人完整Workspace+Ledger经实际mobile Runtime/加密Store读取正式研究，PE表单跨研究/日志保留，候选回包丢失跨页核对一次保存/清除检查点，锁定/隐私隐藏撤下私人内容、普通仍可用且不重存。普通替换确认320/412/842几何/无溢出，5图联系表已读，浏览器0错误。 合成身份/证券/来源/OS钥匙与资产状态，Chrome显式适配器→实际普通Runtime/Store或mobile Runtime/加密Store；完整Workspace/Ledger成立但不是Identity登录壳、Android原生桥、真实身份/两研究组。私人研究和估值仍分别选择证券，私人跨公司/精确版本自动关联与全部来源往返未验；私人整页视觉、全部模型跨页、Windows、长帧/Doze和原账户A–D/本金/风险/日期/真实绑定缺口不减。 全65仍31done/34pending；完整逐项见148/requirements.json及all65-software-acceptance-audit.json。下一闭环：私人跨公司/精确版本自动关联与全部层级，不以148手动同公司路径冒完成。

146增量：146：私人股权FCF、FCFF、DCF正常表单经实际mobile Runtime完成候选回包丢失核对、取消回包丢失重试、发布回包恢复、同系列v2及冷读，旧版不变。独立70位Decimal核6版本18情景、54敏感性与18安全边际。普通四模型候选未决经浏览器刷新及Runtime冷开恢复原输入和编号，不恢复确认，精确核对无重复写。 合成身份/证券/来源、本机Chrome和实际Runtime/Store，非完整InvestmentWorkspace、Android原生桥或真实两研究组验收。私人估值未决表单加密冷恢复仍缺（不要把144私人研究草稿混作估值）；真正请求在途取消/重开、完整导航/视觉/长帧/Doze仍缺。Windows镜像取消改动未编译/运行；mobile_m1_contract新增断言未单独执行。全账户A–D/本金/风险/日期/真实绑定历史边界保持。 当前完整逐项记录见146/requirements.json及all65-software-acceptance-audit.json。全65仍31done/34pending。

147当前增量：私人估值候选发出前通过既有身份授权桥写入当前身份TaskDrafts加密库；新增独立版本3估值检查点表，32份/份196608字节，scope及revision比较交换，确认与发布令牌拒绝持久化。前端冷恢复原输入/原编号，未核对不得重发，精确核对后清除；身份/范围变化拒绝迟到检查点继续派发。普通/私人隔离，功能审阅更新原估值项。普通入口内部映射成功小字已移除，未匹配提示保留。 147：四私人模型正常表单→实际mobile Runtime/加密Store完成候选回包丢失、Runtime冷开+浏览器刷新、全部表单输入及原编号精确恢复、不恢复确认、只保存一次、核对清除与正式版本不变。取消请求在实际派发前被屏障挂起，未返回时卸载页面并冷重开，释放后旧token被拒，无发布及迟到预览。检查点自身回包丢失时不派发候选，冷恢复/核对未找到/本人确认后原编号只保存一次；原生跨owner、旧revision及夹带确认拒绝。 合成身份/证券/来源/OS钥匙，本机Chrome生产Panel显式转发到实际mobile Runtime和加密Store；非完整InvestmentWorkspace、Android原生桥、真实身份/钥匙串或真实两研究组。取消在途是派发前屏障，不是Android IPC/Runtime执行中可中断证明。Windows镜像新增估值恢复未编译/运行；真正全App导航/全视觉/长帧/Doze及原账户A–D/本金/风险/日期/真实绑定边界不变。 21表单/10相邻/5存储/2M1/2私人草稿通过，前端完整build通过；旧OrdinaryResearch历史套件失效未通过不隐去。全65仍31done/34pending，50检查点/75owner和原全部要求不减。证据：147/acceptance-summary.json。

145增量：145：普通生产OrdinaryResearch映射/研究/估值表单经显式Tauri请求适配器进入实际ordinary Runtime/Store；四模型候选回包丢失核对、取消、发布回包丢失核对、同系列v2与冷读通过。独立70位Decimal核8版本24情景、72敏感性、24安全边际。普通研究未决候选经浏览器刷新+Runtime冷开恢复输入且不恢复确认，精确核对无重复写；取消/v2/旧版不变通过。 合成证券/来源，本机Chrome与实际普通Store；不是完整InvestmentWorkspace/实际Android原生桥、真实两研究组或全50/全11验收。普通估值候选未决冷恢复、真在途取消、取消回包丢失、私人其余三模型、完整App导航/全视觉/长帧/Doze仍缺；全部账户A–D/本金/风险/日期/真实绑定历史边界保持。 当前完整逐项记录见145/requirements.json与all65-software-acceptance-audit.json。全65仍31done/34pending，50及75owner不冒全量验收。

# 研究、账户分析与五主界面统一设计：完整范围检查表

2026-11-08，138追加。南烛枫再次明确：研究全部功能、账户分析全部功能与数据贯通，以及全部相关界面设计均在原目标内。

实际五主界面为**首页、市场、自选、研究、资产**（`workspaceNavigation.ts/mobileNavigation`）。复用现行已确认设计及共享组件；只统一设计语言，不将研究/账户完整功能收窄到五个首屏。

**原全65/A–D/11/17/25、全部历史附件、unknowns与do_not_repeat完整保留。31done/34pending只沿原证据；本表没有新增完成项。** 完整软件功能≠有真实数据≠视觉验收≠构建≠Android/本人实际业务验收。

本表是原需求的展开索引；逐项证据/状态仍由138/all65-software-acceptance-audit.json及其历史原件维护。机器版和当前负责文件SHA/静态动作目录：`.runtime/account-analysis-implementation-20261105/thread138/research-account-full-scope.json`。

## 2026-11-20 完整范围复核与新增要求

已将第 172→173 次交接清单、173 的原需求台账和验收审计逐条核对，65 项的编号、原要求和来源全部一致，原审计状态为 31 项有完成证据、34 项待验。第 138 次登记的 50 个完整验收检查点全部保留，原范围描述逐条一致，且都能在本表找到。50 项是横跨三块的完整验收范围，和原 65 项台账有交叉。局部通过继续挂在对应检查点下。

| 本次补登记的要求 | 归入原检查点 | 已有证据及仍待验的部分 |
| --- | --- | --- |
| 估值归因附件所有阶段 | SCOPE138-11～14、20、44、47、49～50 | 普通个股原件快照、PE 归因、区间选择和证据详情已有本地闭环。历史价格/EPS 自动配对、指数同源口径与异常、内外屏完整图表、Watch 去重与异常恢复、研究论点复核联动、AI 可选解释及后续增强继续按原规划验收。实际供应商覆盖和 Android 仍待核对。见[用户原规划](requirements/valuation-attribution/用户规划-v1.0.md)和[实施与差异](VALUATION_ATTRIBUTION_IMPLEMENTATION_20261118.md)。 |
| 分析和日历默认项，入口往返 | SCOPE138-21～22、32、42 | 盈透、基金、东方财富从普通入口初开或重进默认「收益情况」，收益日历默认「日」。明确指向其他页签的入口按指向打开，分析内返回保留原选择。默认项已有定向回归，盈透已真机确认。 |
| 账户数据贯通与失败恢复 | SCOPE138-21、24～28、33～40、42、47 | 盈透 9 月月报月收益、月末净资产、11 项个股盈亏，以及 TWR/MWR 各 252 日实机读通，区间收益金额仍缺完整资金流和费用依据。基金 14 项持仓中 10 项已有盈亏，待补 4 项及账户收益历史。东方财富已有 5 项证券截图盈亏，账户历史收益仍需完整原始记录。另保留逐日 NAV 差额、本金、风险、指数/FX 和完整 PA/Flex 工作台、跨账户与真实身份验收。详见[当前项目状态](PROJECT_STATUS.md)。 |
| 提示精简和卡片加宽 | SCOPE138-32～35、45～49 | 相同核对原因只显示一次，原始内部状态码用适用的业务提示表达。卡片减少横向边距，日历保持七列。盈透 9 月提示已真机复验。加宽效果已复测 320/360/413/842 像素，本次取数的 360 像素日格宽 44.28 像素。最新加宽包已有主设备保数据安装证据，外屏日历和内屏日历仍待实机检查。 |

界面标准以[总控 MC-19](MASTER_CONTROL_PLAN.md#mc-19)的现行确认稿及产品共享组件为准。研究和账户分析的页面、详情、编辑、弹窗、选择器、历史、来源及异常恢复共享标题居中、折角返回、顶部图标、单行胶囊、卡片层级和文字对齐标准。验收包含真实填充、缺项、失败、只读和恢复，覆盖浅深色及其余适用皮肤、窄屏、内外屏和系统大字体。

完整验收逐项核对生产入口、实际数据来源及权限范围、金额或研究版本的证据、界面状态与目标设备。现有隔离交互和浏览器证据已挂到对应项，仍需完成真实研究资料与两组往返、账户剩余历史和数据口径、五主界面下各层级的真机视觉核对。核对收据和本次回归见 `.runtime/account-analysis-implementation-20261105/thread173/scope-review-20261120/`。

## 研究与全部关联业务

| 检查点 | 完整范围 | 当前边界 |
| --- | --- | --- |
| SCOPE138-01 公司选择与跨入口对应 | 公司目录、首页/自选/个股/市场进入、精确公司/版本、返回和草稿保护 | 待完整验收，局部证据沿原范围 |
| SCOPE138-02 普通和私人两组 | 普通本机资料与身份私有加密资料分别全功能检查，不能以一组代另一组 | 待完整验收，局部证据沿原范围 |
| SCOPE138-03 研究目录与正文 | 已有研究、搜索/筛选、目录与详情、完整正文和来源 | 待完整验收，局部证据沿原范围 |
| SCOPE138-04 原始资料全格式 | 文本/图片/PDF/扫描、定位、裁切纠正、原字节与SHA、权限和失败恢复 | 待完整验收，局部证据沿原范围 |
| SCOPE138-05 人工来源与归档 | 资料元数据、人工核对、历史归档、交易表来源和重复/冲突 | 待完整验收，局部证据沿原范围 |
| SCOPE138-06 证据链与纠错 | 支持/反证/中性、引用原件、补证、纠错/替代、待重评 | 待完整验收，局部证据沿原范围 |
| SCOPE138-07 问题与日志输入 | 问题、回答、行动和投资日志的编辑/保存/历史/未决恢复 | 待完整验收，局部证据沿原范围 |
| SCOPE138-08 候选和正式研究 | 候选编辑、完整审阅、人工发布、取消、修订与不可变历史 | 待完整验收，局部证据沿原范围 |
| SCOPE138-09 分支与冻结 | 分支比较、失败保预览、精确正式版本/证据冻结、旧记录可读 | 待完整验收，局部证据沿原范围 |
| SCOPE138-10 财务五子页 | 盈利预期、每股现金质量、综合复核、三张财务报表、财务指标；来源/期间/币种/修订 | 待完整验收，局部证据沿原范围 |
| SCOPE138-11 财务补充与来源 | SEC与其他已有源、原资料/汇率/单位转换、人工补充、差异；缺NOPAT/资本不得猜ROIC | 待完整验收，局部证据沿原范围 |
| SCOPE138-12 估值全部模型 | PE、FCF、DCF及当前其余模型的输入/适用性/单位/来源/三情景/敏感性；普通/私人分别 | 待完整验收，局部证据沿原范围 |
| SCOPE138-13 估值全版本动作 | 候选预览/发布/取消、正式版本、版本差异、完整来源、失效及旧版本恢复 | 待完整验收，局部证据沿原范围 |
| SCOPE138-14 机会全状态与数据 | 观察输入、原价格与时效、估值/逻辑/现金/仓位门禁、机会与风险、比较及缺项 | 待完整验收，局部证据沿原范围 |
| SCOPE138-15 投资决定及执行关联 | 本人计划、类型化决定、修订/撤回/多个执行/部分关联；证券和基金原事实独立 | 待完整验收，局部证据沿原范围 |
| SCOPE138-16 区间复盘与行动 | 同范围收益/研究/估值/决定/执行、原复盘正文、追加行动与历史 | 待完整验收，局部证据沿原范围 |
| SCOPE138-17 月季会议全流程 | 计划、候选、期间收益、原复盘、归档、修订/撤销、补跑与提醒精确返回 | 待完整验收，局部证据沿原范围 |
| SCOPE138-18 卖后完整跟踪 | 自然月计划/修订、原成交、固定时差、报价/公司行动/基准、报告与缺口 | 待完整验收，局部证据沿原范围 |
| SCOPE138-19 任务提醒与恢复 | 原17/25等历史工具不减；提醒处理/来源/定位、任务状态、Doze/重启/在途取消 | 待完整验收，局部证据沿原范围 |
| SCOPE138-20 贯通与安全回归 | 两实际研究组全程往返；跨公司/账户/身份拒串，晚回包、只读、锁定、草稿与未知保存 | 待完整验收，局部证据沿原范围 |

## 账户分析完整A–D及数据

| 检查点 | 完整范围 | 当前边界 |
| --- | --- | --- |
| SCOPE138-21 A账户与入口 | 盈透/基金/东方财富/账本入口、实际绑定、账户与币种隔离、原入口返回 | 待完整验收，局部证据沿原范围 |
| SCOPE138-22 A三页签 | 收益情况、资产情况、个股盈亏/基金盈亏；所有宽度单列 | 待完整验收，局部证据沿原范围 |
| SCOPE138-23 A列表全部动作 | 时间/自定义、盈亏/类别/搜索/排序、中文名/上市线、已清仓与区间小计 | 待完整验收，局部证据沿原范围 |
| SCOPE138-24 A完整详情 | 期间盈亏、已实现/未实现变化、分红、费税、交易/公司行为；基金申赎/再投/份额/NAV | 待完整验收，局部证据沿原范围 |
| SCOPE138-25 A渠道与份额边界 | 基金各渠道与明确汇总、跨渠道/账户转移不重复、当前持仓不能冒历史收益 | 待完整验收，局部证据沿原范围 |
| SCOPE138-26 B三种收益率 | TWR、MWR/XIRR、本金收益率不年化，累计与区间不混；来源/不可求解/多解 | 待完整验收，局部证据沿原范围 |
| SCOPE138-27 B完整本金 | 已确认本金/累计净收益与逐历史点；缺、零、负与期初缺项不以成本/资产代替 | 待完整验收，局部证据沿原范围 |
| SCOPE138-28 B三种曲线 | 收益率/收益额/总资产，净入金不算盈利、金额轴不混百分比、出入金标记 | 待完整验收，局部证据沿原范围 |
| SCOPE138-29 B四指定指数 | 沪深300/标普500/纳斯达克100/上证；选择/多选/弹窗空白关闭/图标、同端点币种与FX | 待完整验收，局部证据沿原范围 |
| SCOPE138-30 B基准口径 | PA原报参考与软件认证分开；TWR/MWR/本金同口径限制、价格指数与全收益属性 | 待完整验收，局部证据沿原范围 |
| SCOPE138-31 B曲线交互 | 十字线/拖动日期/同日与累计/领先百分点、极值/回撤、滚动优先、返回恢复 | 待完整验收，局部证据沿原范围 |
| SCOPE138-32 C实际南枫记日历 | 日/周/月/年/阶段，三组控件、完整居中日期导航、跳转和自然年 | 待完整验收，局部证据沿原范围 |
| SCOPE138-33 C日历数值 | 收益额/方法收益率、TWR连乘/MWR重算、本金期末累计；零/缺失/休市/未来区分 | 待完整验收，局部证据沿原范围 |
| SCOPE138-34 C贡献排行与往返 | 点选/长按日期→同期间贡献/证券详情→原日历位置；不漏清仓 | 待完整验收，局部证据沿原范围 |
| SCOPE138-35 C基金日期 | 净值归属/披露/采集三日期，QDII延迟/周末、各基金不同最新日期不冒今天 | 待完整验收，局部证据沿原范围 |
| SCOPE138-36 D资产构成 | 同范围总额、现金/融资/负债、类别/币种/市场/行业、权重与集中度 | 待完整验收，局部证据沿原范围 |
| SCOPE138-37 D基金穿透 | 渠道/类型/底层资产、披露日期与覆盖，未知暴露不能补零 | 待完整验收，局部证据沿原范围 |
| SCOPE138-38 D历史风险 | 最大回撤/波动率/Sharpe/Beta及基准，缺完整收益序列不能称正常认证 | 待完整验收，局部证据沿原范围 |
| SCOPE138-39 数据全链与历史 | 原119本地账单、PA313/252/95、Flex、历史补齐、每日收益、金额/原文/来源SHA/版本不减 | 待完整验收，局部证据沿原范围 |
| SCOPE138-40 数据缺口保留 | 204日NAV差额、完整本金、其他账户金额、指数/FX端点、真实绑定与Android缺口不可删 | 待完整验收，局部证据沿原范围 |
| SCOPE138-41 显示与分享隐私 | 金额附近隐藏、币种同单元、盈亏配色/资产本金中性、当前可复制分享及脱敏 | 待完整验收，局部证据沿原范围 |
| SCOPE138-42 生命周期及持久化 | 账户/渠道/页签/过滤/币种/图表/日历/滚动各自记忆，断网/迟回/冷重开/只读/锁定 | 待完整验收，局部证据沿原范围 |

## 五主界面统一设计与完整状态

| 检查点 | 完整范围 | 当前边界 |
| --- | --- | --- |
| SCOPE138-43 五个实际基准 | 首页、市场、自选、研究、资产；基准是当前确认主界面与共享组件，不能拿旧预览替代 | 待完整验收，局部证据沿原范围 |
| SCOPE138-44 全部层级 | 一级/二级/详情/弹窗/预览/选择器/来源/历史/确认/恢复都覆盖，不只首屏 | 待完整验收，局部证据沿原范围 |
| SCOPE138-45 顶栏与按钮 | 几何居中标题、单折角返回、顶栏真实图标、准确无障碍名；正文单行胶囊和软焦点 | 待完整验收，局部证据沿原范围 |
| SCOPE138-46 表单与内容层级 | 单行完整胶囊、Key同胶囊、多行完整正文安全内距、白卡轻阴影、精确长名称/金额不裁 | 待完整验收，局部证据沿原范围 |
| SCOPE138-47 有内容与全状态 | 正文/图表/历史/来源真实结果；空/部分/失败/重试/未决/只读/取消/修订，不用占位替代功能 | 待完整验收，局部证据沿原范围 |
| SCOPE138-48 皮肤与文字 | 原版浅色/中性炭黑及其余皮肤；标题/标签/正文/数值/按钮对齐，当前主题与涨跌偏好 | 待完整验收，局部证据沿原范围 |
| SCOPE138-49 完整适配与性能 | 320/360/412/413/842/1280按相关风险，真实系统大字、内外屏、滚动裁切/阴影/长帧 | 待完整验收，局部证据沿原范围 |
| SCOPE138-50 功能审阅与边界 | 去留/入口/小字理由随改同步；不加未经判断常驻按键，原Schema/权限/Provider边界保持 | 待完整验收，局部证据沿原范围 |

## 必须继续保留的实际缺口

- 研究：实际两组、完整私人非映射估值、其余估值模型/来源、全部版本与恢复、当前Android/真实身份加密库，不能用137的29场景冒全量。
- 账户：完整本金/软件认证风险、204日NAV组成差额、其他账户金额覆盖、多渠道与实际绑定、指数/FX缺端点、完整当前Android；PA原报参考不冒认证TWR/MWR/本金基准。
- 视觉：五主界面基准贯穿全部内容、二级/弹窗/历史/来源/确认与失败恢复；真实系统字号、全App长帧、Doze/重启与真在途取消独立保留。
- 原137及更早所有验收边界继续；源文件精确缺失仍UNKNOWN，不造别名、回执、假数据或模板；119原件仍本地可用。


## 141增量（不缩减原范围）

修复私人机会观察编辑、重读冻结汇总、重读来源和切换汇总时取消失败丢预览/换来源：保留原预览、输入与来源，取消成功才继续；兼容私人Native既有无cancel-token回执，普通精确回执守卫保留。另接通移动Runtime的直接ValuationObservationPrepare/Finish，沿既有Ledger计算/写者与会话清理，不改Schema、授权模型或Windows路径。

UI先1红转绿，再3来源行为红转绿；最终11定向交互通过（4新增场景、7既有）。actual-before浏览器复现私人预览丢失；最终7浏览器场景（私人320/412/842/1280/412dark、普通320/412），22失败取消动作及成功重试/再预览通过，0页面/console错误和外层溢出。Native纠正后的同输入actual-before为ANDROID_OPERATION_UNAVAILABLE、current绿色：当前生产mobile Runtime直接观察预览、取消不落记录、未确认/错token拒绝、只读重读保预览、重复确认不重写、锁定失效、冷重开原观察/估值/Thesis/计算一致。

UI使用明确合成请求夹具，不冒Runtime；Native独立process contract直接编译当前生产Runtime，身份服务/系统密钥为隔离合成边界，不冒实际Identity、OS密钥或当前安装Android。Native只覆盖直接观察；ValuationPortfolioSource、ValuationConcentrationInventory、ValuationObservationFromSummaryPrepare、ValuationObservationFromSummaryConcentrationPrepare仍未进入mobile支持清单，正常私人表单冻结来源全链尚未接通。Windows identity_client原有路径不是Android证据。

下一步：首要接通并验收上述4个移动私人冻结汇总/集中度动作：先生产调用方和真实Runtime红灯，复用Ledger已有唯一来源/计算/确认，覆盖失败/权限/取消/锁定/冷重读，不能只给UI mock普通回执。随后继续普通/私人候选编辑/计算/发布/取消/修订/未决恢复，按完整50索引推进全部研究、账户A–D和五主界面所有层级。


## 142增量（原范围不减）

接通移动私人SummaryFreeze、ValuationPortfolioSource、ValuationConcentrationInventory及两类ValuationObservationFromSummary准备动作；复用Ledger唯一冻结来源/计算/确认写者，InvestmentSession只持有会话预览。来源读取保留预览，准备新观察清理其他候选；不改Schema、权限模型、Windows路径或普通资料算法。功能审阅同步原入口，无新常驻按键。

生产Runtime隔离公开请求建立精确证券、账户、成交、行情原件和冻结汇总；先复现SummaryFreeze不可用，再四个来源动作全部ANDROID_OPERATION_UNAVAILABLE，接通后绿色。最终native-summary-final3通过现金980/组合1000/仓位20、集中度、取消不落地、来源/身份/证券/映射/确认/token/净资产指纹拒绝、锁定失效、重复确认不重写、冷重开冻结观察/Thesis/估值/计算一致；只读恢复工作区可读同一来源和清单，拒绝两类观察准备及冻结。旧直接观察当前回归通过；11机会表单交互回归通过。

Native进程合约直接编译当前生产mobile Runtime；身份服务与OS密钥为合成边界。UI交互合约为既有合成请求夹具，尚未将正常生产浏览器表单与本轮mobile Runtime回包串成一条链，也不是安装Android、真实Identity/密钥或本人实际业务验收。本轮无布局变更，未重复浏览器视觉矩阵；141七场景仅沿旧证据边界。

下一步：首先把正常私人冻结来源/集中度/机会表单接到当前mobile Runtime的隔离真实回包做跨层验收，尤其实际净资产冻结入口、精确证券、取消失败恢复与只读/锁定/冷读。可用现有进程合约扩展受控RPC夹具，不能拿UI mock和Native分测冒充同链。随后继续普通/私人候选编辑/计算/发布/取消/修订/未决恢复；按原50完整索引继续全部研究、账户A–D与五主界面所有层级。


## 143：私人冻结来源同链验收（原范围不减）

Chrome 412 normal CurrencySummaryPanel → same production mobile Runtime → exact SYNRESEARCH portfolio source 980/1000/20 → direct and concentration observation prepare → pre-dispatch failed cancellation retains preview/input → successful cancellation → save → cold reopen exact observation/valuation/thesis/calculation; invalid finish locks identity; isolated backup RecoveryConfirm opens readonly workspace; normal summary/history/source/inventory read and no write entry; 0 browser/page errors. Happy DOM same-chain test 1 passed; existing interactions 11 passed; existing native-summary contract passed.

Identity service, OS keys, account, security, market input and research/valuation seed are synthetic. Browser uses production components through an explicit request adapter to real mobile Runtime; not complete InvestmentWorkspace identity/native Android bridge, installed Android, real Identity/keys, or actual two research groups. Browser only 412; no new visual screenshot/multi-width acceptance. Injected cancel failure is pre-dispatch, not real in-flight/lost-response cancellation.

本轮仅验收夹具，无产品行为修改；全65仍31done/34pending。下一步：Normal/private research and valuation candidate edit/calculate/publish/cancel/revise/unresolved recovery through actual Runtime, then all50 research/account/five-screen scope. Reuse RPC; no mock substitution. 完整证据 `.runtime/account-analysis-implementation-20261105/thread143/acceptance-summary.json`。

## 144：估值修订入口与真实候选恢复（原范围不减）

Fixed missing ordinary/private valuation revision entry: explicit latest same-security base, same valuation series, preserved manual inputs, separate candidate/save/confirm and immutable previous publication. Existing feature review updated. Development RPC additionally routes real PrivateTaskDraft/Refs.

Red missing revision selector then green. 17 valuation interactions,11 adjacent research/receipt/version regressions, TypeScript and Vite build passed (existing large-chunk warning). Chrome normal private research/valuation forms -> actual mobile Runtime: post-commit reply loss, exact reread, no duplicate saves, encrypted pending research checkpoint/cold reopen without confirmation, research revision v2, cancel and frozen history; valuation PE v1 20/60/120 and v2 20/70/120 including 9-grid independent expectations, exact cold frozen publication read. 0 browser/page errors.

New selector separately verified in existing product PreviewShell at412/768/1280;412 screenshot viewed. Initial unscoped harness geometry/image is invalid visual evidence and retained as revision-unscoped-*; functional evidence remains valid.

Identity service, OS keys, security/source and account are synthetic. Explicit production-component-to-mobile-Runtime adapter; not full InvestmentWorkspace/native Android bridge or real identity/keys. Ordinary storage full chain, all four valuation models, actual two research groups, true in-flight cancellation/lost cancellation reply, complete visual/multiwidth/action matrix remain unverified.

Production frontend changed; no APK rebuilt/installed.142 ae8d4c candidate excludes144 and is historical only. Frontend type/build and runtime process binary validated; no current Android source freeze. 全65仍31done/34pending；完整来源、A–D/11/17/25、50检查点/75owner及历史边界保留。证据：144/acceptance-summary.json、candidate-result.json、revision-geometry.json。
