# G09 待确认申购申请来源比较口径

2026-10-03；MC-00/05/09/10/12/13；Import拥有来源声明，FundOrder拥有请求/确认/撤单事实，FundSettlement与唯一现金账本拥有实际到账。此增量先建立纯核心比较规则，尚未建立持久化、Native、正常UI或新Release，不改变已冻结账本、schema5、旧来源协议或常驻入口。

第一有限口径为 `pending_subscribe_requested_amount`，只能用于原件明确标注的待确认申购申请金额。源原件ID/SHA、精确本人profile/account/currency、定位、对应理由和业务截止必须明确；缺来源金额/截止、请求金额或完整事实范围返回Unknown。申请估算、赎回份额、已确认金额与实际结算分别保留，不通过NAV换算、不跨币种/方向净额抵销、不将请求总和计入可用现金。普通“在途现金”原文若不能定位为本明确口径，应拒绝而不是猜测。

存储必须提供已审计的完整精确身份事实集及统一发布前缀，核心再按业务截止、知识时间和 `knowledge_end` 选择。`KnownOrder/KnownConfirmation/KnownTermination` 的 `fact_seq` 表示同一身份订单事实发布序列，不能用墙钟时间或账户ID替代。核心复用 `lifecycle_at_known`，对Pending Subscribe精确加总 requested_amount；撤单/确认后不再算待确认请求，迟录早业务事实只改变当前比较。调用者的 `complete` 和前缀必须由可信存储负责核验，不由前端声明。来源身份及原件原文/SHA的真实核验仍属下一存储闭环，纯核心检查字符串合法不等于验过原件。

当前 `fund_order_view(at)` 用全知事实、MAX_TIME_MS与无限前缀，因此只供当前页面，不能直接冻结成历史审阅。下一存储须复用 `identity_fund_orders::audit_connection/read_prefix` 和既有 canonical facts审计建立精确范围；确认时拒绝来源/配置/订单/确认/撤单的变化，历史复算当时边界，另算当前。旧来源确认不自动写订单或现金、不自动抵销差额；本人补录/撤单/正式确认/独立现金结算仍通过既有入口。

算法版本 `fund-pending-subscribe-source-v1`；差额为本地待确认申请金额减来源金额，仅在该标注口径内比较。`Comparison` 保留完整输入指纹（来源、双截止、完整性、发布边界和选中事实含发布时间）、参与请求ID及Unknown原因。核心本身不持久化历史，不得把纯函数旧对象未改写当成append-only或恢复证据。其他在途类别、partial/split/merged settlement、赎回实际到账、已变更现金绑定和缺映射仍须沿各自负责者独立贯通，不能以这层算法宣布完整在途完成。
