# G10 一般混合组合的基金资本双腿

2026-10-04；MC-00/04/05/12/13，Return Engine 负责归因，FundSettlement 负责原件与实际现金事实。串行编码者 01a10585-f2b8-7671-b3f9-ce0602511d8a。

公开合同独立金标：USD 期初现金799、证券220、基金200，共1219；申购20份×2.5=50，赎回10份×2.8=28；期末现金777、证券240、基金330，共1347，PNL128=价格20+NAV108。EUR端点975.2→1212.3，PNL237.1=价格18+NAV97.2+FX121.9；账户118.24、基金118.86。申赎实际日FX分别.85/.87，两端.8/.9。期前费用1已在成本，不重复扣。有效red01先通过端点及PNL后拒 attribution_settlement_scope_unsupported。

新有期间基金资本流的一般mixed冻结使用 frozen-general-mixed-factors-v2-capital-boundaries；旧v1读取拒资本流保持，旧缺字段保持bytes与旧算法。新的基金组件报告 frozen-general-fund-component-factors-v2 保留真实现金端点和两端CapitalLeg作为边界证明；现金证明项不计算收益小计，账户收益由独立证券/账户适配拥有。核心先完整验证双端receipt/确认/份额/金额/FX，再仅汇总基金因素，不能重复加现金收益。

复用 fund_contribution_legs/allocate 严格来源前缀审计；只支持既有零费、同币、完整两端的Subscribe/Redeem实际结算；不放宽split/merge、日期缺口、单端边界或未知费用。term与普通经济现金流仍由原账户适配审计。旧whole基金v1–v7合同不改变。

验收按独立公开红绿/旧冻结/normal及readonly恢复→实际Native→原UI与功能审阅→相邻/tsc/当前普通App推进。未验层不宣称完成；继续证券期间完整来源与全部G01–G24，无真实凭据、本人资料、设备、外发、安装或签名发布扩权。
