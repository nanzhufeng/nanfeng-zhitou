# G09 实际现金原件比较：基本存储检查点

唯一串行后继 `01a1013f-371f-77c3-bca7-551e61e1126e` 已创建。派发前动态主线 `gpt-6.1-sol / medium`，显式双参数创建后真实ID回读 `targetVerified=true`，主动wait确认 `active / inProgress / error=null`，已启动入口核验。前任已在57.67%停止全部产品操作，仅文档收口，不存在并行编码。后继从内部恶意恢复及可信边界继续，不复跑当前已绿；完整 G01–G24 保持。

2026-10-03；唯一串行编码者 `01a10122-d21c-7193-9045-6527009e4233`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动/阶段动态双方 `gpt-6.1-sol / medium`、exit0/targetVerified=true。MC-00/05/09/10/12/13；[存储 ADR](ADR_G09_ACTUAL_SETTLEMENT_SOURCE_STORAGE_20261003.md)。G09/完整 G01–G24 未完成，**本检查点不是新增来源完整存储验收**。

## 当前行为与证据

新增 `crates/storage/src/fund_settlement_source.rs`，复用共享账户原件/订单审计及既有 `fund_settlements::receipts_prefix`。本人精确基金账户/配置、现金账户/币种、原件ID/SHA/定位映射理由绑定一个已发布实际现金事件；金额来自既有结算和 Journal，cash_current 从冻结发布前缀的 Journal heads 重放，UI 不提供事实金额或布尔。真实结算 rowid 与订单四前缀/Journal/别名前缀全部保存。不可变新来源表按明确确认安装，不写现金/结算，不改 schema5。确认当前完整重算，同毫秒晚发布 stale；幂等完整同内容回读旧收据。冻结和当前独立，现金后来修订当前 Unknown；ById 完整精确、30分页、旧配置原件、同Keys恢复重开 readonly 已验。

| 本轮层 | 实际结果与 `.runtime/` 日志 |
|---|---|
| 公开有效 red | `g09-settlement-source-storage-public-red-fixed.log`：E0432缺新模块/E0599缺公开入口，实际 exit101；首版 red另有夹具字段错误，不能冒纯产品 red |
| 首 green | `g09-settlement-source-storage-first-green-cny.log`：1/1、0ignored、0.45s、exit0。夹具先前未显式 CNY造成币种门禁失败，只修夹具不弱化产品规则 |
| 最终公开存储 | `g09-settlement-source-storage-final.log`：**6/6、0fail、0ignored、27.34s、exit0**。实际98 vs 独立原件97.75差0.25，fee未知None；明确确认/幂等/重开无新现金结算；同毫秒订单/现金/配置stale；真实Journal owner冲正后current Unknown/frozen保真；错误身份/原件/SHA/现金/basis和UI现金bool拒绝；时间序列text/null；34条30+4分页/旧配置原件/完整ById/同Keys readonly恢复重开 |
| 分次新增 | `g09-settlement-source-storage-split.log` 首1/1、0.51s；最终6/6包含此用例。实际40+58两条独立Journal现金，第二发布后第一当前仍40，第二精确58；不推未到账余额，不冒整个订单98。最终夹具使用明确实际现金内容的新独立原件，最后6/6绑定该版本 |
| 本轮受影响相邻 | `g09-settlement-source-storage-pending-adjacent.log`：旧申购34历史/同Keys恢复1/1、0ignored、4.98s；`g09-settlement-source-storage-merge-current-adjacent.log`：旧合并恢复/跨基金2/2、0ignored、1.26s，实际exit0。identity_funds审计追加新来源，无新表保留空追加字节。不是新增来源合并完成 |

一次新库字段编译错误、扩展良性恢复open参数错误、外部恶意恢复测试访问private catalog/RecoveryCode类型错误均有日志，不算行为red。外部恶意测试草稿已从公开测试文件移除，**未运行任何恶意恢复语义测试**；下一应写内部恢复模块，不扩大公开 API。泛用人工ReverseCash按原门禁拒绝基金结算；新修订合同改用公开Journal owner append持久化合成冲正，未新增产品UI修订入口。同业务毫秒不同排序域被旧规则拒绝的夹具已改不同业务时刻；同发布毫秒覆盖仍保留。

Rust全部固定 `D:/CodexBuildCache/nanfeng-zhitou-target` 经scripts/cargo.ps1，jobs1/RUST_MIN_STACK8388608/testthreads1/taskArgs真数组/实际LASTEXITCODE/finally恢复，未并发构建。启动C/D60.5/430.9GB可用；目标App进程0。未新App构建、guest或本人金融GUI，旧Release不绑定本轮新存储。workflow audit `hard_errors=[]`。17核心/34旧UI/24旧storageNative启动verify零差；本轮明确改 storage/lib、identity_funds和pending测试路由，旧manifest不再冒当前新增层，另存新evidence manifest。

## 下一唯一纵向与可信边界

1. **内部恶意恢复公开red优先**：真实private `financial_migrations()` catalog和同Keys合成包，比较/七前缀/真实Journal别名/同毫秒替换均先证明包认证成功，再拒绝金融语义且目标sentinel保持。允许重算SHA/id/比较以避免只测坏哈希。必要修复须回到真实事实与唯一所有权。
2. 当前 publication capsule独立存边界/指纹，与body比较；严格早于审阅的真实事实有floor且现金所需order/confirm/alias强绑定。它是本地证据，不是外部签名可信锚。**同毫秒同时替换body与capsule成另一完整自洽事实的威胁尚未验且不可被普通SHA宣称解决**，先在ADR说明准确边界、用攻击测试核实，不假定已经闭合。
3. 新增来源完整merge/不完整分配、跨基金与相同毫秒后分配、来源历史配置列表仍待实现/验证；新来源基本6绿不得冒这些已绿。继续认证Native真实DTO、恢复ById readonly允许列表，然后正常FundPanel父UI/dirty锁定/失联精确完整同内容/功能审阅。勿复跑当前6/旧绿，只有新改动相关回归才重验。
4. 已确认未到账的独立金额来源仍缺，不能确认值减实际或申请额代替；真实许可/抄录OCR准确率、本人金融GUI、旧真实发行receipt/签名发布须具体授权。只剩外部阻塞时按总审计完整G01–G24其他授权项继续，不能永停G09。

阶段57.67%停止全部产品操作，仅文档和唯一串行接续。25protected/四正式根330metadata本轮最后零差；启动WIP1044/deleted0（与派发摘要1116不同，现场优先），当前WIP1046/deleted0，全保留。旧三入口968787/140707/144869bytes另baseline并要求全suffix保真。唯一编码链、显式checkout/UI workdir、手工apply_patch，禁subagent/worktree/reset/clean/缓存复制；G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式金融数据/本人GUI/设备和所有环境connectedAndroidTest门禁不变。
