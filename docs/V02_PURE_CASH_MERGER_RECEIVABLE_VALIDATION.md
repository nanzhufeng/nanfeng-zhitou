# V02 纯现金并购应收、确认与现金根绑定验证

2026-09-14。对应 MC-02/03/04/12/13 与 ADR-132。本记录保留 2026-09-13 的无税应收验证，并补充当前税后净额和既有现金根绑定范围。全部核验只使用合成成交、合成公司行为和临时 SQLCipher 库；没有启动 EXE/GUI、联网、读取真实账户或资料、操作设备或发布。

## 严格范围

`MergerAcquisition` 没有继受证券或比例条款时，100 股、每股 USD 2、原账面成本 USD 10,010 的合成纯现金并购，冻结 gross USD 200、无税 net USD 200 的应收。源仓数量和账面成本随后为零；应收保留其 USD 10,010 成本归属，且 `receivable_confirmed=false`、`cash_booked=false`。没有合成现金、成交、收益或 FX 事实。

正税必须同时有两位辖区：税 USD 15／US 时，冻结 gross USD 200、tax USD 15、net USD 185。Human 确认不写现金；只有确认后，才可将同账户、同币种、同金额且早已存在的正向现金根以精确应收指纹绑定。绑定本身仍是审计事实，不创建现金。

## 拒绝边界

- 缺支付日、零/负现金、继受证券或比例条款、继受成本/Listing 字段、未结算、同毫秒或冲突来源、身份/单位/币种不一致均拒绝。
- 负税、税额大于等于税前额、缺辖区、非法辖区或零税却提供辖区均拒绝。
- 现金根不精确、错账户、错币种、未确认应收、错指纹或后续失效时均不能绑定；不会借绑定创建、修订或冲正现金。

## 本轮验证

| 验证面 | 结果 |
|---|---|
| Core 候选与重放 | `cargo test -p nanfeng-core --test action_application_contract pure_cash_merger_freezes_a_confirmable_receivable_without_cash_booking --offline`：**1 passed, 0 failed** |
| SQLCipher 应收确认、撤回、审计与重开 | `cargo test -p nanfeng-storage --test action_application_contract pure_cash_merger_receivable_survives_reopen_and_audit --offline`：**1 passed, 0 failed** |
| SQLCipher 精确现金根绑定与重开 | `cargo test -p nanfeng-storage --test action_application_contract confirmed_merger_receivable_binds_only_to_an_existing_exact_cash_root_and_reopens --offline`：**1 passed, 0 failed** |

这是 V02 的一个限定本地账本闭环，不代表实际到账、真实税务、GUI、V02 或总控方案已完成。
