# G10 证券收益冻结与分红到账关联：存储纵向收据

2026-09-30；MC-04/12/13，同 checkout 保留 WIP。新增 `dividend_cash_receipts` 与本人 Ledger 确认接口，复用现金 source binding；新 FinancialPrefix 增加可选 binding rowid/cash seq，旧 None 不补当前证明。详细语义见 ADR_G10_DIVIDEND_CASH_RECEIPT_20260930.md。

`security_return_prefix_tests` **4/4**（`.runtime/g10-security_return_prefix_tests-resume.log`）：

- 清仓：本人正常开户20000 USD，买100×100+费用10，卖100×120−费用2−税1，冻结收益1987；证券已实现1987/未实现0，期初买前零仓与期末零仓成本都有来源，重开冻结和贡献字节保持。
- 新开仓：期初买前零仓；期末100股、成本10010、报价120，冻结收益/证券未实现1990。行情经正常本人本地来源归档；后来追加回溯成交只改变当前前缀，不改变旧冻结和贡献，重开保持。
- 拆股：底层正常公司行为存储API在同本人加密库确认2:1，再卖40×60−费税3；160股/成本8008/已实现395，报价60，期初零仓对应未实现1592，合计1987。缺 PostCorporateActions 确认报价时汇总不完整，补同目标/输入快照后可冻结；后来应用冲销及回溯成交后旧冻结/贡献重开保持。公司行为应用/报价快照通过受管理库正常领域API，不是正常前台页面验收。
- 分红：100股×1权益100，未关联的现有正现金100不让汇总认证；本人精确 DividendIncome 回执关联后总值22090、收益2090，证券子账本仍1990，未重复加权益。未确认不写，完全相同回执幂等重试，冲突及外来身份拒绝；后来现金冲销使新汇总不完整，旧冻结及贡献保持，关库重开原字节不变。本合同走本人 Ledger 确认接口，Tauri/正常页面仍未接。

相邻本人冻结合同 **1/1**（`.runtime/g10-identity_scoped_returns_user_boundary_freeze_and_recovery-resume.log`）；既有证券前缀合同 **4/4**（`.runtime/g10-prefix-dividend-resume.log`）。storage check --tests 在初版分红源码通过（`.runtime/g10-dividend-check.log`），最终源码普通 native check 见 `.runtime/g10-dividend-native-check.log`。

根提示的拆股红灯确因夹具 flat_at_ms 等于期初 business_ms，核心要求严格小于；改为104，期初仍105且首买110，未移到买后或放松核心门禁。`has_action` 对已知未来应用也走完整 ActionReport 的时点语义未修，仍需独立复核，不凭这次样例宣称无问题。

未完成：旧完整收益冻结（不只 Cursor）的原字节/audit兼容专项；报价 wrong basis/错目标/冲突拒绝专项；分红回执拒绝净额/币种/付款时点错配、跨权益复用及已冲销新绑定专项；分红到账本人正常页面两阶段审阅、功能审阅、debug及隔离原生；完整报告币/可加总与价格归因。无新 EXE，普通 Release PID129372仍响应且未覆盖，真实资料/凭据/设备/发布未触。G10 与 G01–G24 均未放行。
