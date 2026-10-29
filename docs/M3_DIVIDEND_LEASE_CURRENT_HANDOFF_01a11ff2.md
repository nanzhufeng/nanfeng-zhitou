# M3 Dividend 更正 lease 与混合收入接续

终态权威 `m3-dividend-01a11ff2-budget-ui-terminal.json`：HANDOFF/70.3%/thread effective345836/3turns，无审批/安全变化；下方69.13%与更旧预算均为过程。当前没有测试/构建/AVD运行。实际red、未验生产UI修改和资源失败保留；不再开启新业务扩张，不自行fork或消息ROOT，唯一owner保留，完整目标未完成。

## Node资源回升后的实际UI red与未验最小修改

以下最新过程覆盖下方“生产行为未改/组件合同未跑”的早期静态阶段。ROOT独立资源读数达到Node门槛后，本人fresh再次测得5,917,474,816B，原Node2048/串行/Hidden跑准备的2个组件合同，**0pass/2fail**，3.13秒/min5,473,456,128B，未触stop；首个实际业务red明确为缺失显式原canonical paid receipt选择。`m3-dividend-01a11ff2-ui-correction-red.json`和service同名前缀日志保留。

随后仅原组件最小接入：`BrokerMonthDividendSource.tsx` UI模式新增paid_receipt_correction（wire仍原CashMode对象），原权益明确cash_booked且所选原paid receipt合法/单净现金才准备；选择默认空，不依金额/日期自动匹配。原净额可负仅限该模式且精确匹配负来源；tax/gross沿原权益，原现金root来自本人所选paid receipt。返回preview关联token和整个原receipt必须精确匹配，不让原付款时间/金额/evidence/scope被本次确认替换；correction accept全原association精确，旧正分支仍保留原recorded_ms语义。来源epoch/取消与Unknown同token读核沿原路径。`DividendReceiptPanel.tsx`只加可空paid_receipt/兼容cash_roots类型。`featureReviewCatalog.ts`同步原低频条目，明确本轮组件未绿/租约与收益新版本消费待验；没有新导航。实际Native资金写入/lease/收益公式未改。

又增加原组件拒绝伪造的公开合同：原preview的paid token/recorded_ms/root/draft，最终receipt token/原付款时间/root/draft任一变化都不能accept，Unknown原token读核仍不得提交第二次。这2项在red之后新增，**尚未执行**。前2项原red收据绑定的源码已变，不当当前绿；`m3-dividend-01a11ff2-ui-closure.json`列出SHA和3项已变旧red输入，清单非完整依赖图。

`correction-green` fresh门禁再次失败，编译/测试未启动，无green log/receipt；独立测量5,863,809,024B后仅条件检查未启动，最新read5,088,452,608B仍低Node5,905,580,032B。不是测试内存/超时失败，禁止因同一资源不足盲重跑或降门槛。UI代码已写入但 **修改后4合同/旧正付款回归/types均未验证**。资源恢复且预算允许时同一结果继续 `correction-green`→`all-dividend`→`typecheck`；runner每次fresh、stop3.5GiB、60s、Node2048、CREATE_NO_WINDOW，详细日志只service。Native6.5GiB/AVD12.5GiB仍不满足，不启动。

本阶段最近gate WARN/69.13%/thread effective336581/3turns，无审批/安全变化；原资源3.46GB及WARN64.48%只属之前过程。保持唯一owner，完整M3/MASTER仍未完成；Native lease缺口、混合PIL成功v3标识及新收益版本前端严格证明读取全部待验，不能用此次UI red冒完整业务绿。

## 前期静态准备（历史）

最新终态预算 `m3-dividend-01a11ff2-budget-static-final.json`：**WARN/64.48%/thread effective298363/2turns**，父官方状态及只读完整SHA自动刷新，无审批/安全变化。下方59.07%是资源检查时的过程。静态接入合同收口；当前保留同一唯一owner、没有测试/构建/AVD运行，不因资源不足重复fork。资源恢复后必须先fresh核门槛再执行待跑合同，不称本轮修复/验证完成。

2026-10-09；唯一业务 owner `01a11ff2-329c-7ad1-bdc0-b93a2caf7f22` 已由 ROOT 正式移交。ROOT只读，前01a11f9e官方completed/idle。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17保持，M3未完成不得提前M4。不self-fork、派发writer或消息ROOT。

## 本轮可验证事实

- SELF实际模型/强度/权限gpt-6.1-sol/medium/never/danger-full-access与ROOT完全一致；独立扁平诊断 `01a11ff2-329c-7ad1-bdc0-b93a2caf7f22-diagnostic-final-green.json` 通过，四继承计数精确匹配，官方父/前owner终态有效。该诊断当时不移权，之后ROOT已正式移权。
- 只读原AGENTS/MASTER16.1–16.3、Bible IBKR边界、ADR和f9e/f6d/f52紧凑交接，使用实际工作流/行为测试/纵向增量Skill。保留所有WIP，不重发第二行情确认；原失败是148字节理由超过128，非行情时间或价格变化。
- 原公开Storage合同新增 `negative_dividend_correction_original_preview_lease_survives_failed_finish`，复用原真实隔离Ledger与8MiB合同边界。准备时刻now+64，必须拒绝now+63确认；仅隔离临时库对source binding插入注入事务失败，要求现金/原receipt不变、失败后不延长expires；再验证取消和Ledger重开没有未确认lease。原黄金用例保持完整断言，wrapper只分配是否运行新lease检查。
- 原Core `security_pnl_contract.rs` 新增公开 `paid_dividend_correction_with_pil_preserves_both_income_kinds_and_rejects_forged_proof`。同一期原正Dividend8.75、更正−8.75和PIL100；独立字面期望CNY dividend0、PIL700、price8400、fee−49、tax−21、fx10000、total19030，必须保持v3协议；默认负Dividend仍拒，伪造现金ID/账户/币种/token/自引用/原净额/重复proof都拒且无金额输出。**尚未编译或执行，不称red/green。**
- 本轮没有生产行为修改，没有UI/Native/ARM/APK/AVD动作。只新增2处待执行测试；其SHA已变化，旧f9e signed/adjacent收据包含原Storage测试源，不能再称所有旧声明输入当前零差。旧完整冻结/旧失败证据未覆盖。

### 资源受限后的同链静态接入结果

又在原 `BrokerMonthDividendSource.interaction.mjs` 新增2项待执行公开组件合同：明确选择原paid receipt→preview/cancel→独立confirm，以及Unknown→来源切换→只读原source/原token。未运行Node、未改生产UI；测试替身不冒真实Native产出。这是后续准备red的行为合同，不是已实现入口。当前改动范围为3处测试源，原Native/Storage/Core/前端生产源保持。

真实wire形状已由原类型定位：

- `dividend_cash_receipts::Choice.paid_receipt` 是可空 `Saved { token, receipt }`，原 `Receipt` 保存 `request/application_id/cash_root/cash_roots/entitlement_fingerprint/dividend_income_confirmed/recorded_ms/evidence`；选原回执不能改其recorded_ms、scope或原权益金额。
- 本人明确选择UI模式的候选wire仍沿 `broker_dividend_prepare {source,draft}`，`draft.cash_mode = {correction_of_paid_receipt:{receipt_token:<原64hex canonical token>}}`；draft.cash_root必须为该原receipt.cash_root，不是新更正现金root。新负来源稳定ID/Raw/Hash/parser与mapping仍为实际更正来源；税前/税款沿原权益，本次net才是负更正值。
- Preview仍为 `{token,draft,provenance,association:{token:<原paid token>,receipt:<原完整paid receipt>,prefix},expires_ms,cash_legs}`；最终更正Receipt的association是原paid receipt，不能沿首次付款分支把其recorded_ms改为确认时刻。更正自己的recorded时间属于新现金/来源binding。
- `ledger::Request` 已有Box Draft的BrokerDividendPrepare/Confirm/Cancel/Receipt；`ledger.rs`原分发调用现有prepare/finish/read，mobile_identity将上述操作带source走原来源核验，confirm还要求明确confirmed。没有因为声明兼容就称实际Runtime更正通过；仍须原公开Native合同及完整输出消费。
- 实际mobile_identity现对Receipt也要求source等于当前broker_month_view.source；若真正改变了来源授权scope，旧source读核会拒绝，UI必须诚实保留Unknown，不换成新source或新token重发。组件替身在来源切换后返回旧合法回执，只证明前端应保留原请求，不证明Native当前一定允许历史scope读取；须在真实Runtime合同验证同身份可读的原source/已归档Raw与已改变授权scope分别处理，不能据mock放宽Source门禁。
- 当前前端 `DividendEntitlementView` Choice缺paid_receipt类型，`CashMode`只有existing/first；`ready`要求row/net非负、权益未paid。新组件合同要求UI `paid_receipt_correction` 模式及默认空的 `月档分红原付款回执`，明确选择后才生成上方wire。保持PIL分离、仅净付款来源及原Unknown同token先read；epoch不能让新Raw/晚回包覆盖旧pending，未明确原scope时禁止确认。

追加静态检查只定位真实接口和准备合同，不改已验证旧行为，不把mock回执称Native真产出。不继续启动资源已拦截的测试；ROOT可在资源恢复后同一owner继续，不为资源不足重复fork。

## 资源门禁（阻本轮实际验证）

`.runtime/android-identity-qa/m3-dividend-01a11ff2-run.py lease-red` 在Native启动前fresh commit检查失败；编译/测试/私有trace均未开始，不算业务red。独立实测：

- `m3-dividend-01a11ff2-memory-preflight.json`：availPageFile 4,798,005,248B，低于Native6,979,321,856B及Node5,905,580,032B。
- `m3-dividend-01a11ff2-memory-preflight-final.json`：3,463,041,024B，低于停止3,758,096,384B；停止启动测试/构建，未重试Native，没有扩大分页、堆或杀用户进程。
- 候选node/cargo/rustc/qemu聚合计数110、private5,484,367,872B，仅聚合读取，不认定其属于本任务，不停止任何进程。AVD保持closed。
- 最新原项目gate自动刷新父官方状态/只读完整SHA后 **OK/59.07%/2turns/thread effective269702**；资源不足独立于预算门禁，无审批/安全变化。没有假称HANDOFF或任务完成。

## 下一条安全执行顺序

1. fresh实际GlobalMemoryStatusEx确认Native≥6,979,321,856B，固定D:/CodexBuildCache/nanfeng-zhitou-target/jobs1；Node/UI≥5,905,580,032B，停止3,758,096,384B。没有资源变化时不重复运行已拦截的阶段。不得降低门槛或扩分页/堆；AVD仍需13,420,441,600B和原17owner完整基线。
2. `.runtime/android-identity-qa/m3-dividend-01a11ff2-run.py lease-red`，应在公开确认now早于本预览prepare的断言得到真正业务red，再最小修复原 `finish_broker_dividend_correction` 下界。原expires=prepare+300000是服务器生成不接受用户替换；可绑定明确prepared或严格由原lease推导，不使用原paid receipt时间冒本预览时间。随后lease-green证明失败不延期与事务回滚，adjacent跑原整个Storage Dividend合同。
3. `core-additive-red` 明确指向 **nanfeng-core / security_pnl_contract / 新混合公开用例**，不会误跑Storage。当前生产security_attribution成功PIL分支无条件重置v2；真正red后只修协议保留，core-additive-green及core-adjacent。runner记录实际命令/声明源SHA（清单非完整依赖图）、私有日志、fresh及min commit，CREATE_NO_WINDOW，阶段结果不可覆盖。
4. 原Native Dividend actions继续同模式，不新导航或另造账本。原UI `BrokerMonthDividendSource`只接受非负值、未paid权益与existing/first模式；要显式选择已paid的原权益和canonical paid receipt，再preview/cancel/confirm/Unknown同token先read，来源/epoch/晚回包隔离沿原链。
5. 原前端 `dividendCashRead.ts`仅declared-v1、`contributionRead.ts`仅additive-v1/v2、`generalFactorsRead.ts`仅v1，尚不能消费合法新版本。不能只放开版本白名单；基于实际当前Native/Storage完整DTO严格校验冻结ID/期间/币种、原回执与负调整证明，拒任意负Dividend/Interest与伪造proof。Core当前PaidDividendCorrectionProof不是Serialize DTO；是否必要公开证明字段须沿原Storage生成与旧serde默认兼容，不靠前端造证明/账务计算。
6. 前述真实Native→UI一个完整结果先闭合，再必要wrong identity/account/currency/Conid/超额/crossRaw重复/readonly/missing paid receipt/actual SystemTime expiry/legacy-v2/PDF selector UID/FD/lease综合M3。资源不足不注synthetic金融Raw到手机，不拿旧d073包冒当前代码；用户交付必须原发行签名实际验签，DebugQA不冒正式包。永久禁connected*AndroidTest和OPPO Debug部署/卸载/清数据。

前权威结果仍为 `M3_DIVIDEND_CORRECTION_CURRENT_HANDOFF_01a11f9e.md`；f9e Storage signed1/adjacent5、旧Core12是历史实际证据，不是本轮新用例已绿。完整M3和MASTER均未完成。
