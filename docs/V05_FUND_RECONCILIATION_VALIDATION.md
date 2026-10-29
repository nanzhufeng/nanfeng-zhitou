# V05 基金快照与只读对账验证

日期：2026-09-03。对应 MC-05/12/13 与 ADR-037。完成本任务限定的本地 repository 闭环；V05 基金中心整体未放行。只有 SQLCipher 临时库、合成样本和独立本地进程，无网络、真实平台、真实数据、GUI、主设备或正式发布。

## 所有权与入口

| 入口/消费者 | 唯一所有者及本轮范围 | 验证 |
|---|---|---|
| 文件/人工快照的标准化结构 | core/fund_reconciliation::FundStatementSnapshot；实际文件解析器、平台连接和 UI 尚不存在 | 数值、日期、作用域、来源、确认/估算边界 |
| 快照保存/读取/重试 | storage/fund_statement_snapshots::{save,load,list} | SQLCipher、完整等价重试、不可变和权限门禁 |
| 只读报告/重建缓存 | storage/fund_reconciliation::{refresh,load} + core 比较器 | 完整输入重放、冲突、陈旧/篡改拒绝；不触金融事实 |
| 审计/备份/恢复 | events::audit_cash_store + VerifiedCashBackup | v29/v30/v31、加密包、恢复码和新目标审计一致 |
| 进程退出与重开 | 生产 save/refresh 内的同步 precommit checkpoint；单独 probe 可执行程序 | 非析构退出、真实 SQLite 事务回滚与新进程读回 |

## 已实现的合同

Schema 30 的快照绑定 ID、owner/account/catalog/fund/currency、profile、输入能力、来源/来源行去重键、证据摘要、份额截点、NAV 日期、披露日期、记录日期与确认/估算状态。负份额、非正 NAV、非法身份/币种/证据和日期倒置拒绝；零份额允许。日期均由输入明确给出，不读取设备日期代替 QDII NAV 日期。

ImportFile 与 ManualConfirmation 必须由已保存且 enabled 的 FundPlatformProfile 分别授权；ManualConfirmation 另需有效 reviewer，OfficialNav 不能代替任一入口权限。profile.account_reference 必须等于快照 account，profile 记录时间不能晚于快照记录时间。配置只代表本地声明，不代表连接或验证过平台。

快照只追加。相同 ID、完整内容相同的重试无新增；冲突 ID/来源行、UPDATE/DELETE/INSERT OR REPLACE/REPLACE 拒绝。每次读取检查 JSON 哈希、规范字节、索引字段、领域规则和 profile 绑定。修正追加另一事实；同一份额截点存在冲突的已确认快照时保守返回 Unknown，没有自动挑选“最新一条”或偷偷覆盖。

Schema 31 / audit v31 保存可重建报告。refresh 在一个 IMMEDIATE 事务中读取、重放和写缓存；load 在一个只读事务中检查缓存哈希、规范 JSON、版本和当前重放结果。报告保留快照、投影及比较原值；Difference 明确区分份额、NAV、NAV 日期。只有身份/币种/截点一致、投影 Ready、快照 Confirmed 且三项值完全相同时返回 Matched。Estimated、Unknown、Blocked、币种混合、来源冲突均不能 matched。

输入指纹覆盖选中快照 ID、同作用域同截点快照集合、关联 profile 完整事实、完整订单/确认集合以及对账/投影算法版本。新增待确认订单、同值快照或 profile/证据变化，即使比较结果相同，也让旧缓存失效。全订单集合采用保守失效策略，其他账户新增订单也可能要求重算。缓存陈旧会阻止完整审计/恢复，调用 refresh 重建后再继续；不能把哈希自洽当来源仍有效。

报告刷新只增加/替换一条缓存，load 零写入；没有调用订单、确认、持仓、现金或校准写入口。当前 NAV 比较基准是订单投影里的已确认 NAV，并未接入最新官方 NAV 估值。成本、现金、费税差额与解释建议不属于本次报告范围。

## 本轮实际证据

| 验证面 | 结果 |
|---|---|
| 红灯：原快照保存 | 负数份额仍能保存；`invalid.shares = "-1"` 的拒绝断言实际失败后修复 |
| 红灯：对账 repository | 首个 pending-fact 指纹合同因缺少 storage::fund_reconciliation 模块编译失败；实现后原合同通过 |
| fund_statement_snapshots_contract | 6 项通过：数值/日期/来源、不可变/幂等、权限/账户、能力不互换、重算哈希后规范编码、索引/profile 篡改 |
| fund_reconciliation_contract | 7 项通过：差异/估算/Unknown/Blocked、账户/币种/截点、pending 输入变更、同截点冲突、伪造哈希/结果/版本/编码、profile/证据变化和零事实写入 |
| fund_reconciliation_process_contract | 1 项通过，含多次独立进程；快照提交前退出 201 回滚、提交后退出 202 可重开；缓存提交前退出 203 回滚、提交后退出 204 可重开；已有缓存的 upsert 更新回滚亦验证；所有金融事实保持 |
| cash_recovery_contract | 13 项通过，含 v29 兼容、29→30/31 隔离迁移保真、v30/v31 完整恢复，以及陈旧缓存/重新计算哈希的伪造报告在恢复目标创建前拒绝，刷新后恢复可审计状态 |
| core/storage 默认特性完整回归 | **179 项通过、0 失败、0 ignored**；包含上述合同，不应重复相加。未启用 platform-credential-tests，部分受特性门禁的测试不在本次统计 |
| 编译/静态检查 | core/storage 测试程序和独立 probe 编译通过；两 crate 的 Clippy all-targets `-D warnings`、cargo fmt --all --check 通过 |
| 产品与真实环境 | 未启动 GUI，未构建/验收新 Windows 安装包或 Android 包；没有真实平台、文件、数据、设备和发布证据 |

完整恢复测试初次并行运行出现 SQLCipher VirtualLock 资源告警 1450/1453，当次 13 项仍全通过；最终串行 core/storage 回归无此告警。未禁用加密、HMAC 或密码内存保护。

## 复跑与日志

在项目根目录用同一 target 缓存离线运行。PowerShell 包装器用数组保留传给 Cargo/Clippy 的 `--`：

```powershell
$env:RUST_TEST_THREADS = '1'
& ./scripts/cargo.ps1 @('test', '--offline', '-p', 'nanfeng-core', '-p', 'nanfeng-storage')
& ./scripts/cargo.ps1 @('clippy', '--offline', '-p', 'nanfeng-core', '-p', 'nanfeng-storage', '--all-targets', '--', '-D', 'warnings')
cargo fmt --all --check
```

本次原始日志保留在 `.runtime/validation/v05-fund-reconciliation/`：tests.log、clippy.log、fmt.log、context-gate.log；均为本地忽略产物，不提交数据库或凭据。新增 fixture/probe 只在临时目录创建合成资料库，使用固定合成测试密钥，未读取用户凭据库。

## 兼容、回滚与剩余范围

- 已登记的历史 SQL 1–29 未变；Schema 30/31 是本任务工程迁移。前置 a39ef8a 的快照原型只有单表临时库测试、未进入产品迁移目录，缺账户/来源的数据不能自动补造；不提供旧原型库的自动覆盖升级。
- 29→30/31 及备份恢复均在本次合成合同目录验证。桌面/Android 现有壳层迁移目录未接入本业务，不能声称当前 GUI 库已经升级为 31。
- 代码可按本轮提交回退；已升级的隔离库不得用旧版降级打开，使用升级前备份恢复至新目标。缓存可 refresh 重建，快照事实不覆盖。
- V05 的真实平台来源适配、GUI、统一账本现金投影、完整成本/现金对账、校准审阅与披露日期明确的重叠分析尚未闭合。当前任务按明确要求仅报告差异，没有自动校准。
- 全局 context_gate.py 在需求/验证阶段均运行失败：缺少 `~/.codex/bin/codex_thread_token_audit.py`。不能称该闸门通过；本轮未修改全局工具或记忆。

实现提交：a4d393b（快照作用域与权限事实）、11fb3f2（重放缓存与恢复审计）；后续进程/文档提交以 Git 历史为准。
