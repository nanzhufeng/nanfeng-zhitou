# M3 NAV 可用核对：复用稳定账户对应与原净资产链

2026-10-10；MC03/09/13/14.6/14.7/18。本轮唯一writer01a1248e，ROOT只读。状态：实现与验证进行中，不声明已放行。

原实现永久列出来源数字及账户声明缺口。修复范围仅月档NAV结果，不更换金融算法、不校准Raw/Parsed/Frozen、不扩大broker权限，不将现金当NAV。

账户对应优先读取原成交/现金确认拥有的稳定BrokerAccountMappings：来源账户＋原币必须已通过原写入口绑定唯一当前owner本地账户。NAV页面逐账户选择只表达本人本次范围；机械校验必须比对已确认稳定对应、准确scope成员、来源Raw/parser/hash及原账户币种。没有原对应即Unknown，不能用本次勾选替代来源关系。该对应源于本人已确认原件，不证明真实券商身份或材料真实性；真实IBKR层另验。

NAV数字覆盖与全结单覆盖分离。最初把27字段全必填/全部相加的实现已被官方模式定义否定，不作为放行依据。按[IBKR官方Change in NAV](https://www.ibkrguides.com/reportingreference/reportguide/changeinnav_fq.htm)（2025-03-20更新，本轮实时全文核）：MTM仅markToMarket；R&U仅realized/changeInUnrealized/forexCommissions。原件唯一互斥标记判模式，缺/混合标记Unknown，零值也不能掩盖模式冲突。

只加模式对应项与明确的顶层流量；dividends已包括预扣/871m及股息应计、interest已包括利息应计、depositsWithdrawals已包括内部现金转移，其子项保留但不重复相加。Net Forex Trading的条件FX含义及fees/commissions/tax receivables、softDollars余额含义尚无完整可审计处理；本轮仅接受这些字段原件显式为零，缺失或非零均Unknown并逐字段列出，不猜入账。必要顶层项缺失也Unknown，不用缺字段当零。两种模式采用非零独立预期及互斥冲突/缺项/歧义负例；这是一版有界支持协议，不承诺所有真实Flex配置都已支持。

原typed Parsed结构与parser版本不变，27名称常量仅复用原提取清单；不把全结单complete_numeric_schema_verified改真。新回执coverage协议mode-v2保留模式、可加项、已包括子项与缺口；旧Schema69回执没有coverage时仍精确读回，不重写历史。正式已部署的模式协议变更仍需版本化兼容验证。

历史审计责任：coverage=None沿原完整性审计；原prototype的original-confirmed-broker-account-nav-v1须按其原27项覆盖/精确相加协议核字节和版本事实，不能套新模式规则判旧内容损坏。v1的原语义已知不兼容官方模式，即使数学核验相符也只标历史/未验证，不作为当前正常一致证明。不改变其receipt JSON/status/Raw/Parsed/Frozen；新结果只能另生成mode-v2回执。本轮v1曾仅用于隔离Native原型且未产出正式App/用户交付，仍以独立None/v1合成旧行验证备份恢复保真。

两端净NAV均由原Ledger.net_worth_preview的原现金/证券/基金/定存估值、FX和债务完整历史得出。本人负责完整本地范围与时点/偏移选择及来源真实性声明；程序负责owner、稳定对应、范围集合、证券语义/上市线、原来源与前缀、报价/FX年龄、债务历史及源数字恒等式。缺基金源对应、完整债务历史或时点行情不得给正常一致/差异。完整源码没有支持的来源类别保持Unknown，不谎称整份NAV已覆盖。

回执保留原映射与两端全部报告，command id原输入幂等、只读回执恢复、历史标志、备份审计沿原路径。既有不可变Unknown回执不重算、不改写；新协议只生成新回执。Schema69表结构不变；68→69独立旧库迁移与完整恢复仍需本轮实际验证。前台只复用原月档卡及设置功能审阅，没有新常驻导航。

本轮主要验收为真实Native公开Runtime正常已知一致/差异与必要债务/FX/范围安全、原前缀历史、独立旧库迁移和精确恢复/来源换版/Frozen保真；真实DTO消费者及当前TS分别报告，不冒AppIPC、ARM、设备或正式签名。资源沿原start6979321856/stop3758096384/jobs1/600秒，阶段WARN只收口交接，不扩大分页或Node堆。回滚仅撤本协议增量，保留既有全部WIP、历史原件及回执。
