# V06 总收益当前工作树复核（2026-09-13）

## 范围

本记录只复核当前未提交的 V06 总收益实现及其已接入的本地测试边界；不启动桌面软件，不访问真实账户、行情、API、设备或发布渠道。

## 已复核的行为

- 核心 `sell_total_return` 合同：现金分红、支付后再投资、拆并股、ADR 比率、严格 `(start,end]` 区间、同毫秒顺序、未知／冲突来源、未来应收、三段显式 FX 和资产／基准严格比较均通过。有效的多继受并购（v25 形态）明确返回 `corporate_action_type_not_supported`，绝不作为零事件或可计算总收益。外币再投资黄金值为 `10 EUR -> 20 USD -> 2/9` 单位、拆股后 `22/9`，期末 `968/9 EUR`，收益 `79/405`。
- SQLCipher 卖后报告：完整来源、精确冻结、备份恢复和不写现金／成交／持仓的公共 seam 通过；身份工作区全量回归保持通过。
- Native 财务入口：一次性令牌冻结资产与基准腿，收益差 `1/10`、相对财富比 `11/10`；重复令牌拒绝。该项是 Rust 单元测试，不是 GUI 启动或点击验收。

## 实测命令与结果

| 命令 | 结果 | 日志 |
| --- | --- | --- |
| `cargo test -p nanfeng-core --test sell_total_return_contract --offline` | 11 passed, 0 failed | `.runtime/validation/total-return/core-rerun-20260913.log` |
| `cargo test -p nanfeng-storage --test identity_workspace_contract --offline` | 44 passed, 0 failed | `.runtime/validation/total-return/storage-suite-rerun-20260913.log` |
| `cargo test -p nanfeng-zhitou --features foundation-probe sell_followup_native_benchmark_total_return_is_frozen_by_one_time_token --offline` | 1 passed, 0 failed | `.runtime/validation/total-return/native-benchmark-rerun-20260913.log` |

命令均带既有的单任务 Cargo 限流和 Core／Storage debug 配置。Native 编译只出现既有 `identity_client.rs` 未使用导入／多余 `mut` 警告及 Windows 链接器提示；没有启动 EXE 或 GUI。

## 2026-09-14：基金事件补充合同

- `FundDistribution` 与 `FundSplit` 已在同一纯总收益路径上以独立常量验证：100 起点、每份分配 10、2:1 基金拆分、期末 55，精确得到终值 120、期末单位 2、收益 `1/5`；步骤明确记录为 `fund_distribution`、`fund_split`，不写任何金融事实。
- 本轮 `cargo test -p nanfeng-core --test sell_total_return_contract --offline` 为 **12 passed, 0 failed**。这补的是首批已声明基金事件的行为证据，不扩大到其他公司行动，也不代表 V06 或总控方案放行。
- 同一基金事件链已进入身份 SQLCipher 路径：基金分配→支付后再投→基金拆分后以 post-action 期末报价得到冻结终值 `132/5`、期末单位 `4`，并在备份恢复后逐字节读回；定向 `identity_workspace_contract` **1 passed, 0 failed**，且对原账户的读前后结果相等，不写现金、成交或持仓。
- 同一链也进入 Native 一次性令牌公共入口：基金分配 USD 10 后 2:1 基金拆分，以期末价格 USD 1.6 得到终值 USD 13.2、期末单位 `2`；资产／基准差仍为 `1/10`、相对财富比 `11/10`。定向 `sell_followup_native_benchmark_total_return_is_frozen_by_one_time_token` **1 passed, 0 failed**，令牌只读冻结且重复使用仍拒绝。

## 未放行范围

这不是 V06 或总控方案整体完成证明。真实数据／账户／行情／API、设备、发布与新的桌面交互验收均未做；保留已有大范围未提交 WIP，不做清理、提交或覆盖。
