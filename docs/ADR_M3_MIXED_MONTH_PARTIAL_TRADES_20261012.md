# M3 混合月档：版本化交易部分来源审阅

2026-10-12；MC-03/05/06/14/15/M3。ROOT派发01a12b5f，仅扩混合交易来源审阅。Import拥有解析；Ledger及金额/FX/股票投影保持原负责人和算法。完整MASTER/11模块/G01–24/M0–M5/MC17继续Active。

原公共Runtime真实red：合法合成未知EXECUTION交易使本人月档重建返回Trade(UnsupportedSchema)，其余八类来源全部不可审阅，见m3-mixed-trade-red-01a12b5f.log。不是静态推测。

新增StandardMonth `ibkr-flex-standard-source-v3-partial-trades`，交易子profile `ibkr-flex-source-trades-v2-partial-review`；原preview_trades/project_trades与source-trades-v1严格拒绝非STK。新profile先统一账户、EXECUTION轮廓、类别标识、稳定交易身份、日期/币种/数字/方向符号及XML属性校验，再分离受支持trades和unsupported_trades。所有原始交易共用计数、10000行与原2MiB Raw约束，跨类别身份重复仍拒绝，不先跳过未知行。

UnsupportedTrade只保留稳定身份、账户、类别、Conid/符号/币种、未转换原时点及原属性字符串。原quantity/price等仅通过既有结构校验，不作为股票/基金份额、单位、成本或估值；未知轮廓缺必需字段仍拒绝，不猜FND/MF/XML类别，不吞任意Error。SYNOTHER只是合成未知标识。

Native覆盖报告保留partial并说明未核交易行数；NAV追加unsupported_source_trades且Unknown，冷审计要求状态与缺口一致。UI在正常月档低频来源内显示类别/行数/金融语义缺口，原字段默认折叠、每页20行；Raw切换卸载，原功能审阅条目同步，不新增常驻导航或金融写按钮。

新字段default+skip-empty，parsed复合版本键不改，不覆盖旧解析。Core已用原Native v1及上一混合持仓v2来源实物验证解码/序列化与原hash精确；不是完整旧库或所有NAV协议已复验。旧Raw、备份材料和None/v1/v2/v3 NAV协议不重写。

当前仅Core9/9、UI13/13、TS通过；Native正向编译触资源停止线，尚无新Runtime/cold DTO，不能放行本纵向增量。UI新交易使用明确UI-only fixture；旧Native DTO只验证原持仓相邻。生产路径与冷审计约束仍需正常公开Runtime正向验证。回滚仅撤新profile及新UI/gap增量，保留所有原WIP和已存版本，不清库/凭据、改金融算法或删除缺口来造完整性。
