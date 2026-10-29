# FundUnit与混合资产月档：有限预检交接

2026-10-11；ROOT01a08ba0只读，本writer01a12ad9按新回合接主要M3增量。开始1762WIP全保；未改生产源码、未测试/编译/设备、无新任务。完整MASTER/M3保持Active。短状态归PROJECT_STATUS；前App监控修复/Win32 87仍归M3_APP_MONITOR_CAUSE_CURRENT_HANDOFF_01a12ad9.md，不能拿本预检覆盖。

## 本回合已核事实

- 原fullguard与实际新turn_context ROOT/self均gpt-6.1-sol/medium/never/fullaccess。原JS开始OK/context56.59%；有限来源/领域核对后WARN/context60.75%/effective455535，原计数/阈值/权限未改。
- core/securities.rs:50已有FundUnit，但这不证明IBKR基金来源或基金账务链具备证券映射语义。
- storage/fund_portfolio.rs已有独立基金订单/确认、份额投影、官方/估算NAV解析及value_at_cutoff；Row保存confirmed_shares/value/nav/issues，financial_summary拥有资产总额。不能再造基金账本或估值算法。
- core/broker_flex_positions.rs:45只接受assetCategory=STK；side可解析Long/Short，quantity符号受校验，但supported comparison仍只STK/Long/乘数1及Stock/Etf。不能把STK重命名FundUnit，Short解析也不证明本地短仓账务支持。
- storage/broker_nav_comparison.rs:108只要报告范围有独立基金组，就明确source_fund_group_mapping_unverified；114行证券映射只Stock/Etf。已有基金本地估值不等于基金组已与IBKR NAV建立可靠对应。
- core/broker_flex_statement.rs:33直接传播positions preview错误；一个不支持资产类别可使整份StandardMonth预览失败。这是已定位合同边界，尚未通过本轮公开行为red确认成产品Bug。

已读完整MASTER的相关MC06、MC14基金/资产/IBKR要求、MC15/G01–24及M3优先顺序片段。第一版公募/QDII、份额/NAV时点、估算与正式确认分离保持。官方[Open Positions Flex字段页](https://www.ibkrguides.com/reportingreference/reportguide/open%20positionsfq.htm)说明Asset Class/Conid/Report Date/Mark Price，但本轮未获可核实基金XML类别字面值及字段语义材料，不称FUND/MF已支持或完整Query认证。

## 下一主能力入口

不建议机械扩FundUnit enum。新owner先确认基金来源类别/字段及既有基金组的稳定来源对应；可安全闭合时沿原基金份额/NAV/strictFX/资产总额和明确协议版本接正常月档，旧None/v1/v2/v3不变。

若基金来源仍无法工程闭合，建议选 **混合资产月档的诚实部分来源审阅**：已支持股票/现金/交易可审阅，未知资产明确列缺口，保原Raw/hash/parser版本及整月partial；先核现有部分解析合同，以原公共Runtime red验证整个预览是否被拒绝，再最小贯通Native实物DTO/正常月档/功能审阅。不能静默跳行、漏限额/重复身份检查、将未知资产记账或把NAV/覆盖置完整。本阶段只是定位与候选，未建接口、ADR、Schema或实现，下一owner仍须依据当前源码判断主行为。

## 收口边界

ROOT原指令：WARN只闭合正在进行的最小范围，不在不足上下文中扩新scope。本回合闭合有限可行性核对，尚未选定有red的安全生产增量；不把预检称开发完成。无手写positive DTO、provider请求、真实资料/密钥、ARM/x86/Native重编、AVD、connected测试、发布或全局记忆/配置改动。

状态快照m3-fund-viability-01a12ad9-project-status-before.md；新小交接1项之外原WIP保留。ROOT接新上下文继续主能力；本writer停止新源码/测试/构建和目标运行，不自行建任务或发消息。
