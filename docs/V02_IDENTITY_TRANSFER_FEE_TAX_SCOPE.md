# V02 身份收益入口的内部转账费用税费范围

状态：身份 storage 最小合同及桌面非零腿编辑/隔离 Windows 闭环已完成；仍不构成真实金融数据或 V02 整体放行。

## 已确认所有者与差距

- `core::portfolio_returns` 是工程转账确认、`TransferFeeTaxLegs`、`TransferMatch.fee_tax_reporting_fx` 与 v4 严格收益的唯一所有者；同名 storage 模块拥有 SQLCipher 确认、修订、快照与审计。
- `storage::portfolio_returns::scoped` 是身份范围收益的适配层，`financial_summary` 仍唯一产生身份范围的起止资产值。它的 `Kind::Pair` 只有 `other` 与 `zero_fees_confirmed`，并调用零费税双腿校验；不接收 raw `PairRequest`、不持久化 `TransferMatch`，也不冻结费用税费报告币换算。
- `PortfolioReturnsPanel` 的“范围内双边转账”只呈现另一腿选择和“零费税”复选；identity client 已有预览、本人复选、确认冻结、历史和按 ID 读取路径，但这些对象是 scoped `Frozen`，不是工程 v4 `PortfolioReturnSnapshot`。
- 恢复审阅工作区允许读取收益来源、历史和按 ID 冻结，同时拒绝 prepare/finish；它目前也没有 raw v4 转账确认或报告的身份只读投影。

## 拟采用的两层输入与冻结

1. 原币事实层：人工在双边转账审阅中明确本金、费用、税费、币种、两腿事件及来源理由；只能接受已存在借方现金 `-105 = -100 -2 -3` 与贷方 `+100` 的精确分解，不新建现金、成交或外部流。
2. 报告币证明层：费用税费的报告币金额、FX base/quote/rate、时点、observation/context ID 只能由既有 FX 所有者在预览时解析并冻结；界面可显示并要求人工复核来源选择，但不得接受可伪造的手填报告币成本或猜测 FX。

非零费用税费仅在两层都完整、同币同业务点、双腿不冲突且精确价值损耗匹配时才可生成预览。Unknown、部分配对、重复/冲突、缺失或不一致 FX 证明均保持 NotAvailable，不能以“费用/税款”单腿声明绕过内部转账配对。

## 后续最小增量与验收

- 扩展 scoped Draft/Choice 与身份映射，由 raw 转账所有者验证并返回冻结结果；不在 React 复制 Decimal、FX、TWR/XIRR 或转账匹配规则。
- 复用现有 identity preview token、复选、finish、历史和按 ID 读取；恢复审阅只允许同一冻结报告及完整两层来源回读，所有写动作拒绝。
- 红绿至少覆盖：非零 `-105/-100/-2/-3/+100`、重排、替换修订、旧零费税 scoped 冻结保真、未知/冲突/缺 FX 关闭、关闭重开与只读恢复读回。真实 UI/设备仅在合同和所有者接通后另行验收。

## 本轮事实（2026-09-11）

- 同日跨币种 UI 完整验收已完成：新 short `foundation-probe` 根中，真实表单把 `USD -105（100/2/3）` 与 `EUR +90` 互选，输入仅含 USD 原币事实；预览和冻结显示 `USD/EUR direct`、报告币 `-4.5 EUR`。重启后真实“离线进入”读回相同冻结；加密恢复后重启、列出并显式打开只读恢复工作区，再次 DOM 读回，并由 Native 拒绝 `portfolio_return_prepare`。
- 只读恢复工作区选择是运行期状态：重启后不会自动重新激活，必须走现有 RecoveryPanel 的“列出已恢复工作区 → 打开恢复工作区”操作；该明确选择不替换主库。证据根 `.runtime/validation/v02-cross-currency-fee-tax-ui-20260911/`，只使用本机合成资料。

- 跨币 UI 最小接线已完成：选择另一腿后，非零费用税费字段以借方币种回填；用户只能提交原币本金、费用、税费与来源，不能输入报告币成本或 FX。独立 TypeScript payload 合同和身份跨币 storage 合同通过。
- 跨币 WebView2 验收尚未完成：新短 `foundation-probe` 根可通过实际表单到达 `USD -5` 原币预览，但重启后的 identity boot 不可用，未获得重启读回、加密恢复只读 DOM 或拒写证据。此状态不影响已记录的同币闭环，也不得把 UI 接线或构建称为跨币桌面用户路径验收。

- scoped `Kind::Pair` 可选保存原币 `FeeTaxInput`；storage 使用 raw `transfer_fee_tax_legs` 与 `validate_fee_tax_pair` 验证既有双腿，再由 `financial_summary` 的既有 FX owner 冻结 `Conversion`。冻结报告包含原币 legs、报告币成本及 observation/context 证据；core scoped 结果版本为 `identity-scope-return-v2-fee-tax`。
- 身份定向合同实测 1/1：同币 `-105/-100/-2/-3/+100` 得到非外部总额 `0`、金额盈亏 `-5` 与一条冻结成本证明；部分配对仍关闭。桌面 TypeScript 检查通过。
- 桌面“范围内双边转账”现可明确开启非零费税，分别填写同币本金、费用、税费和“报告币 FX 证明及原币分解来源”；表单只把原币 `FeeTaxInput` 映射进 scoped Draft，报告币成本、汇率、观察/上下文 ID 始终由既有 FX 所有者在预览时冻结。任何字段未完、双腿不互选/不一致、现金事实冲突或缺 FX 均保持关闭状态，不能退回零费税确认。
- 当前源码 `target/debug/nanfeng-zhitou.exe` 已在既有 current-schema 合成隔离根以真实 Windows WebView2 CDP DOM 验收：两腿 CNY `-105/+100` 均填写本金 `100`、费用 `2`、税费 `3` 和来源说明，预览显示原币 `-2/-3/-5` 及冻结 `CNY/CNY native_currency` 证明；复选确认得到金额盈亏 `-5`。精确关闭 EXE 后同根读回，并通过加密备份恢复到独立只读工作区再次以 DOM 读回；只读仍拒绝写入。仅使用本机合成数据/loopback 身份服务，无真实数据、网络行情/API、交易、设备或发布。
