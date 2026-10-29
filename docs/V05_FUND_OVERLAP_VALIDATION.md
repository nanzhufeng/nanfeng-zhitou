# V05 基金披露与直接持仓重叠验证

2026-09-03。MC-05/12/13、ADR-038。本次完成本地、第一层、历史披露重叠的最小 repository 闭环。只使用合成 SQLCipher 临时库、合成证券身份和本地独立进程；没有网络、真实平台/账户/数据、GUI、自动校准或 AI 结论，Bible 和总控正文未修改。

> 2026-09-14 后续已将历史一层基线扩展为有限深度递归显式穿透；当前边界、循环/超深保护及 v4 缓存证据见 [递归显式穿透验证](V05_FUND_RECURSIVE_LOOKTHROUGH_VALIDATION_20260914.md)。本页保留初始 repository 合同的历史范围和测试数字。

## 唯一入口与计算范围

| 入口/消费者 | 唯一所有者 | 当前验证 |
|---|---|---|
| 基金成分披露与直接持仓声明 | core/fund_overlap 的 FundHoldingDisclosure / DirectHoldingSnapshot | 来源、日期、身份、份额/权重、覆盖与质量 |
| 事实保存/读取/重试 | storage/fund_overlap::{save_disclosure,save_direct,load_disclosure,load_direct} | append-only、幂等、SQLCipher 和篡改拒绝 |
| 历史只读分析/缓存 | core::analyze + storage::{refresh,load} | 日期选择、交集、指纹与重放 |
| 审计/备份/恢复 | events::audit_cash_store + VerifiedCashBackup | v32/v33、恢复码、完整事实/报告一致与恢复前拒绝 |
| 生命周期故障 | 同一生产写事务的同步 checkpoint 与独立 probe | 事实/缓存提交前回滚、提交后读回及已有缓存更新回滚 |
| 文件/平台/GUI/持仓账本 | 本轮没有新增此类入口 | 不把分析声明当成交或持仓入账；不涉及真实路径 |

FundHoldingDisclosure 绑定 catalog、基金 Instrument、报告截止 as_of_ms、公开披露 published_ms、采集 evidence.recorded_ms、来源行和证据摘要。DirectHoldingSnapshot 绑定 owner/account/catalog、明确持仓截止日期及来源；每一直接持仓至少有正份额或正篮子权重。身份须存在于同一本地证券目录，基金自身须为 FundUnit/ETF。只比较完全相同的 Instrument ID；同名证券、ticker、发行人、ADR/A-H 不自动合并。2026-09-14 起，基金/ETF 成分只有显式给出子基金目录和身份、每层同截止日且完整确认时才可沿该映射有限深度递归；不满足即受限，绝不递归猜测。

基金 nav_weight 是基金净资产的 0–1 比例；直接持仓 basket_weight 是本次声明篮子的 0–1 比例，shares 是该 Instrument 的份额。两侧权重的分母不同，不相加、不归一化。完整且所有权重已知的非空篮子必须精确合计 1；部分或未知覆盖不补造剩余成分。没有投资人基金配置比例/统一价格，因而不提供个人总资产暴露、跨基金总权重或投资建议。

## 日期、状态与输出

请求必须明确 direct_snapshot_id、有序且不重复的基金 ID 列表与 known_at_ms。仅选择在该时点已采集、且报告截止不晚于直接持仓截止的披露；公开/采集日期不替代报告截止。选择请求基金最近的共同报告截止，保留可用披露的最早/最晚日期范围。

- 没有共同日期或缺少任何基金披露：Unknown，不返回混期的计算交集。
- 共同披露期早于直接持仓日、成分不全、估算或权重未知：Limited，逐项标明原因。
- 直接输入未知/同范围同日冲突：Unknown，停止交集计算。
- 某基金同日披露冲突：Unknown，保留来源事实并跳过该基金，不任意挑一个来源；其他无冲突基金仍保留带日期的结果。
- Comparable：只表示给定同日、完整、已确认的历史输入可比较，不代表实时、正式平台已核验或基金中心整体完成。

每基金单独输出 disclosure_ids、截止日期、覆盖/质量、已披露已知权重、已匹配已知权重及证券 ID、基金权重、直接份额/篮子权重。未知权重保留 None；已知权重合计不是完整重叠率。独立黄金样例为基金 40% 的证券 A + 60% 的证券 B，直接持有 A 和另一个同名 ADR：交集仅 A、基金已知重叠权重 0.4，直接 A 为 10 份、篮子权重 0.5。

## 存储、指纹和恢复

Schema 32 的 fund_overlap_facts 统一保存两种不可变分析事实；ID 与来源行范围去重，完整等价重试不重复写。UPDATE/DELETE/REPLACE 由 SQL 触发器拒绝。读取验证 JSON 哈希、规范字节、ID/kind/catalog/scope/日期/来源索引及本地身份引用。修正另存事实，无自动覆盖/替代语义。

Schema 33 的 fund_overlap_cache 只保存可重建报告。request_key、请求原字节、报告哈希、规范编码和重新计算结果全部核对。指纹包含算法版本、完整请求、同 catalog 的全部披露/直接声明逐项摘要和完整身份目录；采用保守失效，即使新证据的数值相同或身份目录只增加无关标的，也要重算，不能用“结果看起来一样”复用旧报告。

refresh 在同一个 IMMEDIATE 事务内验证、读取、计算并写一个缓存；load 在一个只读事务内完成一致性重放。测试证实刷新只有一个缓存写入、读取不产生事实写入。没有调用订单、持仓、现金、校准或 AI 接口。

audit v32 纳入披露和直接持仓声明，v33 再纳入重算校验后的报告。VerifiedCashBackup 在创建恢复目标前拒绝陈旧缓存、重新计算哈希的伪造报告和索引篡改事实。陈旧/伪造报告经显式 refresh 可重建；损坏原始事实不会靠重算补造，应使用可信备份/来源重新恢复。已有历史 SQL 1–31 未修改。

## 本轮实际验证

| 验证 | 结果 |
|---|---|
| 红灯 | 首个“不同披露期不可产生精确重叠”合同因 core 模块不存在编译失败，落地后通过 |
| core/fund_overlap_contract | 6 项通过：独立黄金例、同名/ADR 不混同、不同期、缺披露、未知/部分/估算、冲突、时间截点、顺序/来源指纹与非法值 |
| storage/fund_overlap_contract | 5 项通过：加密文件、不可变/幂等、未登记身份拒绝、零金融事实写入、stale、规范字节/索引/版本/重新计算哈希后的篡改拒绝 |
| cash_recovery_contract 新增部分 | 5 项通过：v32 事实、v33 报告完整恢复；陈旧/伪造缓存/篡改事实在新目标前拒绝。此前 v29/v30/v31 及其他恢复合同同样保留 |
| fund_overlap_process_contract | 1 项通过：披露 211/212、直接声明 213/214、缓存 215/216 分别验证提交前强制退出回滚和提交后新进程读回；已有缓存 UPDATE 回滚及重试不重复追加亦覆盖 |
| core/storage 默认特性完整回归 | **196 项通过、0 失败、0 ignored**；其中新增 17 项已包含在总数内。未启用 platform-credential-tests，受该特性门禁的测试不计入本次 |
| 编译/静态检查 | cargo check --offline -p nanfeng-storage、两 crate 的测试/probe 编译、Clippy all-targets -D warnings 与 cargo fmt --all --check 均通过 |
| 文档与边界 | Git diff --check、文档引用/声明定向断言、历史 SQL/Bible/总控未改检查；完整产品构建/设备/发布未验证 |

完整回归后 Clippy 提示测试中的单元素克隆可改用 std::slice::from_ref；只改该测试表达式，core 的 6 项合同再次通过，Clippy 与 fmt 重验通过。最终串行全量回归没有 SQLCipher VirtualLock 告警。

## 复跑与产物

项目唯一 target 缓存，离线执行；PowerShell 用数组保留参数分隔符：

```powershell
$env:RUST_TEST_THREADS = '1'
& ./scripts/cargo.ps1 @('test', '--offline', '-p', 'nanfeng-core', '-p', 'nanfeng-storage')
& ./scripts/cargo.ps1 @('clippy', '--offline', '-p', 'nanfeng-core', '-p', 'nanfeng-storage', '--all-targets', '--', '-D', 'warnings')
cargo fmt --all --check
```

`.runtime/validation/v05-fund-overlap/` 保留 tests.log、core-final.log、clippy-initial.log、clippy.log、fmt.log、context-gate.log 和源码哈希 evidence.json。本地忽略产物不提交数据库、密钥或凭据；固定测试密钥只用于随机临时目录的合成数据库。首次实现提交 7c77729，恢复/进程及最终文档提交见 Git 历史。

## 回滚和未完成范围

代码可按本增量提交回退；升级后的库不能降级交给旧程序，改用旧备份恢复到新目标。v32/v33 只在合成迁移/恢复合同目录验证，产品壳层尚未激活这些业务迁移。没有改现有用户资料库，没有复制编译缓存或启动 GUI。

真实成分来源/文件适配、基金持有金额与统一价格结合的个人总暴露、自动化更新、真实验收，以及 V05 整体均未完成；当前任务的本地最小重叠分析已经闭合。有限深度递归穿透由上方 2026-09-14 后续记录覆盖；2026-09-13 已另行完成当前身份账本、恢复/切换、Native 与页面入口，见[产品路径后续验证](V05_FUND_OVERLAP_PRODUCT_VALIDATION.md)；本页原测试数量仍只代表 2026-09-03 历史基线。

全局 context_gate.py 已尝试，但缺少 ~/.codex/bin/codex_thread_token_audit.py，不能称门禁通过；本轮未改全局工具或记忆。

2026-09-13 后续开发没有再次运行或打开该全局工具；产品路径验证只使用项目本地测试、静态检查和构建。
