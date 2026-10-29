# M3 普通负 Dividend 更正接续（2026-10-09）

唯一业务owner `01a11f6d-8581-7f50-ac1c-766828c0456c`，ROOT只读，前f52已completed/idle。本次独立flat诊断及ROOT核验后正式移交；完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17、完整M3后M4不变，不self-fork/消息ROOT/改安全配置。本轮最后实测项目gate **HANDOFF/70.23%/thread effective345810/2turns**，无审批或安全变化，父TTL经官方状态和只读完整SHA自动刷新。停止新测试、构建和业务扩展，等待ROOT独立核验接续。

## 本次目标与当前实施

普通负 `Dividends` 只能通过原权益、原canonical paid receipt和原来源映射的人审更正链；通用 `broker_economic_events.rs` 的 `BROKER_DIVIDEND_ENTITLEMENT_REVIEW_REQUIRED` 保留。领域提案为 `ADR_M3_NEGATIVE_DIVIDEND_CORRECTION_01a11f6d.md`，不是完整实现或验收结论。

生产WIP仅Storage：

- `dividend_cash_receipts::Choice` 新增默认兼容、可空的 `paid_receipt`（原Saved/Receipt），从原已确认来源绑定只读返回，不凭金额或日期造回执。
- 原 `CashMode` 增加显式 `CorrectionOfPaidReceipt { receipt_token }`；继续使用原 `broker_dividend_prepare/cancel/finish/receipt` 公共链。无需新账本/迁移/Native动作名，尚未验证实际Native分发或UI。
- 新 `broker_dividend_corrections.rs` 由原bridge协调：严格原owner/account/currency/listing、原应用权益和除权/gross/tax、canonical paid receipt、原正付款来源account/Conid/symbol/new source Raw/Hash/parser/stable ID、原付款净额及累计负调整上限；只支持单净现金原付款，税款多腿不猜净付款。本人明确确认才在原现金Journal事务中追加负现金与来源绑定；原付款、原权益、原回执均不覆盖，不推断权益或税率改变。
- 更正记录使用原SOURCE及新证据版本 `v3-paid-receipt-correction`，负现金root为完整token前32hex，完整64hex token仍为回执证据；原静态source-bound返回分类/现金记录验证沿新证据分派，不放开任意负现金/Dividend。
- finish复核调用prepare后立即恢复原preview/pending（包含原expires），再进入事务；不会因复核或事务失败留下续期的新pending。**失败注入/原到期时刻后的实际合同尚未跑**。另一个静态待核点：finish下界当前引用原paid receipt recorded_ms，而非本次prepared时刻；不称完整时钟生命周期已验证。

## 实际证据与失败

隔离合成合同复用原正付款8.75 USD、2股/成本201、现金807.75；未造真实Raw或触碰真实库。

1. 首次启动门禁fresh提交余量低于6.5GiB，未编译/运行，不算业务red。后fresh实测8,839,823,360B、qemu0，C26,966,347,776B/D318,821,527,552B；未调整分页/停止无关进程。随后首次实际red `m3-dividend-correction-01a11f6d-storage-red.json`：0pass/1fail，缺canonical paid receipt显式读取，非编译或环境失败。
2. 新模式现金/取消/确认幂等/旧回执、原现金历史合同曾1pass（`storage-green3.json`，97.38s/min5,871,685,632B），原8MiB合同线程、不全局加栈。此前green/green2编译失败保留：Box Preview需解引用、原DecimalValue无is_negative/PartialOrd；现用既有is_positive与零相等，不改Decimal算法。**green3是早期输入，后来finish许可修复与完整收益测试又变，不能当当前完整绿。**
3. 为补完整金融结果，将负分支移至原已冻结正付款收益之后：保留原net Dividend8.75/fee−1/total7.75，再要求更正后net Dividend0/fee−1/total−1及旧冻结结果精确。新增测试必须走原portfolio_return_sources/prepare/freeze/declared_cash/contribution，不能仅现金799称完成。
4. `storage-returns` 是测试Draft/Choice字段编译失败，未冒业务red；按实际公开类型修正。`storage-returns2/3` 实际0pass/1fail：原计算external_total为None，期望Some(0)；issues为空并不使总额已知，**根因未核实**。当前现金799/2cash records、原正cash和原receipt/更正receipt/重复confirm断言在收益失败之前执行了，但整体用例仍失败。
5. `storage-returns4` 尝试对更正后的原合成100 USD行情重新明确确认，原 `market_intake::confirm_snapshot` 返回 **Domain(Invalid)**。这是未证实的行情上下文假设，未更改生产行情规则、未弱化Unknown或金融断言。当前用例停在该失败点，未跑到收益冻结/贡献/冷读完整结论。停止叠加猜测；下一先保存/检查真实Sources及query/market/projection证据到service，定位None和Domain(Invalid)首个语义分叉，再做最小修复。

所有Native门槛6.5GiB/stop3.5GiB、固定Dtarget/jobs1、300秒监测；实际运行均未触stop。私有日志只在service，不stdout Raw/DTO。本轮**未跑相邻矩阵、Native新行为、UI/types、ARM或任何APK/AVD**；未修改UI/功能审阅，不能宣称用户入口可更正。原f52元数据/版本UI绿与旧d073包保留，不拿旧包冒新源码。

## 下一同一完整主要结果

先在当前失败上收敛原收益owner的Sources/closing valuation/query，以及重新确认为何Domain(Invalid)；不得在未知来源下猜价格、权益或收益。补原preview TTL失败回滚（不续期）、不同identity/原receipt缺失/Conid不符/重复跨Raw/超额/只读拒写，保持原历史。随后原Native与原月档Dividend UI显式选原权益+原paid receipt、预览取消/确认幂等/未知原token读核；同步原功能审阅低频条目、不新增nav。完成一个实际用户更正结果才收口，不扩M4。

AVD仍closed，全部1660项初始WIP、旧包、keys、真实资料与原17owner保护；无reset/stash/commit/push/release或DB/config/memory/security改动。新代码只有隔离合成临时库写入。实际clock expiry/crossRaw全面/legacy-v2恢复/最新ARM/综合当前QA包和手机17owner仍属于完整M3待验；正式用户交付必须核发行签名身份，DebugQA不冒formal。所有connected*AndroidTest及OPPO Debug部署/卸载/清数据禁止。

证据入口：`.runtime/android-identity-qa/m3-dividend-correction-01a11f6d-closure.json`、同前缀阶段收据、独立诊断 `.runtime/codex-fork-budget/01a11f6d-8581-7f50-ac1c-766828c0456c-diagnostic-final-green.json`。旧动态大正文保持，不删除/重编码；此前f52紧凑入口记录元数据主要结果，不代表本次更正已完成。
