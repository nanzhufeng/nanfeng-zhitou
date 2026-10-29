# V02 多碎股继受同价现金替代并购验证（非 GUI）

2026-09-14。MC-02/03/04/12/13、ADR-129。v28/v29 在现有多继受同币种并购上，允许多个碎股继受共用企业行动观察中唯一冻结的原币 CIL 单价；不启动软件、不读取网络、不接触真实账户、资料、设备或发布。

## 严格边界

- 每个继受的精确数量可带碎股，但向零截断后的交付数量必须为正整数；每项碎股单位必须为正。
- 只有同一全局、正数 CIL 单价时才汇总全部碎股单位；这表示来源明确声明同一价格适用于所有碎股，不推断不同证券价格。
- 普通每股现金与全部碎股 CIL 在账户原币精确合并，再扣冻结税额；v29 正税额必须有两位辖区。继受成本继续按已冻结比例分配，唯一剩余成本归应收。
- 跨币或多报价的多个碎股继续 `fail closed`，并稳定返回 `multi_successor_merger_multi_fractional_cross_currency_unsupported`；不同 CIL 单价、缺 CIL、无碎股却给 CIL、自动交付、现金/成交/外汇/收益写入均不支持。

## 验证

| 验证面 | 结果 |
|---|---|
| Core | `same_currency_multi_successor_cash_merger_with_one_fractional_successor_is_reviewable` 通过：101 股、两个 1:2 继受各得 50.5，CIL 单价 8、每股现金 1；无税时 gross/net 均为 109、候选 v28，税 5/US 时 gross 109/net 104、候选 v29。 |
| Core 拒绝 | `cross_currency_multi_successor_cash_merger_with_one_fractional_successor_freezes_each_target_and_net_tax_receivable` 与 `cross_currency_multi_successor_fractional_cash_merger_freezes_each_distinct_quote_currency` 都通过：把第二继受改为 1:2 后，直接 FX 与逐目标多报价 FX 均无候选且返回同一拒绝码。 |
| SQLCipher | `multi_successor_multi_fractional_cash_merger_reopens_with_net_cash_binding_and_independent_deliveries` 通过：两项 50 股/成本 5,055 与 4,044，税后净额 104 的既有现金根绑定、独立交付与单项撤回隔离、审计和关闭重开一致；`untaxed_multi_successor_multi_fractional_cash_merger_reopens_with_exact_cash_binding` 通过同一链路的无税净额 109，且辖区保持为空。 |
| 回归与静态检查 | action contract 全量 Core 53/53、SQLCipher Storage 48/48 通过；core/storage 受影响 action contract Clippy 退出 0，仅保留既有 core 9、storage 41 条 warning。 |

这不是不同 CIL 单价、跨币多碎股、真实公司行动资料或 GUI 验收；这些范围仍不放行。
