# M3 SD 与明确同一经济事件多腿审阅

2026-10-11；MC-03/04/05/09/14/16/18，Security授权、Import来源、原CorporateSource及ActionApplication拥有各自原职责。本轮用户已授权SD本人应用与必要多来源腿协议，不新增金融模型或Schema。

## 当前事实与决定

原领域StockDividend支持精确总份额比率（例如11/10），保留总成本、不生成现金/成交；但券商来源映射、本人应用入口及前台事件选择均缺SD。真实Native红灯分别为TYPE_UNSUPPORTED及“当前本人入口仅支持现金分红与拆并股”。本轮接通原能力，不把UI类型标签当完成。

IBKR官方Corporate Actions Flex将SD列为Stock Dividend，Quantity是相关数量，Transaction ID标识一项交易，不能单独证明独立发行人经济行为：https://www.ibkrguides.com/reportingreference/reportguide/corporate%20actionsfq.htm（本轮实际核对，更新2025-03-20）。用户必须另提供明确总份额比率与映射/条款证据，不从Quantity、描述或多腿之和猜比率。

## 原来源的多腿协议

Review可选增加group_id及source_leg_ids；空值省略序列化，旧单来源回执保持原canonical reason与事件键。多腿必须由本人逐腿选择，并提供稳定发行人经济事件标识及条款证据。Native重建完整Raw/parser/hash来源，要求所有同日相关来源腿已覆盖且稳定ID唯一、排序规范、含当前锚点；各腿原账户、币种、Conid、symbol、STK、类型和有效时点完全一致，数量存在且现金相关值为零/缺失。不同类型/时间或归属不能机械合并；必须回到独立来源语义审阅。

一组只产生一个原source Event，event_key为reviewed:<group_id>，比率仍本人审阅的总单位比。归档与正式应用分别确认。重复腿、遗漏腿、外来腿或欠明确事件标识拒绝。来源Raw改版需重新解析/审阅，旧Frozen不可变；原ALREADY_APPLIED保守核验继续防改标识/改Raw重复应用。此轮不支持同日同证券多个独立发行人事件的自动区分，必须有进一步领域语义，不能通过逐腿应用绕过。

## 验收与边界

原领域拒绝零碎股，2股经11/10的负例应返回fractional_share_policy_unsupported且不写账；不改变该政策。单SD与多腿SD从原Runtime公开源→原候选→本人应用，独立2股/总成本201经3/2变3股，现金799.25及原成交/现金事件不变。错误owner/access/腿归属、重复/遗漏、原件换版、重复确认/同token查询、冷读、备份恢复只读与真实DTO前台消费须有本轮证据。FS/RS保持必要相邻回归；SO/其它行为、非零现金、多类型腿和全账户/真实IBKR/AppARM/正式验签保留余项，完整M3前不跳M4。

回滚仅撤新增SD入口及可选多腿审阅协议与本轮组件/测试；保留既有1717WIP、原账本、Raw/Frozen/回执及失败证据。不清理凭据/数据，不发布。
