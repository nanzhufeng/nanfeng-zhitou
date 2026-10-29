# 05｜Core Ledger 与金融数据模型

## 1. 核心原则

金融系统首先是数据正确性系统，其次才是分析系统。最危险的错误不是崩溃，而是汇率、成本、持仓和收益长期“看起来正常但实际错误”。

冻结原则：

- Instrument 使用内部稳定 ID，ticker/symbol 不是主键。
- Transaction/账务分录是事实源。
- Position 是派生状态和性能缓存，可随时重算。
- 历史价格、汇率、公司行为和估值必须版本化或按时点保存。
- 金额、数量、份额、汇率使用 Decimal 语义或整数精度，不使用二进制浮点作为持久化真相。
- 错误修正使用追加分录/冲销/校准，不静默覆盖历史。

## 2. 核心实体关系

```text
User
 ├─ Portfolio
 ├─ Account
 │   ├─ Transaction / LedgerEntry
 │   ├─ AccountSnapshot
 │   └─ ReconciliationRun
 └─ Liability

Instrument
 ├─ Listing / SymbolHistory
 ├─ CorporateAction
 ├─ PriceObservation
 └─ Position (由账户分录派生)

Currency
 └─ FXRateObservation
```

## 3. Currency

字段建议：

- `id`
- `code`：ISO 4217 或内部约定，例如 CNY/USD/HKD
- `name`
- `symbol`
- `minor_unit`：人民币/美元通常 2，基金份额不是货币
- `is_active`

每个 Portfolio 有 reporting currency；账户和交易保留原币，汇总时按指定 `as_of` 汇率折算。

## 4. FXRateObservation

必须保存：

- `base_currency_id`
- `quote_currency_id`
- `rate_decimal`
- `effective_at`
- `recorded_at`
- `source_id`
- `quality_status`

汇率方向必须统一定义，例如 1 base = rate quote。禁止在不同模块各自反向理解。

收益归因应单独计算汇率贡献，避免把人民币/美元变化混入标的本身收益。

## 5. Instrument 与 Listing

### Instrument

代表经济上同一资产：

- 稳定内部 UUID
- 类型：stock/ETF/fund/bond/cash 等
- 法定名称、ISIN/FIGI/基金代码等标识
- 发行人/公司关联
- 状态：active/suspended/delisted/merged

### Listing

表示某一交易所上市关系：

- instrument_id
- exchange/MIC
- symbol
- trading_currency
- valid_from/valid_to
- timezone

这样可处理更名、转板、退市、ADR/A/H 股、多市场代码变化，而不撕裂历史。

## 6. Account

字段建议：

- `id`, `user_id`, `institution_id`
- `name`, `account_type`, `base_currency_id`
- `status`: active/frozen/closed/archived
- `opened_at`, `closed_at`
- `sync_method`: api/import/ocr/manual/none
- `cost_basis_method`
- `privacy_level`

账户生命周期必须保留，关闭账户不能删除历史。

## 7. Transaction / LedgerEntry

交易应支持比 BUY/SELL 更完整的类型：

- BUY / SELL
- DIVIDEND_CASH / DIVIDEND_STOCK
- INTEREST
- FEE / TAX
- TRANSFER_IN / TRANSFER_OUT
- FX_CONVERSION
- FUND_SUBSCRIBE / FUND_REDEEM / FUND_CONVERT
- REINVESTMENT
- SPLIT / REVERSE_SPLIT（也可由 CorporateAction 驱动生成调整分录）
- RIGHTS_SUBSCRIPTION / BONUS_ISSUE
- CORRECTION / REVERSAL / BALANCE_ADJUSTMENT

关键字段：

- account_id, instrument_id
- quantity_decimal, unit_price_decimal
- gross_amount, fee_amount, tax_amount, net_amount
- transaction_currency
- trade_at（交易时间）
- settlement_at（结算时间）
- recorded_at（系统记录时间）
- source_id, import_batch_id
- external_id 和去重哈希
- reverses_transaction_id
- provenance

三种时间不得混为一个字段；跨市场和 T+1/T+2 必须保留时区。

## 8. Position

Position 是查询缓存：

- account_id + instrument_id + as_of
- settled_quantity / unsettled_quantity
- average_cost_original_currency
- book_cost
- derived_from_event_seq
- calculated_at

任何手动“修改持仓”必须转化为明确的校准/调整交易，经过预览并留下原因。

## 9. Cash 与 Liability

现金可以建模为账户内 Currency 余额，但不能与证券 Instrument 语义混乱；需要清楚区分可用、冻结、在途和应收现金。

Liability 独立实体：

- 信用卡、花呗、贷款等
- 余额、币种、利率、账单日、到期日、最低还款
- 最后确认/估算状态
- 还款与利息作为独立现金流

净资产 = 所有资产折算后总额 − 所有负债折算后总额。

## 10. Snapshot

每日或关键事件保存：

- account/portfolio 总值
- 现金、证券、基金、负债
- 原币和报告币
- 使用的价格/汇率版本
- confirmed/estimated 状态
- 数据可信度

快照用于历史曲线、离线查看和防止标的退市/API 下线后历史断裂。快照不是账务事实源，但必须可追溯到计算输入。

## 11. Append-only 和双时间

### 必须 append-only 的核心

- 原始导入文件及解析版本
- 已确认交易和修正分录
- 估值版本
- 研究/假设版本
- AI 原始输出和审计
- 对账结果

### 双时间

- `effective_at`：业务事实生效时间
- `recorded_at`：系统知道/记录该事实的时间

第一版至少在交易、价格/汇率、财务数据、估值和研究版本中保留这两个概念；无需一开始实现复杂通用双时间框架，但不得只留一个模糊 `date`。

## 12. 精度规则

- 金额建议以高精度 Decimal 字符串/数据库 NUMERIC 或最小单位整数存储，具体方案通过 ADR 固定。
- 基金份额至少支持 4–6 位小数。
- 汇率、净值和价格精度按资产类型定义，不在 UI 层随意截断后回写。
- 所有舍入规则集中管理并测试。

## 13. 数据不变量

必须通过数据库约束或领域校验保证：

- 交易币种存在且有效。
- 数量/价格符号与交易类型一致。
- Position 可从事件序列重算且与缓存一致。
- 使用的价格和汇率不能晚于快照 `as_of`，除非显式标记估算。
- 修正交易必须引用原交易或说明原因。
- 已归档/关闭账户不能新增普通交易，除非是补录/校准模式。
