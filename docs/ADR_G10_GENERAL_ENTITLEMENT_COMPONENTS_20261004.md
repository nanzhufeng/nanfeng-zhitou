# G10 一般组合独立权益与申赎费用共同归因

2026-10-04；MC-00/04/05/12/13；Return Engine拥有因子，FundSettlement与独立权益领域拥有原件、发布链及实际现金事实。唯一串行编码者01a105df-26a3-7201-9206-881a3e0f5c42。

公开合同general_capital_fees_independent_cross_date_entitlement_reinvestment_factors：red01为夹具遗漏v3发布链父原件；补初始毛权益原件与费用事件修订后red02先通过USD1219→1374/PNL155、EUR975.2→1236.6/PNL261.4与组件118.11/143.29，再明确拒mixed_decimal_or_endpoint_mismatch。不是已获正常前端门禁的生产漏算。

独立金额：期初现金799/证券220/基金200；申购确认50实付52费2、赎回确认28实收27费1；独立权益毛28，实际fee1@330/tax2@332，net25@335再投10份NAV2.5。期末现金774/证券240/基金120×3=360。NAV360−200−(50−28)−25=113；USD price20+NAV113+dividend28−fee4−tax2=155。EUR NAV101.7，毛权益28×.88=24.64，费用−(2×.85+1×.87+1×.89)=−3.46，税−2×.895=−1.79，FX122.31；合261.4。账户118.11与基金143.29保持实际净现金边界，基金FX22.2，账户FX100.11，不重复计算本金或现金收益。

新FundEntitlementsV4且含账户资产、完整coverage的general冻结使用frozen-general-mixed-factors-v4-independent-entitlements；基金组件使用frozen-general-fund-component-factors-v4-independent-entitlements。复用原independent_refs、发布链/原件SHA/消费前缀、Pa/Pb和实际日期FX。组件现金只保两端来源证明，收益归账户适配。仅在新明确组件v4中把资本fee累积与独立权益fee相加；旧general/component版本、whole v1–v7、旧冻结原bytes与旧重放行为保留。未知版本拒绝，不用残差造FX或放宽实际本金校验。

验收顺序：独立两币公开红绿→错配拒及旧版本/bytes、normal/readonly恢复重开→实际Native原JSON/日志DTO→原UI版本/原件/费用累加与功能审阅→必要相邻/tsc/当前普通App→完整G01–G24。当前仅有效红灯。真实来源许可、可信锚、本人GUI/newKey、安装签名发布均未扩授权。
