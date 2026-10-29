# G10 混合基金现金 NAV／FX：存储与期间声明检查点

2026-10-04；唯一串行编码者01a10272-7976-77b2-aa03-a4a25e934f39；MC-00/04/12/13；[ADR](ADR_G10_MIXED_FUND_CASH_FACTORS_20261003.md)。完整 G01–G24 未完成，静态混合首版不替代一般申赎/再投/费税/定存及其他资产范围。新 Native JSON、DTO DOM、界面可达路径与普通 Release 尚待。

交接ready后动态模型门禁exit0/targetVerified=true，主线与自身gpt-6.1-sol/medium。前任42SHA零差、旧20仅已说明两测试差、三入口所有历史suffix、25protected/330正式零差。源码金融算法/schema无改动；增加core/mixed_fund_factors.rs、scoped/mixed_factors.rs和公开Ledger专项。原ContributionReport新增可选mixed_fund_factors只读报告，Frozen新增可选period_coverage（None省略保留旧bytes），旧finish接口继续无声明兼容。新finish_with_period_coverage由原确认边界保存本人完整期间声明，校验本人、scope、from/to/known、声明时间、完整sources指纹及实际冻结source refs；不是外部覆盖认证。Native原PortfolioReturnFinish可选参数已路由，旧构造填None；尚未实际Native专项。

现有基金原件只具时点字段，没有完整期间覆盖；空事件列表不能证明外部无流。报告明确human_declared_complete_period，缺声明Unknown。完整本地已审计冻结sources与双端prefix内检查基金候选/确认/终止/结算，期间现金流、证券/定存本金、缺官方NAV/直接FX或部分范围拒加总。双端份额相等仅额外核对。报告保存组件身份、官方NAV来源、确认份额、原币金额和FX观察/context IDs；NAV变化按期末FX、期初资产FX变化独立相加并回对同冻结money_pnl。

公开Ledger独立金标USD现金1000+基金100份NAV2→3，FX USD/EUR.8→.9：opening960/closing1170/pnl210，NAV90+FX120（现金100+基金20）。最初initial日志失败是FX recorded<effective夹具，修合法记录时间后gap日志真正观察缺mixed字段Null而red。green Release1/1/.72秒；final Release1/1/.88秒零ignored/exit0增加source指纹/known/scope/from失配拒、取消不写、旧缺声明Unknown、基金两端100份但期间确认费用现金流且完整声明仍拒mixed total。旧净资产及金融计算未重跑冒当前证据。

final还核正常重开、同TestKeys认证readonly恢复及readonly重开：完整收益history bytes、新/旧冻结bytes和贡献一致，readonly确认明确拒写。合成来源/Keys，不冒跨设备/真实资料/Windows新Key/本人GUI。原legacy相邻第一次编译失败为遗漏一个Frozen测试构造None，修后Release2/2/.58秒、零ignored、exit0保持旧v1/v2完整bytes及历史审计；日志g10-mixed-fund-factor-legacy(-final).log均保留。Native cargo check --release --tests真实exit0/34.31秒（既有warnings），只证明编译，不是JSON/运行。Rust固定D/jobs1/stack8388608/testthreads1；启动C60628537344/D426656690176空闲；未建第二缓存或新App。

下一串行：先新证据verify/entries和旧42差异解释（identity_client.rs、ledger.rs、featureReviewCatalog.ts三项预期差，旧日志/其他39零差），保护及历史suffix。审查core公开calculate对coverage/endpoint FX intrinsic验证是否需加强，再相邻证券完整additive最小回归；不要重跑31长测。实现原PortfolioReturnsPanel冻结审阅的本人期间完整声明/原因/source refs、原FrozenContribution入口消费新报告并拒错frozenID/时间/币种/source/prefix与不完整金额；缺声明旧记录Unknown，功能审阅已有新行且明确UI未完成，不新增常驻按钮/身份墙。真实Native finance JSON必须确认→冻结→锁定→正常重开原bytes，打印actual DTO再DOM专项Node2048/concurrency1；当前公开storage测试不能冒actual Native。后继完整本轮源inputs绑定后唯一app.ps1 -Mode release新构建/新隔离窗口隐藏helper/finally listener0；旧39479ABF/770仅前任源码普通EXE，不冒当前。

一般混合合同保留ADR：申赎独立实际份额/结算本金，再投权利/新增份额，实际费税/转移两端范围、定存本金/实际结算利息、既有证券分解，分项禁止重叠，总额必须精确回对。每个后续实现先独立金标与完整来源合同，不能用永久Unknown替代一般规则。完整原24行、所有WIP/旧schema/算法/历史bytes保留；可信锚/独立未到账/真实许可准确率/本人GUI/发行receipt/新KeyP0/签名发布需具体输入授权；禁provider外发/正式数据凭据设备操作，所有环境禁connectedAndroidTest。
