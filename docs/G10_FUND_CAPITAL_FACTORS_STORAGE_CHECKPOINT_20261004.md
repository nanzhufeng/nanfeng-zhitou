# G10 实际申赎本金 NAV／FX：公开核心与存储检查点

2026-10-04；唯一串行编码者01a102a3-e01d-7612-b6d5-a2ffe9292e7d；MC-00/04/12/13；[ADR](ADR_G10_FUND_CAPITAL_FACTORS_20261004.md)。完整G01–G24未完成。实际NativeJSON、原界面v2消费和新普通App尚待；静态首版和本增量不替代一般再投/费税/转移/定存能力。当前前端明确拒v2，不错误展示；功能审阅列出状态，无新常驻按键。

启动交接ready/真实env线程ID模型门禁exit0且targetVerified=true，主线与自身实际gpt-6.1-sol/medium。前任33SHA零差、多代三入口suffix全保留、25protected/330正式零差。核实时发现fund_contribution_legs/allocate_fund_contribution_legs已有按独立实际receipt分配本金与现金腿，复用其审计，不称一般贡献全缺。fund_settlements::assess的fee=None与unexplained=None不能证明无费；非零unexplained仍可能Ready，归因明确拒它。

新增CapitalLeg保存receipt/order/confirmation/cash flow身份、现金与基金组件ID、实际有符号份额、确认NAV、独立本金、完整receipt source与实际时点FX。旧Item空legs默认省略，旧v1静态输出保持；有leg仅v2。适配器只读同冻结receipt/publication/现金/FX前缀，沿原领域来源所有权核完整两端范围、显式fee0/unexplained0、确认价值=实际本金=份额×NAV、确认与到账同业务时点。拒分拆合并、修订/终止、其他经济流、未结算/缺确认/缺直接FX等。核心核逐端/逐leg所有者、业务与知识时点、原币请求×真实rate、双腿身份/同来源/本金与换算值相抵、份额滚动、现金滚动及精确分项/总额；错误清全部item和报告金额。不得叠旧基金金额贡献或现金FX。

公开Ledger独立金标USD现金1000/基金100份NAV2，申购20份NAV2.5实际50、赎回10份NAV2.8实际28，末110份NAV3/现金978；EUR FX .8/.85/.87/.9，期初960/期末1177.2/收益217.2。基金NAV97.2、FX21.66、净118.86；现金NAV0、FX98.34；总FX120。实际同币NAV108/FX0/total108沿NativeCurrency/rate=None无观察恒等。正常重开与同TestKeys认证readonly恢复及readonly重开核跨币/同币贡献、完整history与旧冻结bytes，readonly拒确认。8类public core篡改拒并清金额；4类公开来源缺费用/实际51但确认50/到账不同日/缺结算分别准确拒Unknown。

日志全保留：red第一夹具申赎申请字段错；gap缺Settlement分类致原money_pnl=None，两者不算有效目标red。control-red先通过原冻结217.2后观察NAV null，才有效缺口。green实际分项21.66正确、原手算22.14错误；独立算术200×.1+50×.05−28×.03=21.66及现金100−2.5+.84=98.34，修ADR/预期不改正确公式。final2/2/2.46秒；final-boundaries1/2因缺结算已被更早sources issues拒economic_flow_present，而预期错写order_present；verified最终2/2、零ignored、4.89秒exit0。同币、准确原因、正常/恢复重开以verified为准。

相邻实际Release：core1/1/0秒；static Ledger1/1/.96秒；legacy2/2/.57秒完整v1/v2 bytes；证券完整additive1/1/.32秒。Native cargo check --release --tests exit0/36.18秒只编译，不是实际JSON验收。本轮未新App/Native测试/DTO DOM/本人金融GUI/Key/安装升级/签名发布，不复用旧C700B8A0启动冒当前。未重跑31配置长测。固定D缓存、jobs1/stack8388608/testthreads1；C59302842368/D426411307008可用核实；当前无本轮产品测试/进程在跑。

下一唯一串行先ready/动态自身模型/新manifest verify及全部entry suffix/protection。原33现在core/mixed_fund_factors.rs、core/tests/mixed_fund_factors_contract.rs、storage/scoped/mixed_factors.rs和featureReviewCatalog.ts四项本轮有意差，其余29零差；旧21/42历史既有差异保持，不重capture旧收据。新manifest绑定本阶段前真实三入口987705/157222/159125，并继续986558/156267/158260、985533/155359/157514、984713/154666/157084等全部旧代。

继续实际Native finance JSON明确confirm→带period_coverage冻结→锁定拒读→Offline正常重开完整history/frozen bytes，输出真实v2 DTO；沿原MixedFactorsResult/contributionRead/mixedFactorsRead让v1兼容与v2本金精确消费。前端BigInt逐leg、receipt source与原frozen flows/proof/现金source绑定，双腿/份额/本金/FX时点及公式精确核验；不能只信sum自洽。原贡献显示实际申赎份额、本金、到账时点及来源；功能审阅更新实际已验状态，无新按钮。actual NativeDTO DOM正向和篡改专项、相邻read/tsc后当前源码775+ inputs绑定唯一app.ps1 release新普通App、新隔离窗口/隐藏helper/finally listeners0。不要在此重跑已绿存储全套或旧启动；若最新源码需要实际缺口修复才定向回归。

闭合后继续一般再投分配权利/新增份额、实际费税、双端转移、定存本金/到账利息与既有证券price/dividend/interest/fee/tax/FX，逐项独立金标与来源合同；所有总额不重叠回对同冻结。房产/私募/保险第一版不做。完整原24行及全WIP/历史原bytes保持，不以局部绿或prompt结束总目标。可信锚、独立未到账、真实格式许可准确率、本人GUI、旧发行receipt、新KeyP0/签名发布需具体授权输入；禁循环旧A/B/清910/明文fallback/同库第三hash/放宽floor。无provider外发、正式数据凭据设备干预；所有环境禁connectedAndroidTest。
