# V05 基金成本投影版本化范围

基线7020407；MC-04/05/12/13；ADR-077。修复已实测的非整除全部赎回尾差，保留v1冻结字节。新当前查询/新确认/新对账采用fund-moving-average-v2；全部赎回直接分摊剩余book_cost，部分赎回仍16位MidpointNearestEven平均成本×份额，剩余成本留给最后赎回，不机械清零部分持仓。

版本唯一入口：core project默认v2，project_version只认v1/v2，未知拒绝。Ready沿用projection.version；Unknown/Blocked新增默认v1且序列化省略v1的显式字段，以保留旧非Ready字节并标识新非Ready。缺字段仅代表既有v1，不把未知值回退。原v1指纹及公式保持。

调用矩阵：identity_funds Receipt按其reconciliation报告版本重放source_prefix；identity_fund_orders Anchor同理，Confirmation按内嵌Result的统一version读取。当前fund_order_view与新确认显式v2，未知版本或过期旧预览拒绝。fund_reconciliation报告版本和投影版本一并映射，v1指纹旧常量原样；当前估值/对账经source采用v2。工程fund_position_projection和fund_reconciliation缓存load/audit按缓存自身版本重放、保留旧字节，refresh为v2；不自动重写旧缓存/事实，无schema。

验收：旧cost-tail红灯字面样例v1成本1e-16、v2成本0/realized0；非整除部分→全赎、新旧同输入差异、未知版本拒绝；旧Ready/Unknown/Blocked序列化、新非Ready、Receipt/Confirmation/Anchor与工程缓存重开恢复。身份/Native/构建/固定Windows当前v2、旧收据v1、新确认v2、非整除合成全赎及恢复只读，源码清单/EXE绑定。保留既有数据、凭据与原Bible，不接真实数据/API/外部服务或设备。完整V05不关闭。
