# V02 公司行为调整提案验证

公司行为提案只接收已解析的 Pending 行为与冻结的前置持仓快照。Split/ReverseSplit 输出数量按精确比率变换、账面成本保持不变；CashDividend 输出以冻结总数量计算的现金权益。提案固定携带 action ID、position snapshot ID 和来源指纹，供人工审阅。

Conflict 或 Unknown 行为只返回无提案状态；Rights、SpinOff、Merger、换代码及其他未覆盖种类显式标记 `unsupported_action_kind`。本阶段绝不写入 TradeExecution、cash_events 或 position cache，也不完成并购、拆分、配股入账。

可替换 proposal cache 只保存可重建 JSON 与输入指纹，进入现金审计 v17 与恢复核验。黄金测试和独立进程合同覆盖拆分、冲突、无提案、事务回滚/提交重开，以及变化的行为或冻结持仓指纹导致缓存拒绝；没有真实公司数据、网络、导入或界面。
