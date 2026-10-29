# V02 公司行为显式应用许可验证

本增量只创建不可变的 `CorporateActionApplyAuthorization`。它绑定当前未 supersede 的批准审阅、action/position、冻结提案输入及完整输出指纹、操作人、理由、时间和唯一许可 ID。相同 ID 与相同载荷可重试；同 ID 的不同载荷冲突。

许可创建前再次验证批准审阅和当前提案完全等价。拒绝审阅、过期提案、无审阅、已被 supersede 的审阅以及 `NoProposal` 都被拒绝。许可不是应用：它不执行拆分或分红，不写 trade executions、position projections、成本、cash events 或账本。实际金融应用服务仍是后续工作。

许可事实只追加并进入审计/恢复 v23。合同覆盖当前批准叶节点、幂等、过期与 supersede 拒绝、事务内进程退出回滚和提交后重开。没有真实公告、账户、网络、GUI 或金融事实写入。
