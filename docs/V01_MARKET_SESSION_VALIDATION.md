# V01 市场时段观察验证

MarketSessionObservation 是本地、追加、来源可追溯的上市交易线时段事实。它绑定 catalog、listing revision 与 ListingVersion 的 timezone 标签，保存来源声称的固定 UTC 偏移、市场本地日期、effective/recorded 时间、语义版本与 Trading/Holiday/Closed/Halted/Unknown 状态。

`market_date_at` 仅用观察中的 UTC 偏移把瞬时映射到市场日期，完全不读取机器时区。没有截至 as-of 已知的观察时返回 Unknown，绝不猜测交易日；同一最新 effective 时点的状态冲突返回所有 ID。该层不产生价格，不把休市/停牌/未知转换为零价格。

Schema 10 以外键验证 ListingVersion 与 timezone，JSON/哈希/关系字段读回复核，UPDATE/DELETE/REPLACE 被拒绝。全库 audit v10 与现金恢复 v2–v11 包含此 schema；合成测试覆盖非 UTC 日期、缺值、休市/停牌、冲突、篡改、跨进程回滚/提交重开与恢复。未接入 IANA 时区切换库、交易所日历、外部来源、真实行情或 GUI。

## 2026-09-11：拒绝与来源偏移不一致的市场日

本轮只补市场时段事实的写入边界：`MarketSessionObservation.validate` 现在要求 `effective_ms` 以该事实自己声明的 `utc_offset_minutes` 换算后，必须精确等于同一事实的 `market_date`。因此来源若把 UTC 日期、其他市场日期或错误偏移混入一条 Trading/Holiday/Closed/Halted/Unknown 观察，核心拒绝，SQLCipher 不会持久化该不可变事实；没有把无效记录留到读取时才退化为 Unknown。

- 红灯：旧核心接受 `2026-09-04` Shanghai/+480 时刻却声明 `2026-09-03`；存储也会写入该记录，两个新定向断言均失败。
- 绿灯：core `market_sessions` **5/5**、storage `market_sessions_contract` **3/3**、独立进程 `market_sessions_process_contract` **1/1** 通过，覆盖非 UTC 换日、缺值/非交易/冲突、错误日期拒绝、持久化拒写和提交后重开。
- 构建：当前 Windows Debug EXE SHA-256 `c0a1c68deca29ecea7241d99557d710dd85b4065966b3268439abb44e40a5702` 构建成功；仅有既有 OpenSSL PDB 与前端单包体积警告。完整 core 集成测试仍被既有收益 WIP 的 `identity_scoped_returns_contract` 缺 `fee_tax_proofs` 编译字段阻断，此处没有修改它。

这仍不验证 IANA 标签真实性、DST transition、交易所假日日历或真实市场来源；时区名称仍是来源标签，offset 必须由来源按事实明确给出。没有账户、行情/API、Android、GUI 或发布动作。

## 2026-09-11：IANA 时区与 DST instant 校验

`core::market_sessions` 现在是市场日派生的唯一所有者：固定 offset 继续作为来源的不可变、可审计字段，但不再能单独决定市场日期。核心使用锁定且离线可用的 `jiff 0.2.35` 内置 IANA tzdb，在 `effective_ms` 或查询 instant 上派生本地日期和实际 offset；仅命名 IANA zone 可通过，派生 offset 必须与事实/查询中保存的 offset 完全相同。没有读取主机时区，也没有用固定 offset 冒充 DST 规则。

- 红灯：新增合同先因 `iana_market_date_at` 尚不存在而以 `E0425` 编译失败；断言了纽约 2026-03-08 DST 切换前的 `-300` 与切换后的 `-240`，以及未知 zone 与切换后仍提交 `-300` 的拒绝。
- 绿灯：core `market_sessions` **6/6**、storage `market_sessions_contract` **6/6**、独立进程 `market_sessions_process_contract` **1/1** 通过。storage 合同确认错误 DST offset 不落库，正确 `America/New_York/-240` 事实关闭并重开后逐字节读回；进程合同也改用该 IANA/DST 事实验证提交后重开。
- 相邻回归：`cargo test -p nanfeng-core` 完整通过；仅报告既有 `fund_cost_version_contract` 未使用 import 警告。没有运行 UI、网络、真实账户、行情/API、Android 或发布。

当前仍无交易所假日日历、真实来源适配或跨版本 tzdb 演进策略；IANA 派生只校验给定 UTC instant 的当地日期/offset，不从缺观察推断 Trading。

## 2026-09-11：秋季回退偏移不可沿用夏令时

补充纽约 2026-11-01 秋季 DST 回退的反向边界：`05:59:59Z` 派生 `2026-11-01/-240`，`06:00:00Z` 仍是同一市场日但必须派生 `-300`。这证明市场日相同不能成为重用旧 offset 的理由。

- `core::market_sessions` 直接断言两个相邻 instant 的派生结果；`market_sessions_contract` 先拒绝回退后仍声明 `-240` 的观察，再以 `-300` 成功写入、关闭和加密数据库重开逐字节回读。
- 本轮离线定向回归：`cargo test -p nanfeng-core --lib market_sessions --offline` **6/6**、`cargo test -p nanfeng-storage --test market_sessions_contract --offline` **6/6**。没有修改生产算法、迁移、UI、网络、真实账户、行情/API、Android 或发布。
- 这只是单一 IANA zone 的两个 DST 瞬时；全球交易所时区、历史 tzdb 演进和假日日历仍是 V01 未完成范围，不能将该合同当作完整时区覆盖。

## 2026-09-11：半小时 DST 跳变不能按整点假定

`Australia/Lord_Howe` 在 2026-10-04 的 DST 起始只前移 30 分钟：`2026-10-03T15:29:59Z` 派生 `2026-10-04/+630`，下一秒派生同一市场日的 `+660`。这确保 offset 的分钟值虽被有界保存，却没有被错误假定为整小时变化。

- 存储合同先拒绝跳变后仍声明 `+630` 的观察，随后只接受 `+660`，关闭并加密重开后逐字节读回。
- 离线定向回归保持 core **6/6**、storage **6/6**。未修改生产算法、迁移、UI、网络、真实账户、行情/API、Android 或发布；全球时区、历史 tzdb 演进和交易所日历仍未覆盖。

## 2026-09-11：新上市线必须可由离线 IANA tzdb 解析

市场时段的 IANA 约束现在前移到证券身份的**新持久化写入**：`storage::securities::save_listing_tx` 在写入任何 listings/listing_versions 前，以已有 `iana_market_date_at(recorded_ms, timezone)` 验证时区标签。`Not/AZone` 因无法由绑定的离线 tzdb 解析而被拒绝，事务不留下上市线；现有工作流使用的 `UTC` 标签仍接受并可正常回读。

- 红灯：新 storage 合同先证明 `Not/AZone` 会经公开 `save_listing` 路径持久化。
- 绿灯：写入前拒绝该标签且 listing 仍为空；`UTC` 正常保存与读取；`cargo test -p nanfeng-storage --test securities_contract --offline` **7/7** 通过。
- 兼容边界：历史 `load_book` 不新增回溯校验，不将已归档的旧上市线重新判为损坏，也没有迁移或改写任何事实。直接 SQL 篡改仍由既有完整性/审计边界处理，本增量不声称已为 SQLite 增加 tzdb 触发器。没有 UI、网络、真实账户、行情/API、Android 或发布。
