# G07 已登录最小原生窗口：正常表单、草稿、来源与重登

唯一串行后继01a0f461-f1be-7773-a471-b73142d5c034已创建，显式model=gpt-6.1-sol/thinking=medium；创建后只读SQLite核后继与原主线实际均gpt-6.1-sol/medium。wait_threads确认active/inProgress，后继已开始模型策略及交接只读核验。本聊天已停止源码/测试/构建，仅此文档回核补记；创建前722项WIP、Release129372响应、HEAD53fa319保留。最终阶段context_gate66.88%WARN，审计无硬错误。

2026-10-01，任务01a0f44d-81d2-72f1-bc6c-ab7ef80595ea；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。只读SQLite核双方实际均gpt-6.1-sol/medium。同checkout单主代理，719项起始WIP保留，HEAD53fa319/codex/v00-foundation不变。MC-00/02/03/04/10/12/13：导航和布局由UI负责；现金与成交由Ledger、原件由Research拥有，正常人工确认写入。不新增产品功能、常驻按钮、金融算法或迁移。

## 已验证的主旅程

旧G07_MIN_WINDOW_NATIVE_QA_20260929仅访客，不提升为已登录证据。新增独立min-window-native-probe.mjs及原生驱动exact入口，登录后新建隔离合成账本，再执行本次600×500主旅程。账户建立前的驱动通用导航曾恢复960×760，不冒称开户在最小窗口完成。

Windows MoveWindow设外窗，GetWindowRect读(80,80)-(680,580)，精确600×500；GetClientRect读584×461；WebView innerWidth/innerHeight584×461，GetDpiForWindow96，devicePixelRatio1，窗口Responding=true。未改变系统DPI，也未用CSSzoom替代系统缩放。隔离原生WebView2通过DOM select.change、正常button.click/form提交激活，不冒称OS鼠标或键盘点击；没有普通浏览器、编辑器、黑窗或设备。

现金25 USD/明确2026-09-05T00:00本机时点/顺序1/独立合成人工依据，在预览前经过11模块再回投资终端，全表单字段deepEqual；独立1000+25=1025，默认确认未选，正常预览→本人勾选→确认→正常展开已确认记录读取来源。随后正常合成CSV文件input.change→证券映射→全文件人工审阅→确认一笔1股×1 USD无费税成交，计算现金1024、现金事实余额1025；仅用作隔离证券前置，不是真实IBKR文件验证。

研究证券选择→新建研究→正常summary按外到内展开原件表单→本人填写来源/UTC发布时间/完整文本；跨估值、设置、基金中心再回研究，全原件表单输入deepEqual。生成待核对内容、明确本地展示授权、正常保存；读取非空来源及全文，原件document UTF8与独立文本逐字相等、独立SHA256相符。无合成研究模板、高级JSON业务写或私有写请求；生成JSON只正常只读审阅。原件SHA256 af475172bc208c02d5094c9be88b63b3d2094e50d02022d04919cd5da9a85e94。

正常CloseMainWindow退出，同隔离身份重登并恢复外窗600×500；现金来源正文逐字相同、完整原报告事实deepEqual、来源全文及文本逐字相同、字节独立SHA相符。原报告ID de96b02e702b482d8c098c395f4a4f0a。重登阅读直接选原证券，不新建空研究。

## 11模块末端与控件边界

每模块使用同一紧凑选择器，正常切换确认当前路由；仅选checkVisibility为true的末端标题/summary并scrollIntoView，读实际bounds。下列末端全部宽高非零、在584×461视口内、clips为空且bodyWidth584；这是可见末端可达，不等于各模块所有嵌套表单已验。

|模块|实际可见末端|
|---|---|
|首页|身份多币种汇总与历史审阅|
|投资终端|选择本地行情证据文件|
|基金中心|基金披露与直接持仓重叠 · 有限深度显式穿透|
|组合|FX完整归档历史|
|市场观察台|选择本地行情证据文件|
|公司研究|关联决策、复盘与会议|
|估值|透明估值与机会审阅 · 本地人工|
|机会观察|透明估值与机会审阅 · 本地人工|
|投资日志与会议|月度／季度投资会议 · 日历与复盘归档|
|提醒中心|定期存款到期待核对|
|设置|工程验证工具（独立于当前身份资料）|

最终日志另存43项控件/末端几何回执（含11导航及11末端重复测量），覆盖正常现金表单输入、预览/确认、现金来源、证券映射确认、研究来源/UTC/textarea、原件生成/授权/保存与阅读全文。裁切断言同时核视口四边、页面横向溢出及overflow祖先，不删除或放宽；不把所有初态标题称为业务表单全覆盖。

## 证据及失败

- .runtime/g07-min-window-native-final.log：exact主能力1/1零skip、业务19.8592555秒、总27.3583177秒，完整原件fact及读正文重登相等；包含实际窗口、导航和43项bounds。
- .runtime/g07-min-window-native-expanded.log：补全fact/控件回执前的同旅程1/1零skip19.5160784秒；最终以上述final为准，不重复扩测。
- 两个驱动文件node --check通过；产品源码未变，不重新构建App。复用已验完整FoundationProbe Debug，SHA40C2C35B1D4976A01EF86FFD7A6DB3F692841B5E6FFD36766D2A46E7ED0253CD；这不是本轮新编译。
- 每Node进程2048MiB，固定D:/CodexBuildCache/nanfeng-zhitou-tmp，串行运行；临时环境finally恢复。
- 首initial16.534秒为基金中心标题选择器漏summary；layout16.883秒FX假裁切，diagnostic-fixed明确目标checkVisibility=false，位于关闭的“身份多币种汇总”祖先，缓存矩形不代表可见控件；diagnostic首轮仅index插值ReferenceError。visible16.842秒是计数包含已挂载隐藏表单而可见筛选范围不同，现金跨模块deepEqual已通过，非草稿丢失。
- forms/source分别为现金来源在关闭记录区、导入成功文案旧预期；余额已1025/1024但不倒推整条绿。research为新建按钮未就绪，research-ready含不存在的标题字段，normal则遗漏外层“本地原文／证据／人工候选输入”折叠区。均保留红日志；按真实产品控件修驱动，未修改金融行为、增加timeout、自动丢草稿或内部写绕过。

普通Release129372标题南枫智投且Responding=true，磁盘SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA不变；无Debug/helper遗留。没有PNG视觉验收，不宣称颜色/悬停/焦点/全部嵌套控件无裁切。真实账户、真实系统缩放变化、权限失效、全部嵌套表单、安装升级与正式发布未验，整体G07/G01–G24不放行。

## 接续

阶段context_gate60.86% WARN，当前聊天停止源码、测试和构建，仅交接。下一优先核G14混合金融事实正常备份/隔离只读恢复主能力：旧研究恢复与现金/持仓/估值短收据不等于当前现金、成交、基金、定存及研究/估值混合包正常关窗重登全部核心对象精确读回。已有完整绿链则转总控真正主要余项，不重复本G07/G13/G18/G17或回包边角。不追求无边界全库广域测试；缺真实凭据/原件分支暂跳但不算完成。

旧next3712B已原字节备份docs/archive/next-codex-prompt-20261001-01a0f44d-before-g07.md，SHA DED711C89CD9F7496B77EDDCE82AB90C6A4754E4B2DC525857B5A5618349F071。工作流审计无硬错误；全局AGENTS软超限及既有Skill元数据警告在本任务范围外。
