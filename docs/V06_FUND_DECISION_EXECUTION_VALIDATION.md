# V06 基金执行关联验证记录

日期：2026-09-14。对应 ADR-134 与 MC-04/06/12/13；仅验证本地 Rust/SQLCipher 存储边界，不启动应用，不接触真实资料、账户、网络、设备或发布。

## 已验证

- `cargo check --offline -p nanfeng-storage --lib`：通过。
- `cargo test --offline -p nanfeng-storage --lib fund_links_require_exact_fund_unit_identity -- --nocapture`：1 passed。合成目录中 FundUnit 可被识别，Stock 不能冒充 FundUnit；确认关联可撤回，撤回后释放确认，重复占用被拒绝。
- `cargo test --offline -p nanfeng-storage --lib fund_execution_coverage_keeps_shares_and_value_separate_from_trade_metrics -- --nocapture`：1 passed。统一决定视图的基金覆盖只读 `FundActual.shares/value`，不会借用证券成交的数量、gross、fee 或 tax 字段。
- `cargo test --offline -p nanfeng-storage --lib research::decisions`：9 passed。覆盖 FundUnit 身份、可撤回占用、旧审阅前缀、基金覆盖、未指定批次保真、旧 JSON 兼容，以及基金确认只能显式关联到该决定版本的有效批次；指定第一批时确认金额/份额只计入该批、超净值上限 ID 可见，其他批和未分配区不被污染。
- `cargo test --offline -p nanfeng-storage --lib legacy_staged_budget_bytes_omit_the_new_fund_field -- --nocapture`：1 passed。本轮复跑；旧证券分批预算 JSON 读取后仍省略新的基金字段，保持既有回放字节形状。
- `cargo test --offline -p nanfeng-storage --lib staged_budget_keeps_fund_execution_total_honestly_unassigned -- --nocapture`：1 passed。本轮复跑；未指定批次的基金确认只保留 `FundActual { shares, value }`、基金覆盖与确认 ID，绝不自动归属价格／预算 tranche 或证券成交字段。
- `cargo test --offline -p nanfeng-zhitou --features foundation-probe native_fund_execution_link_uses_confirmed_fund_units_and_one_time_tokens`：1 passed。本轮以临时合成 SQLCipher 库完成公开链路：显式基金账户→基金声明确认（同步发布本地 `FundUnit`／`FUND` Listing）→订单候选→确认原文归档→确认发布→带两批预算的 Native 决定关联。只允许同账户、同 FundUnit、同币种的已确认申购来源进入 Buy 决定；越界第 3 批被拒绝，第 1 批的 10 份／CNY 20 只计入该批并如实标为超过 CNY 10 预算，第二批与未分配区不被污染，也不借用证券 `gross/fee/tax`。活动库备份恢复及关闭重开后，类型化决定视图 JSON 与冻结复盘 bytes 均精确一致，恢复库新增关联被只读门禁拒绝；撤回并重挂同一确认后，备份恢复和关闭重开后的完整类型化决定视图仍一致。撤回 token 同样不能复用。未写真实基金、成交、现金、费税或持仓。
- `cargo test --offline -p nanfeng-zhitou --features foundation-probe explicit_fund_account_configuration_invalidates_preview_and_recovery_is_readonly`：1 passed。确认后的本地基金声明能被类型化决定读取为 `FUND` Listing；恢复路径仍只读。确认审计会拒绝缺失 `FundUnit` 或 Listing 的收据。
- `npm run check`（`apps/desktop-mobile`）：通过。类型化决定折叠卡的只读基金摘要／覆盖、基金确认的批次选择与预览、按批确认金额/份额及净值上限提示、未分配确认总额、基金关联的选择／一次性确认／撤回交互均通过 TypeScript 静态检查；未启动应用。
- 核心基金方向、确认、分红、跨币、事后关联和重复确认边界沿用范围文档记录的 `typed_decision_contract` 4/4 证据；本轮未重跑该核心套件。

## 未验证与停止边界

未完成真实 GUI 运行验收；该 Native 合同不等于页面交互验收。基金分批预算的未指定与显式第一批归属现均已完成加密备份恢复、关闭重开与恢复只读拒写。一次尝试编译完整 `identity_workspace_contract` 测试目标会并行构建大量既有进程探针，Windows 返回页面文件不足（1455）；未清理、未覆盖任何现有构建产物，改以单任务合同取得本轮证据。
