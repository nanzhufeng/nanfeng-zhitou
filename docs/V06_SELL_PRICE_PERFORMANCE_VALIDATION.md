# V06 卖后程序价格与基准表现验证

范围f84c935、ADR092，见[V06_SELL_PRICE_PERFORMANCE_SCOPE.md](V06_SELL_PRICE_PERFORMANCE_SCOPE.md)。Core research/sell_price使用原certified_math有界有理数；storage原sell_followup.price子模块读取原规范卖出和原market_intake精确快照，身份/目录归属复用market_quote共享加载门禁。没有新行情owner、金融事件或Schema，仍M38。

## 工程证据

QA `.runtime/validation/sell-price-performance/`。core-red.log在独立价格黄金用例得到未实现预期失败。core.log首次编译误用DecimalValue比较运算，改用原Rat.sign而不扩展Decimal公开行为。endpoint-red.log独立复现资产期末≤原sale仍被允许；核心补严格晚于成交门禁，core-endpoint-final/core-complete最终5项通过：15→16.5=1/10，100→105=1/20，算术差1/20与相对财富比1/21分别独立常数；异步/跨币比较不可用；身份/版本/目标/知识截止/质量/零负缺值/统一时效拒绝；合法大gap下卖出前/相同时点资产期末拒绝；Decimal最大值触发显式容量Unavailable且基准仍精确1/20。没有浮点近似或假0。原market_intake11项同时通过。

storage-red.log为新测试helper漏模块导入导致编译失败，补导入后storage-behavior-red.log走完六条报价/日历归档及三快照确认，在身份观察未实现处预期失败。storage-complete.log最终卖后综合/原生命周期迁移2通过，覆盖新价格报告冻结、实际端点/候选due约束、伪造计算预览拒绝、修订不可移除已冻结来源、旧报告原字节、规范成交后来撤回/冲正仍真实标记、重开与含新报告的只读备份恢复。旧迁移合同不扩大为本轮新迁移。quote-owner.log身份报价/归属/恢复1通过，共享加载门禁未削弱旧路径。

native-final.log身份23项默认栈通过，含只读临时观察、原报告→补充复盘→类型决定深来源及新价格快照来源冻结、恢复只读观察。未增加栈或绕过审计。TS、frontend.log通过；固定EXE build.log构建26.61秒，551source d9dbfcf07fbcb0b86f2e850d7a863fa4c7c87813d12bf931b5bf8d5ac68c0727，EXE9f1d709229d0a6005695eff58afbbe08c98a79a09fd3a2e83fa0d2605c1fb3d2。context_gate仍缺全局审计脚本，失败日志保留。

## 语义和兼容

报价effective≤报价target≤本端共同截止，实际资产期末严格晚于原sale；报价自己的knowledge与confirmed≤本次knowledge≤当前时点。三份max_age与统一max_gap一致，实际/目标到共同端点的差距分别冻结。严格共同端点同步且同币才提供算术差（百分点）及相对价格财富比（百分比）；否则仍显示原币各自变化，比较不可用。原始未复权价格不等于含分红/公司行为/费用/税/FX总回报，也不是实际损失或自动判错依据。

临时观察是只读推导，无确认事实写入。到期本人报告可选择同一PriceSelection冻结完整三快照、规范成交与程序结果；终点须等于候选due，仍由原到期和本人确认门禁控制。ReportDraft/ReportSources.price为None省略，旧报告原JSON与来源审计保持；带来源报告修订不能无痕移除该来源。旧报告原评述不被计算结果覆盖。

## Windows实际路径

ui.cjs/result.json最终8组通过。复用M38三精确报价和原6输入，规范卖价15USD→期末16.5，程序显示精确1/10与10%；基准100→105显示精确1/20与5%。实际基准起点早于sale1000ms，目标gap与实际gap均[0,1000,0]，严格同期算术差/财富比不可用。策略编辑清除旧结果，不一致策略及缺快照明确拒绝，无假0；原未到期v4计划仍0到期报告。重启结果原字节一致。

原7账户、完整成交、基金/研究/估值/AI/观察/同步、6复盘/3决定/3收益、全部会议及卖后计划/撤销/报告/候选、三精确报价逐对象不变。实际路径纯只读推导，未新增行情、金融事件或报告。旧M37恢复ef3c673882b56abeb384e72d27e40c91缺三报价保持不可用；既有M38恢复cff4bb5b68162c367f4c3c0242462415只读计算同一Observation原字节，全部旧源一致。因无新增实际事实，本轮复用已验证备份恢复，不重复创建相同副本；新含价格报告的备份恢复由隔离存储完整合同验证。已返回M38主库，17365/9349自有进程清理。

price-observation/policy-error/price-observation-recovery三图已审阅，53Bible原字节一致。551source d9dbfcf07fbcb0b86f2e850d7a863fa4c7c87813d12bf931b5bf8d5ac68c0727、EXE 9f1d709229d0a6005695eff58afbbe08c98a79a09fd3a2e83fa0d2605c1fb3d2、commit/clean/handoff由final-binding.json绑定。


后继仍必须连续实现分红/再投/拆并股/公司行为与跨币FX总回报、归因、全执行覆盖、研究分支及性能/长期审计容量门禁。总控与MC06未完成；未写真实数据、未调用真实API或Android，未推送发布。
