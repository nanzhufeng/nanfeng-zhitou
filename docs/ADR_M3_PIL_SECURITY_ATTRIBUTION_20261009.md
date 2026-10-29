# PIL 证券收益来源归因

对应 MC-00/12/13/16/18、原 Bible 收益归因和历史快照合同。完整 M3 后 M4 不变。

原账本已有人工确认的正、负 PIL 现金事实及 Raw、解析版本、证券映射。账户与组合收益已包含这些现金；旧 additive 适配器仅接受发行人股息结算证明，无法解释 PIL 的证券来源。

唯一金融所有者仍是 Core/Storage Ledger。以冻结收益中原不可变 RecordedEvent 为入口，核验原 Raw ID/hash/解析行、owner/account/金额/币种/时点及当时明确证券映射；独立解释有符号 PIL，并逐笔返回证券来源与原币、报告币金额。不推断发行人权益或税务，不按当前持仓分摊，不产生新的交易、现金或权益。缺证据和范围错误保持 Unknown。

证券 PIL 金额是已入账收益的解释，不再次增加账户或组合盈亏，也不冒充证券完整收益率；报告币转换沿冻结账户 closing FX。未锚定的普通现金不自动分配。

新增字段可选且空值不序列化；不含 PIL 的旧结果保留旧形和版本。含 PIL 的归因使用明确新版本，旧冻结、Raw 与账本不重写；只读恢复仍读取旧版本的完整证据。

影响原收益冻结/贡献 SDK、Native 读取及 FrozenContribution。原 broker economic 人工映射复用，不加导航或常驻按钮，功能审阅同步边界。最低证据为独立正12.5/负-2.25净10.25的原公开入口、精确证券和来源、缺错映射/账户拒绝、旧 Raw 修订与冷读/只读保真、原组件/Unknown/旧协议回归；设备和正式发行另验。

2026-10-09 失败形补证：复用已验 Native 完整输入，经公开 Core `security_attribution::calculate` 实际产出 source_issue、total_mismatch 两个失败报告。含 PIL 仍为 v2，八项未证明金额清空，原 cash/trades/冻结范围不改；有效输入恢复后结果与原 Native 报告精确相等。真实失败报告经原 contributionRead/FrozenContribution 全对象消费，归因区域保持 Unknown，错误补入金额被原严格读取器拒绝。此为隔离 Core 失败输入与模拟桥消费，不宣称真实 Native/App 输入损坏或设备验收。本次无需改生产版本分支或 UI 金融算法；收据 `m3-pil-core-failure-01a11e64-native-input.json`、`m3-pil-core-failure-consumer-01a11e64.json`，完整 DTO 仅 runtime service。
