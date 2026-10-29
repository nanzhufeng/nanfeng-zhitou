# V06 基金未占用确认执行覆盖验证

对应 MC-06 / MC-12 / MC-13。本增量补齐类型化 FundUnit 决定的只读执行覆盖：在既有同一身份、账户、基金、币种、方向、确认状态与撤回门禁下，列出仍可由人工关联的精确确认 ID。它不是自动关联、计划完成认证、证券成交、收益或贡献归因。

## 唯一所有者与范围

- `research::decisions::fund_links` 仍是基金确认来源、关联占用和可关联性验证的唯一所有者；`research::decisions::links` 只消费同一验证器的只读候选 ID，不能在 UI 或复盘侧重算或手填。
- 新建的 `decision-execution-review-v5-fund-coverage` 冻结同一基金来源前缀内的未占用 ID；`v1`–`v4` 继续按原算法与原字节读取，不以当前候选回填历史。
- 非 FundUnit、非可执行决定、方向不符、终止/未确认、币种/账户/基金不符、已经有效占用或未通过既有关联验证的确认均不列出。

## 定向验收

1. `native_fund_execution_link_uses_confirmed_fund_units_and_one_time_tokens` 先创建一条已确认但未关联的 FundUnit 确认，断言当前 `fund_coverage.unallocated_active_confirmation_ids` 仅返回该精确 ID；随后仍须通过人工预览、复选与一次性 token 才能保存关联。
2. 同一用例继续验证已关联确认从可关联候选中消失、分批未指定不被猜测、加密备份恢复后只读拒绝基金关联写入，并将新复盘冻结为 `v5`。
3. `ReviewExecutionSources.contract.mjs` 验证冻结复盘展示未占用确认 ID 与“不自动关联或认定计划完成”边界；TypeScript 检查与 Vite production build 覆盖消费者。

## 未覆盖与回滚

未接入真实基金平台、账户、资料或网络；没有 GUI/EXE/安装验收。本地合成结果不证明真实来源归属或完整 V06 放行。回滚只能停止创建新 v5 快照或隐藏新增只读显示，不能删除 v5 读取、审计或旧 v1–v4 兼容。
