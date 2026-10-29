# V02 转账费用税费确认、存储重放与严格收益核心验证

2026-09-11，对应 MC-03/04/12/13、V02、D-07 与 ADR-050/053。本增量只完成已存在现金事实上的确认、修订和存储重放，不新增金融事实、SQL Schema、网络、账户、GUI、设备或发布操作。

## 已完成合同

- `TransferFeeTaxLegs` 精确保存借方本金、贷方本金、借方费用、借方税费、费用税费合计、内部合计和账户合计。非零同币样例为 `-100 +100 -2 -3 = -5`：本金内部合计为零，账户只减少费用税费 `5`。
- 新 `ConfirmTransfer` 必须显式带 `PairRequest.fee_tax_legs`。旧确认正文缺字段只由 `validate_existing_transfer` 历史重放入口接受，且仍要求既有 `zero_fees_confirmed=true`；新确认不能用缺字段默认为零。
- 非零腿的借方与贷方必须同币，腿币种必须等于借方来源币种，借方既有现金变化必须精确等于本金、费用和税费之和。借方费用/税费方向异常、币种不符、总额不平衡、跨日 transit 或重复非零确认均拒绝。
- `portfolio_transfer_approvals` 只追加冻结的确认或修订正文。非零确认和替换修订均不新增 `cash_events`、成交或外部现金流；替换预览只保留一条替代确认，防止费用税费双计。

## 定向证据

| 验证面 | 实际结果 |
|---|---|
| core JSON/腿与严格收益 | `portfolio_returns_contract` 18/18；含显式新 JSON、旧零费税 JSON、非零 round-trip、严格 Decimal 腿算术、v4 网格/TWR/XIRR、重排、替换修订和关闭情况 |
| storage 确认/修订与 v4 快照 | `portfolio_returns_contract` 13/13；新增同币 `-105 = -100 -2 -3` 确认、重试、修订、旧正文存储重放、v4 快照/缓存/替换修订，以及异币/符号/不平衡/重复拒绝 |
| 独立进程重开 | `portfolio_returns_process_contract` 4/4；新增非零费用腿的确认、快照、替换修订、关闭重开与缓存 readback；既有 v1/v2/v3 样例同次回归 |
| 空白检查 | 受影响文件的 `git diff --check` 通过；没有运行 rustfmt，以保留既有 `identity_client.rs` 大型 WIP |

命令：`./scripts/cargo.ps1 @('test','--offline','-p','nanfeng-core','-p','nanfeng-storage','--test','portfolio_returns_contract','--test','portfolio_returns_process_contract','--features','platform-credential-tests')`。

## 未完成边界

## 身份范围收益真实 DOM 补充（2026-09-11）

当前源码在独立 foundation-probe 合成根经真实 WebView2 CDP 验证：不同顺序 `10/11` 的 `-105/+100` 即使互选并填写相同 `USD/100/2/3` 仍返回 `fee_tax_pair_invalid` 与 `transfer_pair_incomplete`，保持关闭；相同 `effective_ms` 且相同顺序 `20` 的两腿可预览 `-100/+100/-2/-3=-5 USD`，显示 `USD/USD` 冻结成本 `-5`，本人复选冻结后重启同根可读回同一冻结。此为本机隔离合成数据，不是实际账户或市场/FX 服务验证。备份恢复的文件选择尚未产生预览，故只读恢复仍未验收。

本轮新增纯核心严格收益验证：已确认 `-105 = -100 -2 -3`、`+100` 的 `-100/+100` 仍是内部本金，`-5 USD` 按冻结同点 FX `0.9` 成为 `-4.5 EUR` 的组合成本，而不进入外部流。独立网格为 `3000 → 2970 → 2965.5`，后续唯一外部 `+1000 USD` 换算为 `+900 EUR`，money PnL 为 `725`，TWR 为 `3767/20616`。纯核心合同现为 `portfolio_returns_contract` 18/18，另覆盖重排、替换修订、Unknown、冲突和未冻结成本关闭。

本轮已运行 v4 的 SQLCipher 存储重放与独立进程重开，但没有专属 V02 只读恢复入口可复用，因而没有声称只读恢复通过；也未运行用户入口。不得将这些本地隔离证据误报为真实业务路径已经完成。
