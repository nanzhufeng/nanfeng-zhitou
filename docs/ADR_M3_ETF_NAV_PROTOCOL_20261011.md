# M3 ETF NAV 来源映射与历史协议

2026-10-11；MC03/04/09/12/13/14/16。ROOT授权唯一writer01a12a6d最小工程闭环，完整MASTER仍Active。

## 问题与决定

原Ledger已有ETF估值，但broker_nav_comparison的来源映射只接受Stock，导致完整所选现金/ETF范围的NAV永久Unknown。原公开Runtime修改前真实red已捕获；在生产变化前由原Backup/RevealRecovery保存真实v2 ETF Unknown与3条原JSON/SHA，不手造历史DTO或篡改旧包。

新ETF使用original-confirmed-broker-account-nav-etf-v3；Stock继续original-confirmed-broker-account-nav-mode-v2。PositionLink只增加可选conid：旧字段None不序列化，保持原JSON/input hash及幂等语义；ETF必须明确绑定来源Conid与本人登记上市线/币种/有效时点。STK、symbol和QueryID不自动认定ETF或完整性。仍限原parser合法STK/SUMMARY/Long/单位乘数，不扩FundUnit、Short或其它资产。

估值沿原Ledger/PositionProjection、资产与净资产查询、原报价/严格FX/债务政策；只比较数字，不新增Schema/账本/模型或校准。原账户关系继续由已确认Trade/Cash映射核，不由NAV复选框自证。matched仅指本人明确所选范围数字，不认证全账户或完整Query；complete_numeric_schema_verified仍false。

## 冻结、读取与权限

None/v1/v2按原语义读取/审核，不因新ETF能力重算或升级旧Unknown。新ETF同命令冷读复用保存回执；旧幂等分支不改。实际旧v2认证包经原RecoveryPrepare/Confirm/Open冷读，3条JSON/SHA/金额/状态精确一致；不是旧可写主库升级或旧真实v1实物恢复。

真实恢复red分别为BROKER_MONTH_SOURCE_UNAVAILABLE与BROKER_READONLY_WORKSPACE。修正仅限Runtime已经完成本人key/access授权且finance_workspace为本人认证恢复库时的BrokerNavReceipt读取，Storage仅此只读路径使用原broker_month_read_identity；普通读取仍核live来源，比较及全部写入仍保持原门禁。无网络调用、无恢复写许可或所有操作绕过。

未知协议在实际冷读和消费者拒绝；旧v2 ETF界面明确旧策略未覆盖ETF，原Unknown原样保留。原功能审阅条目同步，无新常驻导航。恢复GUI的NAV发现/列表并未新增，不将已知回执Native读通称为恢复GUI完整可用。

## 验证与回滚

分层收据与失败记录见[专项交接](M3_ETF_NAV_CURRENT_HANDOFF_01a12a6d.md)、[状态摘要](PROJECT_STATUS.md)。只撤本次NAV协议/可选Conid与限定恢复读、前台验证/提示及专项驱动增量；保留原1748WIP、原金融事实、历史JSON/SHA和认证备份。不修改旧安装包或凭据，不通过降级历史数据回滚。
