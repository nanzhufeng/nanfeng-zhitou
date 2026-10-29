# V05 基金确认订单与只读份额投影验证

对应总控：MC-03、MC-04、MC-10、MC-12 的 V05 放行项，以及 MC-13 的数据、时间、恢复和失败问题。

第一段以 core::fund_orders 为唯一订单事实所有者。FundOrder 是不可变申请或冲销事实，保存平台来源、去重键、来源指纹、申请金额/份额、估算值/时点、申请日和披露日；FundOrderConfirmation 只绑定已保存订单，分别保存确认份额、确认价值、确认 NAV、确认日、净值日期、披露日和官方/人工来源证据。存在 NAV 时必须有来源给出的净值日期，不使用设备日期推断 QDII 净值。

第二段以 core::fund_position_projection 作为只读移动平均成本投影。只取截至截点的已确认订单：申购与分红再投增加份额和成本，赎回按明确移动平均成本扣减份额并计算已实现盈亏，现金分红只累计现金权益而不伪造份额。未确认订单和订单估算值不进入份额、成本或估值；估值只以确认 NAV 和明确净值日期计算。

无法可靠重放时不会给出正常持仓：无已确认订单、确认价值或确认 NAV 返回 Unknown；同一净值日期冲突返回 Unknown；份额不足、来源冲突或已确认冲销链返回 Blocked。冲销链在本阶段不自动选择替代解释。投影缓存写入独立表，读取与恢复审计都会从订单事实重放并比较完整结果和输入指纹，缓存不写 cash_events、交易执行、持仓事实或真实基金平台。

SQLCipher Schema 24 保存订单与确认，Schema 25 保存可重建投影缓存；恢复审计升级 v25，恢复域接受数据版本 2–25。订单与确认保持追加，重复来源拒绝，缓存可以替换但不可删除。

定向验证：

- cargo test -p nanfeng-storage --test fund_orders_contract --test fund_orders_process_contract：订单/确认、日期、来源、分红、冲销和跨进程合同通过。
- cargo test -p nanfeng-storage --test fund_position_projection_contract --test fund_position_projection_process_contract：3 项投影合同和 1 项独立进程合同通过，覆盖已确认移动平均、待确认排除、估算值排除、缺 NAV Unknown、份额不足和冲销链 Blocked、缓存过期拒绝、事务回滚与重开。
- cargo test -p nanfeng-storage --test cash_recovery_contract：v25 备份恢复后订单、确认、缓存和审计指纹一致。
- 尚未运行真实基金平台、账户、网络、真实导入、Windows/Android UI、统一账本现金投影、基金对账或披露日穿透重叠分析；V05 仍未放行。
基金现金影响补充：FundCashEffects 仅从确认记录派生。申购标记外部流出，赎回和现金分红标记外部流入，分红再投标记内部再投；每项保留订单、确认、来源指纹、币种和确认/披露日期。待确认、估算值不会成为现金影响；缺确认价值为 Unknown，冲销链和来源冲突为 Blocked。Schema 26 的缓存只供后续统一对账读取，不写入 cash_events 或交易账本，也不等同完整现金对账。