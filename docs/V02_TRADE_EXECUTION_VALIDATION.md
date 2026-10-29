# V02 交易执行事实验证

`TradeExecution` 是单账户、单 Instrument、原交易币种的追加式成交事实。它保存买卖方向、正数量、正执行价、非负费税、交易/结算/记录时间、来源、去重 ID、来源版本及可选冲销目标。执行价是实际成交事实；市场价格仍属于 V01 PriceObservation，两者不可混用。所有数值均为 Decimal 文本，不使用浮点。

Schema 12 验证活跃账户、启用交易币种、Instrument/Listing revision 和 Listing currency；`(owner, account, source, dedup_id)` 为实际唯一约束。冲销引用既有同账户、同 catalog/instrument 的更早记录，保留原记录而不删除或覆盖。JSON/哈希/关系字段读回逐项核验，更新、删除、重复键替换均拒绝。审计 v12、恢复 data version 12 及独立进程中断回滚/提交重开合同已接入。

本增量不生成持仓、成本、现金、可用/在途余额、税务、收益或公司行为分录；不连接导入文件、行情、网络、真实账户、GUI 或设备。
