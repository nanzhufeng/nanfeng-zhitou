# V01 严格直接 FX：显式非 UTC 市场日期验证

后续 ADR-054 已在保留本文件直接 FX 与 v1/v2 语义的前提下增加调用者显式声明的 2–3 边路径，见 [V01_EXPLICIT_FX_PATH_VALIDATION.md](V01_EXPLICIT_FX_PATH_VALIDATION.md)。本文件其余内容保留 ADR-051 当时的验证证据。

对应 MC-03/04/12/13、V01、D-07 与 ADR-051。唯一计算所有者仍为 `fx_reporting`；市场日期换算复用 `market_sessions::market_date_at()`。本轮只处理已保存来源上下文的显式固定 UTC 偏移，不读取主机时区，也不推断 IANA/DST 规则。

## 计算合同

直接 FX 候选继续要求：所属 owner、正向币种对、Official 质量、业务与知识截止、最大陈旧时间、Human 确认、来源和证据完整。反向、缺失、Derived/Delayed、过期及小数精度超限保持 NotAvailable。

每个候选汇率的所有已知 `FxContext` 必须声明完全相同的 `timezone`、`utc_offset_minutes` 和 `market_date`，且均为 Trading、`confirmed_by == owner`、来源与汇率相同。汇率 `effective_ms` 和请求 `at_ms` 分别用该固定偏移调用 `market_date_at()`，两者都必须等于上下文市场日期。混合时区、偏移或日期，多上下文冲突，跨本地市场日，非交易状态，缺失、伪造或知识截止后的上下文均不产生结果。

时区名称仅作为来源声明的一部分保存和比较；系统不依据名称推断偏移或 DST。固定偏移由上下文直接给出，范围沿用 `market_sessions` 的 −840 至 +840 分钟。不读取操作系统时区、地区设置或当前日期。

| 合成输入 | 结果 |
|---|---|
| Asia/Shanghai、固定偏移 `+480`；汇率与请求均落在声明的 `1970-01-02` 本地市场日；100 USD、直接汇率 0.9 | 90 EUR，Direct，原金额仍为 100 USD |
| 汇率为本地日 23:59、请求跨至次日 00:01 | `fx_market_date_mismatch`，NotAvailable |
| 同一观察同时有 Shanghai/+480 和 UTC/0 上下文 | `fx_context_conflict`，NotAvailable |
| 原 UTC/0 合同 | 继续使用 v1，结果和指纹语义保持 |

## 版本、冻结与审计

`strict-fx-reporting-v1` 保留原 UTC-only 执行合同。包含显式非 UTC 固定偏移上下文的新报告使用 `strict-fx-reporting-v2-fixed-offset-market-date`。存储读取不可变快照时按报告自身版本重放；历史非 UTC v1 的 NotAvailable 不会被升级为 Ready。账户组合校验同样按成员 FX 报告版本重放，避免上游冻结快照被新算法改写。

Schema 52/53 不变。Human 上下文确认、不可变快照、规范 JSON、自哈希和完整来源重放继续生效。追加冲突上下文会使当前缓存 stale；重建后当前报告明确 Partial，历史快照按原上下文前缀保持。v52 恢复合同验证 Shanghai/+480 上下文、精确金额和报告版本原样恢复；旧 v52–v57 合同由最终全量回归继续覆盖。

## 验证面与边界

| 验证面 | 结果 |
|---|---|
| core | 新增 3 项公开合同：Shanghai 黄金值；跨本地日及混合声明拒绝；v1 非 UTC 历史不可用与 v2 当前报告并存。原 UTC/逆向/过期/非交易合同保留 |
| storage | 新增 2 项：Human 确认和精确快照；追加混合上下文使缓存 stale、当前阻断、旧快照及 audit 保真 |
| 恢复 | 新增 1 项 v52 Shanghai 固定偏移报告恢复；历史恢复版本继续全量验证 |
| 独立进程 | 既有 1 项改为 Shanghai 上下文，继续验证 171/172 上下文、173/174 快照、175/176 缓存提交前后及迟到冲突、缓存修复 |
| 最终全量/静态门禁 | 默认业务特性、离线 core/storage **448 项通过、0 失败、0 ignored**，140 个测试/文档测试套件；新增 6 项在总数内。Clippy all-targets -D warnings、cargo fmt --all --check、git diff --check 通过，无 VirtualLock 告警 |

证据目录为 `.runtime/validation/v01-fx-local-market-date/`。使用默认业务特性、离线 Cargo、D 盘唯一缓存、单构建/测试线程和 `CARGO_INCREMENTAL=0`；仅命令行关闭 core/storage 包 dev 调试符号。

本轮没有 IANA/DST 自动推断、交易所日历扩展、真实网络/API/账户/CSV、GUI、AI、反向或多跳 FX，也不修改金融事实。历史 SQL、Bible、依赖和锁文件不变；产品壳层迁移未增加，V01/D-07 整体未放行。
