# M3 普通负 Dividend 的已付款更正合同

最新状态（2026-10-09）：原Core/Storage公开收益全链黄金及旧冻结/冷读通过，当前1pass+相邻5pass；source-bound更正证明共享于声明及证券贡献，默认任意负Dividend/Interest仍拒，原正版本不改。事实与输入边界见 `M3_DIVIDEND_CORRECTION_CURRENT_HANDOFF_01a11f9e.md`、`m3-dividend-01a11f9e-closure.json`。第二行情确认失败实际是夹具148字节理由超原128上限，不是价格/记录时间变化；已有两端估值无需重复确认。Native/UI/TTL/ARM/手机及完整M3仍未完成。以下状态段为前f6d过程，不能覆盖本段最新证据。

状态：Storage更正模式WIP、未完成Native/UI/收益闭环。首次资源门禁未启动测试，后实际canonical paid receipt红灯已捕获并修复；早期现金/取消/幂等1pass，随后完整收益合同仍失败（None；另行行情确认Domain(Invalid)），不得称完整金融结果已验证。最新现场与许可生命周期待核见 `M3_DIVIDEND_CORRECTION_CURRENT_HANDOFF_01a11f6d.md`。旧保护保持，所有实际写入仅隔离合成合同临时库。

对应 MC-04/12/13/14.6–14.9/18；沿原 Ledger、现金 Journal 和公司行为所有者实现，不改变成本法、权益条款或原已确认历史。

## 语义与唯一入口

普通 `Dividends` 的负现金来源只能作为本人明确选择的原已支付分红的调整，不能通过通用经济事件入口入账。保留 `BROKER_DIVIDEND_ENTITLEMENT_REVIEW_REQUIRED`。Payment In Lieu、预扣税腿不冒充普通负 Dividend。

本人选择原已应用权益及其 canonical paid receipt；后端核对当前 owner、账户、原币、上市线、原 source receipt 的证券与 Conid，以及新负来源的 Raw/Hash/parser/稳定 ID。金额、日期或同名不得自动匹配。原权益税前、税款、净额仍是原事实；新来源只贡献自身明确的负现金金额，不修改或反推权益、税率、持仓、成本。

更正沿原现金 Journal 追加一条来源绑定的负现金调整及原回执引用。原正现金、原权益和 paid receipt 保留不可变历史；原权益已支付标记描述原付款已经入账，并不伪造新权益，也不重新开放同一原付款。调整后的实际现金与收益由原计算层对正付款和负调整共同重放。不会自动认定权益取消；权益条款变更仍须独立公司行为确认。

本次支持净现金原付款的调整。累计负调整不得超过该已付款净额；税前/税款多腿付款没有独立净现金付款证据时拒绝，不能把腿合计猜成新的净付款。

## 事务、确认与读取

同一原 Dividend bridge 的 `prepare/cancel/finish/read` 处理明确的已付款更正模式。预览保留原权益和 canonical paid receipt；取消不写。本人独立确认后，新负现金与来源绑定在原 Journal 事务内提交；稳定 ID 跨来源 owner 唯一。重复确认先读原回执，不再次写入。未知结果保留相同 token 并先读回；不得生成新请求补绿。

预览绑定当前 FinancialPrefix、最新原件/解析、原映射、原权益与原付款完整回执，过期或任何相关变化拒绝确认。不同身份、缺原来源、缺原回执、已撤销付款、上市线/币种/账户/Conid不一致及超额调整均 fail closed。业务材料只进隔离合成合同或私有 service，不触碰真实 Raw、账户或数据库。

## 验收

独立合成原已确认正付款 8.75 USD、已有持仓 2 股/成本201、现金807.75；明确负调整-8.75后现金799，净股息收入0，原交易费-1及旧冻结收益结果不变。预览/取消不改变完整现金历史，确认幂等，原正付款和回执仍可读。完整 M3 的 crossRaw、clock expiry、ARM、当前源码绑定包及正常手机17owner综合验收仍独立待办。
