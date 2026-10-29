# M3 单条持仓来源与原本地投影的只读对账

MC03/09/12/13/15-M3：复用Ledger.read_at与原LocalLedgerView.positions，不新增持仓公式或校准事件。原ReconcileFile只返回CashCheck，不能作为positions/NAV接口。

新增原Ledger读侧比较/回执接口。本人明确原Conid到稳定listing的映射、账户/原币、报告日期的本地时刻与UTC偏移、已交收或交易日数量口径、单条来源覆盖及依据。无隐式now、零持仓、FX或账户/证券推断；没有本地投影或当前来源/资产语义不适用时为Unknown。只比较该单条来源的原数量，不声称整个账户覆盖、成本算法等同或NAV完成。

保存独立、不可变的加密对账回执（Schema68），记录原Raw/parser/hash、完整映射、原投影/输入指纹与报告时点；原金融事实、Raw、Parsed和Frozen不改。重复command id先核原输入，不重新生成或覆盖旧回执；回读注明来源与本地输入是否仍当前。最新Raw换版拒绝旧来源生成新对账，但旧回执保留。原owner/access/source和只读恢复库门禁保持。

本增量的Stock/LONG/乘数1来源可提供原数量比较；不适用的资产/方向/乘数明确Unknown，后续完整资产矩阵、成本/公司行为及NAV按MASTER继续，不能把本阶段限定合同称完整M3。

恢复审计补充：备份生成与隔离恢复核验共用broker_position_comparison::audit_facts；检查回执完整性、身份/账户/原币/原时点、command输入hash、原Raw字节及历史parser版本/parsed/record映射和已存投影字段一致性。只核原历史回执，不使用最新Raw或当前投影重算，不改既有Frozen/审计摘要序列化协议；无Schema68表的旧库保持可读，正常迁移追加空表。损坏回执显式拒绝备份与恢复，历史来源已经过期不是损坏。具体验证层由本阶段收据记录。
