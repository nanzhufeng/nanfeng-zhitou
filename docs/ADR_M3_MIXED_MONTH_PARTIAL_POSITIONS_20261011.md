# M3 混合月档：版本化持仓部分来源审阅

2026-10-11；MC-03/05/06/14/15/M3。ROOT派发01a12b2a仅实现混合持仓月档审阅，不新增基金XML类别、资产算法或账务。Import拥有来源解析，Ledger拥有账务，原Position/NAV比较链只读核对。

## 已证断点与决策

旧StandardMonth v1将严格持仓解析错误整体传播。真实公共Runtime的本人来源重建遇到一行结构合法但类别不支持的合成持仓，返回BROKER_MONTH_STANDARD_SCHEMA:Position(UnsupportedSchema)，所有其余独立来源无法审阅；红灯见m3-mixed-month-red-01a12b2a.log。这是旧严格合同，新行为采用显式新版，不将旧拒绝重新解释为旧实现已支持部分解析。

新StandardMonth为ibkr-flex-standard-source-v2-partial-positions，管线持仓子profile为ibkr-flex-position-review-v3-partial。原preview_positions及ibkr-flex-position-source-v2-optional-cost保持严格；新版仅对符合现有SUMMARY通用字段合同的非STK持仓保留独立unsupported_positions。原账户、Conid、币种、报告日期、方向/数量符号、乘数、价格及金额/成本字段继续校验；合法类别标识只作为来源字符串，不推定其金融含义。其它不支持轮廓或缺必需字段仍拒绝，不吞掉unknown错误。

所有OpenPosition行共同计数，原2MiB Raw上限与10000行上限保持；跨类别仍使用原稳定身份维度统一去重，不能按类别拆开规避。XML层级、重复属性、外国账户、重复身份、非法金额/符号仍拒绝。SYNOTHER是纯合成未知标识，不是已获证IBKR基金类别。

已支持股票/现金/交易/来源NAV等可独立审阅；未知持仓不产生证券映射或账务，不拿数量乘价格建立新估值。覆盖读取合并两类来源计数与行展示，未知行数量/成本为Unknown；不允许通过现有映射控件转换它。NAV原完整资产链增加unsupported_source_positions缺口，保持Unknown；冷审计同时要求Unknown及该缺口，不能靠修改回执状态或删缺口忽略原不支持持仓；整月complete_numeric_schema_verified与覆盖source_scope_complete继续false。

## 历史、界面与回滚

原Raw/哈希、owner与broker_month_parsed复合版本键保持；重建必须本人授权，不改变旧解析或已确认账务。新字段缺省为空且空时不序列化：旧v1来源可按原类型冷解码/序列化，原Native来源哈希实物测试一致。旧None/v1/v2/v3 NAV回执协议、冻结值及冷读取代码不重写；本轮不泛化为全部旧库已复验。

正常设置月档及资产来源组件展示中文类别、行数和语义缺口，保留已支持八类来源；来源字段低频折叠，原NAV缺口中文解释、功能审阅同步原条目。原5底部/11模块、公开自选与私密资产边界、橙白及图表入口保持，无新常驻按键。

回滚可撤新审阅profile并回原严格解析入口，必须保留新版已存解析与原Raw；不得删除新列出的缺口或重写旧回执来制造完整性。不迁移/清理用户库、不清凭据。完整M3、真实Query/FundUnit对应、Android正常IPC/两屏/8owner、正式Release和发行签名另行验收。
