# M3 SD 原本人应用与明确多腿审阅：限定工程链通过

2026-10-11；ROOT正式移交唯一writer01a12930，本阶段收口后停止业务源码/构建/测试，idle待ROOT安排；不自建线程/消息ROOT。完整MASTER MC00–18、11模块、G01–24、M0–M5及MC17保持；完整M3前不跳M4。当前轻量摘要见 [PROJECT_STATUS](PROJECT_STATUS.md)。

## 已成立的用户结果

按 [SD分组ADR](ADR_M3_STOCK_DIVIDEND_GROUP_REVIEW_20261011.md)，原月档Parsed CorporateAction → 原CorporateSourcePrepare重建当前Raw/parser/hash → 本人逐项审阅、确认来源归档 → 原CorporateApplication原完整历史与条款提案 → 本人独立应用确认 → 原ActionRecord/提案/授权及回执。接通SD来源类型、本人原应用能力和事件选择，不是只加UI标签。未增加第二金融模型、表或迁移，仍Schema69；旧单来源Review可选字段省略序列化，保留原canonical格式。

IBKR官方页面本轮核实SD=Stock Dividend，Quantity仅相关数量、Transaction ID为交易标识，不能据此猜比率或独立发行人事件。链接及更新日期见ADR。总单位比率由本人结合独立条款证据提供，例如3/2，不是“新增单位比率”。原领域拒绝零碎股政策保持：2股11/10为2.2股，明确fractional_share_policy_unsupported且不写账；不冒称本轮解决零碎股处置。

独立2股、单价100、费用1，总成本201：单来源SD及两来源腿SD按3/2形成原3股提案/已应用记录；总成本201，现金799.25及原成交/现金事件精确不变。数量与成本断言针对原应用提案和正式记录，本轮未新增独立完整组合持仓/NAV重放矩阵。

## 多腿、重复与修订边界

多腿必须明确稳定发行人事件标识group_id、完整source_leg_ids和人工条款证据；Native核当前完整相关腿、唯一排序、原账户/Conid/证券/币种/STK/类型/原时间一致，一组只生成一个原Event。遗漏、多余、重复、乱序、外来腿及跨Conid/时间/类型/币种拒绝；跨账户在原解析边界拒绝，原账本不变。原quantity不参与猜比率。

换anchor stable_id可生成另一来源预览/归档，但原应用ALREADY_APPLIED拒再次应用；同Raw换group_id触发原归档冲突；换Raw并重新解析/审阅且换group_id仍被原已应用记录核验拒绝。旧Frozen/应用回执冷读和备份恢复保持精确。归档不是应用；结果未知只读原ID/token，禁再次确认，原前台合同保证两轮丢失回包仅各确认一次。

原已应用核验按同listing/effective_ms保守拒绝再次应用，不能区分同刻两个真实独立发行人事件；本轮不称完整分组/修订支持。相关同日但不同时间/类型的混合来源也不自动合并，需后续明确领域协议。合法独立事件是待补能力，拒绝明确可见，不静默吞掉。

## 当前最终证据

权威轻量收据 `.runtime/android-identity-qa/m3-sd-01a12930-closure.json`。

- Native最终 `.runtime/android-identity-qa/m3-sd-01a12930-final3-native.json` / service下同名log：exit0、complete/sourceStable、**20.53秒**；原Runtime、原加密Ledger、真实操作/DTO，无GUI/实际手机App IPC。
- 最终合同EXE SHA **7f040a4a56a2432af1c2533d5766a92ace595dda27a10e31faad57087a5a7ff8**；真实DTO SHA **1d1fe0a07bfde7a88303b9a9ad7590edaeae4b0a56c965b5c23147ce83d34962**。closure重新逐项核源码哈希、EXE及DTO全匹配；列出的绑定不是宣称完整依赖图。
- 当前前台 `.runtime/android-identity-qa/m3-sd-01a12930-final3-frontend.log`：**20/20、0 skip，9.2772381秒**；真实Native DTO消费者9项（FS/RS/单SD/组SD及owner/hash/ratio/group腿/group标识篡改拒绝）与原月档、归档、应用相邻。Node --test-concurrency=1且每个子进程2048MiB，最终无端口冲突。
- 当前TS `.runtime/android-identity-qa/m3-sd-01a12930-final2-ts.log` exit0；此后仅Native驱动和收据/文档变化，无TS产品源码变化，未为文案重建Native。
- Native每轮重测GlobalMemoryStatusEx、3次启动采样均≥6.5GiB，jobs1/offline/固定D缓存，stop3.5GiB/600秒；最终初始commit11904360448字节、最低8972324864字节，没有触及停止门禁。临时Rust stack8388608只在子进程环境，不修改全局。AVD未启动。

模型与权限ROOT/self guard均sol/medium/never、DB sandbox disabled等价当前turn_context danger-full-access；本轮实际turn `01a12933-944c-7153-bc09-b8fcbd18f79e`，原JS/forkAdapter官方父终态+真实UTC+全流归档SHA刷新600秒证明，不是审批。阶段预算只按有效账和当前上下文，不用原始累计Token停工。

## 红灯与执行偏差如实保留

red为Native SD TYPE_UNSUPPORTED；single为本人入口排除SD；single2为原领域零碎股政策。随后原领域源码核实fractional_share_policy_unsupported，修正独立整股样例、保留负例并在用户错误中显示原issue，不改原金融政策。whole单SD绿及DTO前台6/6。

group-red为原Review不接受group字段；group绿后ROOT要求追加换锚点/标识及异常腿集合。final误期待换锚点在prepare即归档冲突；final2其实锚点完整应用拒绝已过，但错误期待同Raw换group_id能先归档，实际原prepare已归档冲突。核原token绑定raw_id/stable_id/account/listing后修正驱动预期，final3全绿，未改产品权限或弱化“不能再次应用”断言。

首轮组合前台虽20绿但默认子进程并发导致Vite端口告警；最终串行20绿无告警，早轮不当最终收据。TS首命令误用项目根node_modules，MODULE_NOT_FOUND；改真实desktop cwd后exit0。这些不是产品编译或权限故障。一次功能审阅全文JSON摘取因超过输出上限失败，随后只取对应条目并更新，未覆盖其它条目。

## 未放行与下一步

SO/其它公司行为、零碎股处置、相关非零现金、多类型/多时点腿与同刻独立事件、完整持仓成本/基金及额外资产NAV/全账户覆盖/真实IBKR与Provider/异常已认证恢复包负例仍未完成；沿NAV和持仓交接保留完整M3余项。正常手机App/ARM、连续性及完整视觉、正式发行身份验签、长期试用没有本轮证据。开发合同EXE/foundation-probe不是交付软件。

ROOT下一从剩余M3选一个主要结果，优先原已支持SO等本人应用或真正不同事件/修订语义；不得循环FS/RS/SD已绿边角，不跳M4。缺真实材料暂跳不询问；资源门禁不是审批阻塞。

开始1717WIP全保，新增PROJECT_STATUS/ADR/本交接合计1720项。原用户资料/密钥/Raw/Frozen不动，所有失败证据保留；无reset/stash/clean/commit/push/release、设备或connected测试、安全设置、黑窗/editor/browser操作。回滚仅撤ADR所列本轮SD及可选分组增量；摘要原快照 `.runtime/android-identity-qa/m3-sd-01a12930-doc-snapshot/PROJECT_STATUS.md`。不要把当前HEAD默认作稳定回滚点。

收口原门禁 OK48.41% / 有效256899 / 2轮；workflow前后HARD_ERRORS none，AGENTS软长度警告保留。当前21个源绑定全部回核匹配，EXE/DTO匹配；运行合同/cargo/rustc/AVD残留0。源码/构建/测试此后停止，idle待ROOT，不自行推进下一阶段。
