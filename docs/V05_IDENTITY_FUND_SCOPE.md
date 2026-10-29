# V05 身份基金资料与只读对账

状态：本增量已实现并通过定向/真实Windows合成验收，完整V05未关闭；基线f3c0834；MC-05/08/12 V05及MC-13。唯一增量：已认证身份内五平台本地配置→原文文件归档→明确确认合格对账单→严格只读审阅→重启/只读恢复一致。

所有权：fund_platform_profiles仍拥有配置，fund_statement_snapshots拥有声明快照，fund_orders及fund_position_projection拥有已确认订单投影，fund_reconciliation拥有matched/difference/unknown。本轮仅补身份绑定/原文收据及公开纯读用例；不把页面变成计算或事实所有者。fund_nav独立净值和fund_overlap穿透已调查，不从声明对账单自动发布official NAV或穿透持仓。

五平台南方/建信/华安/景顺长城/广发默认disabled只读占位；明确配置追加版本，账户使用本地不透明引用，配置从不等于connected或verified。只接至多16KiB的合成本地JSON协议，不接真实账号/API/凭据/用户CSV/网络。原文、SHA、范围、币种、份额、净值日期/披露日期/估值截止和解析问题可见；失败原文保留。估算不可matched。归档不创建基金买卖、现金或调账；合格声明需明确确认才能进入canonical snapshot，重复不新增。关闭/身份切换或来源/配置变化使未确认预览失效。

订单UI不在本轮：身份库缺基金证券定义/基金现金桥生命周期，现有纯存储订单接口不足以证明完整用户确认闭环。无已确认订单时Unknown；算法已有matched/difference场景定向复核，不能把声明份额作为确认订单以伪造matched。

迁移追加新身份catalog，既有SQL不改；旧库审计不得创建表。恢复只读允许配置状态/文件/对账历史读取，拒绝配置/归档/确认。备份恢复和active事实指纹纳入新增事实，无新增事实保持旧指纹。设置功能审阅同步建议保留折叠审阅区，不新增常驻导航。

最低验收：五平台默认disabled、配置状态诚实、跨身份拒绝、原文SHA及解析失败保留、归档/确认幂等和原子性、估算/缺确认Unknown、原核心matched/difference、只读无事实写、重启/备份恢复/active审计、readonly写入拒绝、Windows合成UI完成及原1093/799/6995不变。完整V05/V00–V10不关闭。

验收与回退见[V05身份基金验收](V05_IDENTITY_FUND_VALIDATION.md)。历史收据冻结当时profile、声明及订单/确认前缀，当前比较另行纯读。
