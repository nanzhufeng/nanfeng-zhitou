# V02 身份范围收益冻结恢复只读范围

状态：最小恢复专项合同进行中。

- 复用 `Ledger::backup_finance` 与 `financial_recovery::prepare/confirm`；不改变包格式、密钥、普通主库或迁移。
- 只读恢复必须通过既有 `portfolio_return_history` 与 `portfolio_return_by_id` 保真读取含 `fee_tax_proofs` 的冻结报告；关闭重开后仍相等。
- 恢复工作区不得调用 `prepare_portfolio_return`、`finish_portfolio_return` 或任何写入路径。Unknown、冲突与缺 FX 语义按冻结正文保留，不在恢复中重算或放宽。
- 仅使用临时 SQLCipher、测试密钥和合成 `-105/-100/-2/-3/+100`；无 UI、真实数据、网络、设备或发布。

## 实际合同证据（2026-09-11）

`identity_scoped_returns_pair_and_one_sided_boundary` 先以错误的主库 `open_identity` 重开恢复目录得到“数据操作失败”红灯；恢复库只能由既有 `financial_recovery::open(parent, workspace_id, ...)` 重审计并以只读方式打开。修正为该公开恢复 seam 后，定向合同 1/1 通过：冻结的 `fee_tax_proofs` 在备份、恢复确认、历史/按 ID 读取及关闭后重开均与原冻结对象完全相等；恢复工作区的 `prepare_portfolio_return` 与 `finish_portfolio_return` 均拒绝。未运行 UI、真实数据或网络路径。
