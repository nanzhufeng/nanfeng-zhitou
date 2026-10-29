# M3 单条来源数量与成本金额的版本化只读证明

MC03/09/12/13/15-M3/18.5；延续ADR_M3_POSITION_SOURCE_COMPARISON_20261010，不修改金融真相或成本公式。

IBKR [Open Positions Flex官方说明](https://www.ibkrguides.com/reportingreference/reportguide/open%20positionsfq.htm)将costBasisMoney解释为数量与成本价格对应的成本金额；这不是市场价值，也不证明其税务方法等于本地移动平均。新政策reported_amount_vs_original_book_cost仅精确比较原报告金额与原PositionProjection.book_cost，分别保留原政策版本，不猜手续费/税/FX/市价，不校准账本。

新回执cost_proof.version=2，数量状态、成本状态和总体状态分开；任一明确差异为总体difference，两项均matched才为总体matched，其余unknown。只支持原STK/Long/乘数1和已有V1/V2/V3成本投影；其余范围按MASTER保留。已交收数量仍有未交收量时完整交易日book_cost不是已交收成本，成本Unknown；trade_date复用原已交收+未交收数量及原成本。

成本缺失/空字段保留None，不补零；position parser版本升v2-optional-cost，月档已有组合parser键因此换版。历史parsed仍按原版本加载，Some金额序列化保持原标量。无新增表或Schema；旧Receipt新增字段default/skip-none，旧数量回执cost_proof缺席时只显示历史数量范围，不能称成本已比较。旧数量-only实物JSON/Hash/恢复演练尚未放行。

account_relation仅是客户端审阅声明，不是映射系统或授权。创建成本证明前调用原activity_cash_mapping，复用已确认Trade/Cash关系；已有A关系时改两个客户端ID到同币B仍拒绝。原关系没有建立时成本Unknown，不在此建立或静默改绑。确认关系快照随v2证明保存；其历史审计独立锚定原映射的恶意重算Hash包负例仍待补，不以本轮正常生成/恢复证据泛化完整恢复安全。

Raw/parser/原投影/时点/金额/账户/当前性和重复命令沿原回执与恢复审计边界保存。正常比较只新增原比较表的不可变回执，原现金/交易/Raw/Frozen不改；新修订只标旧回执过期，不重算旧结果。设置功能审阅沿原月档条目更新，不新增常驻导航。当前实现与验证边界详见M3_POSITION_COST_CURRENT_HANDOFF_01a12996.md。
