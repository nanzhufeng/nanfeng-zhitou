# M3 Flex 成交来源预览边界

当前增量沿总控MC-14.6/M3；broker_flex_normalize是纯核心来源解释，不引入第二账本、标准对象持久化owner或金额计算引擎。

- 先用原月报外层校验完整账户、月份、结构、Raw SHA，才解释Trade属性。当前仅XML1.0、STK、EXECUTION及明确YYYYMMDD;HHmmss/YYYYMMDD日期配置；未知资产、汇总、混合未支持明细或缺字段拒绝整个预览，不静默丢行。
- 金额使用原DecimalValue，不接受浮点或科学记数法，保留券商原数量/佣金符号、佣金原币及时间原文；不默认UTC、不转换币种、不计算现金。时区确认仍必需。
- 稳定成交来源ID固定为SHA-256(ibkr-source-trade-v1 + NUL + 外部账户 + NUL + Trade ID)，不含Raw Hash/行号/属性顺序/请求时间。它只是来源身份；原Ledger账户、证券、上市线、重复/冲突判定与本人确认仍归原Import/Ledger，不能把该ID冒成交确认回执。
- 纯核心层不写原件、解析缓存或金融事实。complete_numeric_schema_verified始终false；其余七类标准对象及完整月档/PDF仍待实现。当前原Import/Ledger接线的范围与验证见下方更新。
- 业务red为合法公开预览API返回UnsupportedSchema导致成功与稳定ID用例失败；随后API参数编译失败独立保留，不冒业务red。精确数值、符号/币种、时间、稳定ID、未知类别及原件不变的合同与原外层邻接回归分层验。

字段语义参考IBKR官方[Trades Flex字段](https://www.ibkrguides.com/reportingreference/reportguide/tradesfq.htm)及[Open Positions](https://www.ibkrguides.com/reportingreference/reportguide/open%20positionsfq.htm)。这些公开字段说明不证明真实Query配置、真实凭据或服务请求成功；真实XML日期配置必须与本限定轮廓匹配，其他配置须增加显式适配，不能猜时间。

工程QA包90d62d为本增量之前的运输/设置源码绑定包，新增来源预览未包含；不得据此冒最新Parser、手机或正式交付。

## 原文件候选链更新（2026-10-08；owner01a117dc）

新增TradeTimePolicy必须明确UTC分钟偏移、交收日当地HH:mm:ss和佣金符号；不填默认UTC/午夜，不转换佣金币种。跨币佣金、正佣金返佣与所选口径不合、日期或资产不支持即拒绝准备。源数量、佣金符号及时间原文保留；只有原Ledger所需的方向数量与费用口径投影，不计算金融金额。

原Ledger.broker_month_archive_trades从原owner的RawMetadata/Raw bytes读取；实际archive_download的格式是flex_xml，消费者沿用它，不改旧metadata或Raw。原financial_source_files保存可重放解释，绑定raw_id/account/month/parserVersion并重核完整hash和原bytes。读取再次重放时间、费用与原Document，不允许传入伪造的映射数值；其来源行是XML成交记录序号，稳定ID仍独立于Raw/格式/序号。

原FilePrepare/FileConfirm/FileCancel及原ImportCommit继续唯一拥有账户/证券/上市线映射、重复/冲突与本人确认；没有新增账本或金额引擎。内部既有Import批次类型虽有历史SyntheticTradeTemplate命名，输入来源标记固定为真实Flex parser版本并追溯原XML，不把合成CSV当券商原件。初次归档解释不写成交；财务写入仍需原确认路径。不同Raw hash同月保持v2/v3，金额改版不能替换已确认成交；不同外部成交ID的同值记录保留NearDuplicate和本人ImportDistinct审阅。

Android已增加broker_month_trade_archive facade：本次身份授权、confirmed及月度opaque source stamp须匹配原Ledger来源；锁定/恢复源变化拒绝旧来源。UI仅在原Token低频单月折叠展示已通过外层的flex_xml解释表单，字段空白起步、勾选后准备候选，成功才由本人点击进入原FileFlow；StrictMode与scope卸载迟到回复保持隔离。功能审阅同步，不新增常驻导航。

证据：合法公开原Ledger合同初始因XML按CSV解析失败（编译已通过）；大身份目标后续编译触提交余量门禁，立即终止，不冒绿。缩小到独立integration target，复用原身份/keys共享夹具且保留断言：确认/取消/精确cash/Raw绑定/来源追溯/同月v2重复Skip/v3冲突拒绝/合法同值Distinct及原Ledger重开全部通过。tsc、Token5及Month4含StrictMode/scope隔离通过，最终ARM64 CheckOnly通过。此前新的Native Finance source-bound候选动作尚未实际运行合同；现已按下方更新实核。所有工程证据均不是手机、真实IBKR或全8对象验证。未新包、安装、AVD或正式交付。

## Native来源边界与现金来源扩展（2026-10-08；owner01a1181d）

Native Finance来源约束已通过真实Runtime公开请求：未确认不建候选文件；拒绝后旧source stamp失效；正确当前stamp只能从原Raw生成同一候选；重复准备幂等且不入账；只读恢复源拒绝候选写入，返回原库及cold重开继续读同一文件。身份服务与OS凭据仅使用合成夹具，原Runtime/IdentityCache/Ledger/恢复方法均为当前生产源码。共享 `mobile_broker_source_assertions.rs` 保留全部断言；开发专用 `mobile-broker-source-contract` 仅foundation-probe feature启用，非cfg(test)编译，不递归编译Windows大单测。该bin沿既有主程序单独MANIFEST:NO使用Tauri资源，不改变library test的Common Controls清单。实际运行27.04秒/min3929296896B/noStop；640源库存绑定，但首次该收据遗漏build.rs/windows-common-controls.manifest，不冒完整构建依赖证据。后续库存已补这些路径，本次ARM收据纳入它们。

新增纯Core `broker_flex_cash` 来源预览，按[官方现金交易字段](https://www.ibkrguides.com/reportingreference/reportguide/cash%20transactionsfq.htm)保留账户、币种、Date/Time、Amount、Type和原描述。CashFlow/Dividend/Fee/Interest是来源分类，不计算现金或写金融事实。当前明确类型字符串轮廓，未知类型/缺字段/无效数值与日期/错账户/冲突外部身份整包拒绝；不把部分结果冒完整月报。交易日期仅明确YYYYMMDD;HHmmss，原时间文本保留、仍须后续本人确认时区；不默认UTC。分红证券字段必需，税项保留原CashFlow类型，绝不自行关联分红或填税额0。正负金额和跨币原值保持，不按名字猜付款方向，不转币种。

优先实际存在的transactionID，再用tradeID；没有两者时按明确来源内容指纹＋同值occurrence形成候选身份。同值多笔完整保留，格式/Decimal尾零变化不改变身份；缺外部ID不能据此冒独立逐笔真实识别或自动去重许可。Raw原件不改，parser版本独立于来源身份方案，complete_numeric_schema_verified仍false。

有效公开合同red是编译后缺标准化行为；随后两项合同绿覆盖四类来源、精度/跨币、合法同值多笔、格式改版、未知/缺/非法/冲突拒绝。最终ARM64CheckOnly绿，不等于手机UI、OS或实际IBKR。Position/CorporateAction/NAVSnapshot、完整8对象Schema/parsed缓存版本重建、现金来源沿原Import/Ledger人工映射确认及完整月档/PDF/首次对账/Active保旧切换仍待实现，原正式财务所有权不变。
