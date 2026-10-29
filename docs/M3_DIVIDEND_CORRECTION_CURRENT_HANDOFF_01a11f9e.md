# M3 已付款负股息更正接续（2026-10-09）

终态预算以 `m3-dividend-01a11f9e-budget-terminal.json` 为准：**HANDOFF/72.52%/thread effective384022/2turns**，无审批/安全变化，下段70.09%为过程。当前无测试/构建/AVD在运行；业务权尚未移交，完整M3/MASTER未完成。

唯一业务owner `01a11f9e-5af1-7772-b8ad-f34fa463fb55`，ROOT只读，前f6d已completed/idle；ROOT独立核flat诊断及官方终态后正式移权。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17、完整M3后M4不变。本轮最后实测项目门禁 **HANDOFF/70.09%/thread effective362432/2turns**；父TTL由官方状态和只读完整SHA自动刷新，无审批/安全变更。当前测试全部结束；停止新业务/测试/构建，不self-fork或消息ROOT，等待ROOT独立核验接续。尚未转交业务权。

## 已确认的首分叉与修复

1. 在原失败用例增加环境变量限定的测试诊断，实际原Sources、opening/closing、query、行情、prepare/declared/contribution及旧冻结对照只写service。来源档和金融DTO不stdout，所有测试仅自身合成临时库。
2. `sources`保留实际Domain(Invalid)。原观测DTO/ID完整一致，现金更正后的两端估值已经known；第二次确认的reason实际148字节，违反原Core `market_intake::text` 的128字节上限，其余Invalid条件均排除。不是行情价格或记录时间变化。曾提出记录时间覆盖假设，后真实观测比较证伪并撤回。无需第二次确认：删去该多余夹具操作，原100 USD合成报价、行情规则/价格选择/Unknown规则均未改。
3. 移除夹具阻断后，原return sources/prepare已得到external0及money P&L−1；首业务red进入declared Dividend读取。Storage正数限制与Core通用声明正数限制各自拒绝合法已付款负调整。
4. 新 `PaidDividendCorrectionProof` 只由原Storage根据**精确冻结的source-bound v3 correction**构造；包含原canonical paid receipt、当前现金root/token、账户/币种和原净额。共享同一构造函数供declared及additive使用，不另造账本/收益公式。默认Dividend/Interest仍拒任意负值；新增Core入口严格匹配证明、金额符号、原净额与累计上限、拒重复/错引用/错账户/币种/自引用。原净额来自原净付款已验证的gross−tax；原writer只允许单净付款，税款多腿仍拒。
5. declared仅有更正时使用 `frozen-declared-paid-dividend-correction-v2`；证券贡献仅有更正时使用 `frozen-security-cash-additive-v3-paid-dividend-correction`。原正Dividend v1/PIL v2、冻结snapshot及历史前缀不改。PIL不替代Dividend。通用 `BROKER_DIVIDEND_ENTITLEMENT_REVIEW_REQUIRED` 未改。

生产新增/修改：`crates/core/src/contribution_attribution.rs`、`security_attribution.rs`；`crates/storage/src/portfolio_returns/scoped.rs`、`scoped/additive.rs`。原f6d `broker_dividend_corrections.rs`/bridge/Choice/模式WIP保留，本轮未改其TTL或writer。测试为原broker_month_dividend公开合同和原Core contribution_attribution合同，原8MiB线程沿用、不全局加栈。

## 当前实际验证

权威 `.runtime/android-identity-qa/m3-dividend-01a11f9e-closure.json`：

- `signed-attribution` 1pass，131.93s，min7,020,232,704B；原公开来源→权益/paid receipt→preview/cancel→confirm幂等→return sources/prepare/freeze/declared/contribution→旧冻结→真实Ledger drop/reopen。原正股息8.75/fee−1/total7.75，负更正后Dividend0/fee−1/total−1，现金799、原正现金/receipt/correction receipt/历史和冷读全部通过。
- `adjacent` 同原公开合同5pass，6.02s，min9,336,168,448B，覆盖旧正付款/关联/legacy保护及本新负分支。两收据声明13输入SHA与当前精确、期间稳定；声明清单不是完整依赖图。
- Core `core-proof2` 12pass，2.01s，默认任意负Dividend/Interest拒绝及证明匹配/上限矩阵。随后Storage/test及security attribution继续变化，**不能称整个Core旧声明清单当前零差**；闭包逐项列差异，declared算法文件本身仍精确。新additive入口尚无独立伪造证明Core矩阵；当前真实Storage公共链已消费它，仍须最小受改Core回归。
- 实际旧冻结贡献全对象对照差异0：`service/m3-dividend-01a11f9e-signed-attribution-history-diagnostic.json`。不是只金额相同，也未排除fingerprint/版本字段。
- 失败保留：sources DomainInvalid；fixture后declared失败；signed-declared后Core正数约束失败；core-proof首次测试局部闭包借用声明编译失败（改为普通局部函数）；signed-proof/history到additive负值限制 `attribution_cash_source_invalid`。不能把早期现金绿或这些中间输入称当前完整绿。

所有Native启动前fresh GlobalMemoryStatusEx.availPageFile≥6.5GiB、stop3.5GiB、固定Dtarget/jobs1/300秒，未触停止门槛；没有增加分页或停止无关进程。Raw/DTO/详细日志仅service。旧失败证据、原test-before-trace源件和旧包均保留；无业务真实库、密钥、配置、安全或记忆修改，无reset/stash/commit/push/release。

## 下一仍是同一完整M3

先核本页闭包/当前源码，补实际Storage身份/缺原receipt/Conid/currency/账户/超额/重复crossRaw/readonly/未知sameToken先read矩阵。f6d finish恢复原pending/expires目前仍只有静态修复，失败注入/原expiry后的实钟合同未验；finish下界仍原paid.recorded_ms，未绑定本次prepared时刻，必须按真实lease合同修而非冒已验证。

再沿原Native actions分发、原月档Dividend UI本人选原权益与原paid receipt、preview/cancel/明确confirm/未知读核，同步原功能审阅低频条目，不新nav。原Core新proof消费者最小独立回归、crossRaw全面历史、legacy-v2恢复、当前ARM及必要综合包/手机17owner仍属完整M3，不能提前M4。

AVD始终closed，未Node/UI/types/ARM/APK或设备动作；d073只旧PDF QA，当前源件都未入APK。不注synthetic金融Raw到手机；缺真实来源只跳来源层，继续隔离软件行为。设备仍须fresh≥13,420,441,600B及原包17owner全基线，原RAM4096/heap576/Duserdata/noSnapshots同cert保数据覆盖。全部connected*AndroidTest及OPPO Debug部署/卸载/清数据禁止；DebugQA不冒正式用户交付，正式包必须核真实发行签名身份。

治理Skill旧辅助路径 `~/.codex/nanzhufeng-app-governance/` 未找到，未声称其缺失正文已应用；本轮按实际项目AGENTS/完整MASTER/ADR及现有证据排错、行为测试、纵向增量与工作流Skill执行，未据此修改全局规则。

前入口：`M3_DIVIDEND_CORRECTION_CURRENT_HANDOFF_01a11f6d.md`、`M3_STANDARD_SOURCE_CURRENT_HANDOFF_01a11f52.md`；均保留历史。完整M3及MASTER未完成。
