# V01 显式多跳 FX 路径验证

2026-09-09，对应 MC-04/12/13、V01/V02、D-07 与 ADR-054。领域负责人仍为 Fx Reporting / Market Data。本增量允许调用者明确提交一条有序币种路径，再以既有严格直接 FX 合同逐边换算；没有自动寻找、替代或倒算路径。全部证据来自本地合成 SQLCipher 数据，没有真实账户、网络/API、GUI、AI、自动金融写入或产品壳层接入。

## 路径与逐边合同

- `ExplicitFxPath.currencies` 必须从请求 base 精确开始、以 quote 精确结束，包含 2–3 条边；币种代码必须有效且不得重复，因此循环和超过三跳均阻断。
- 每条边只接受声明方向上的最新 Official 直接 rate。缺边、只有反向报价、Derived/Delayed、过期、晚于知识截止、候选冲突、缺少 Human 上下文或十进制容量不足都返回 NotAvailable；不能退回可用的 base→quote 直接报价，也不能改走另一条路径。
- 每条边按自己的 Human 上下文验证 owner、来源、Trading、固定 timezone/offset、本地 market_date、取价时点、知识截止和最大时效。同一边的多个声明若不一致则冲突；不同边可以属于不同市场，且允许同一 UTC 瞬间落在不同本地日期。
- 报告请求可为不同原币显式声明路径；相同 base/quote 的多条声明为歧义并返回 NotAvailable，未被任何报告组件使用的路径属于无效请求。未声明路径的币种继续使用既有单跳直接 API，不进行隐式多跳搜索。

换算按路径顺序逐次调用严格直接转换，并以 `checked_mul_lossless` 同时计算每步金额和总 factor。成功输出冻结完整币种序列、每条边的 base/quote/rate、全部 observation/context IDs、扁平有序 ID 列表和总 factor。USD→GBP `0.8`、GBP→EUR `1.125` 的黄金值为 USD 100→EUR 90，总 factor `0.9`；原多币种报告总额仍为持仓 EUR 3562.5、现金 EUR 590。

## 版本、存储和恢复

含显式路径的新报告使用 `strict-fx-reporting-v3-explicit-multihop-path`。无路径请求继续生成原 UTC v1 或固定偏移 v2；新增 `paths`、`currency_path` 和 `legs` 为空时不进入 JSON，因此旧报告、旧请求、输入指纹和按版本重放语义保持。

Schema 52/53、历史 SQL 和不可变触发器不变。路径声明与逐边证据随既有报告快照保存；读取和审计按快照版本加载冻结 FX/context 前缀并完整重算。任何 FX observation 或 context 追加仍推进现有游标，使当前缓存 stale；迟到的已引用边冲突会让当前报告 Partial，但旧 v3 快照保持原路径和结果。独立进程验证快照/缓存提交前完整回滚、提交后关闭重开保真；v53 备份恢复再次核对逐边证据和缓存。

## 验证证据

| 验证面 | 本轮结果 |
|---|---|
| core | 新增 4 项：两跳黄金值和逐边证据；报告仅使用声明路径及旧 JSON 兼容；不同边独立固定偏移/本地日；缺边、反向、循环、超过三跳、冲突、歧义、过期、迟到、质量、Human 和精度失败矩阵 |
| storage | 新增 2 项：v3 快照/缓存/审计/重开及迟到路径冲突；自哈希省略路径来源仍被完整重放拒绝 |
| 独立进程 | 新增 1 项：v3 快照和缓存提交前后、关闭重开、来源追加与历史冻结 |
| 恢复 | 新增 1 项：v53 精确恢复路径、逐边 IDs/rates、报告快照和缓存 |
| 回归与静态门禁 | 跨市场日语义修正前全量 **467 项通过、0 失败、0 ignored**，140 套件；最终代码定向 core 15、storage 10、独立进程 1、恢复 1 项通过，最终测试清单 468 项；Clippy all-targets `-D warnings`、fmt、diff 通过，全量日志无 VirtualLock 告警 |

证据目录 `.runtime/validation/v01-explicit-fx-path/`，保留首个缺少公开类型/入口的红编译证据、定向合同和全量日志。使用 D 盘项目缓存、单构建/测试线程、`CARGO_INCREMENTAL=0` 与包级 dev debug=0。全局 context gate 仍因缺少 `codex_thread_token_audit.py` 不能通过，未修改全局工具。

本轮不支持自动图搜索、优先级路径、反向倒数、超过三跳、IANA/DST 推断、真实汇率源或 GUI。portfolio_returns 的内部转账配对仍要求自身冻结的直接 FX 证明，尚未改为多跳；V01/V02/D-07 整体未放行。
