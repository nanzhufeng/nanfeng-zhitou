# V01 tzdb 演进与历史冻结重放

## 风险与策略

V01 已使用锁定的 `jiff 0.2.35` 和内置 `jiff-tzdb 0.1.8` 校验 IANA 时区、DST 与非整小时偏移，但旧持久化读取会调用当前 tzdb 再验证历史事实。将来更新依赖时，如果某地区历史规则被修订，旧事实可能无法读取或被新规则静默改判。

本增量把两个职责分开：

- 新观察必须写入 `tzdb_ruleset = jiff-0.2.35+jiff-tzdb-0.1.8`，并继续通过当前 IANA 规则派生日期与偏移；未知规则身份、历史未标注身份都不能走新写入。
- 旧 JSON 缺字段时反序列化为 `legacy-unversioned-v1`，再次序列化仍省略该字段，保持原始字节和哈希。结构、ID、时间、来源、固定偏移与本地日期仍严格校验。
- 当前决策 `resolve` 仍按当前 IANA tzdb 检查查询偏移；`resolve_frozen` 只供历史冻结重放，使用事实中已保存的偏移和日期，不把后来的 tzdb 规则倒灌进旧结果。
- 存储新写入使用当前校验，读取／审计使用历史结构校验；旧未标注事实可读但不能重新作为新事实提交。没有数据库迁移，规则身份受原 JSON SHA-256 保护。
- 单测读取当前 `Cargo.lock`，锁定版本变化时必须同步更新规则包身份和验证证据，避免依赖升级无声发生。

## 红绿与回归

- `v01-tzdb-version-red.log`：当前规则包常量、事实字段、历史校验和冻结解析入口均不存在，按缺目标行为编译红灯。
- `v01-tzdb-version-green.log`：core `market_sessions` 8项通过，覆盖当前规则包身份、纽约规则变化模拟、历史固定重放与当前校验拒绝。
- `v01-tzdb-storage.log`：storage 8项通过；直接模拟旧数据库的未标注 JSON，证明原 JSON 不新增字段、公共新写入拒绝、加密数据库重开后逐对象读回。
- `v01-tzdb-market-intake-core-green.log`：初次相邻回归发现固定 v1 快照 Stale，属于真实兼容红灯。`validate_record` 现只允许“按当前原始输入重建后，唯一差异是旧会话缺 ruleset”的严格历史形式；`validate_snapshot` 对旧快照重建同样的历史记录。最终 `v01-tzdb-market-intake-core-final.log` 11项通过，固定 v1 JSON 逐字节不变，新摄取 JSON 明确包含当前规则包。
- `v01-tzdb-watch-core.log`：观察核心9项通过。
- `v01-tzdb-market-intake-storage.log`：行情摄取存储7项通过。
- `v01-tzdb-market-intake-process.log`、`v01-tzdb-session-process.log`、`v01-tzdb-watch-storage.log`、`v01-tzdb-watch-process.log` 均退出0。
- `v01-tzdb-core-full.log`：42个套件合计260 passed、0 failed、0 ignored。
- `v01-tzdb-storage-full.log`：句柄14764退出0，114个套件合计377 passed、0 failed、0 ignored；包含65,539条长历史报价、加密仓库、审计、恢复与独立进程路径。
- `v01-tzdb-native.log`：foundation-probe Native 44 passed、0 failed、0 ignored。
- `v01-tzdb-build.log`：TypeScript/Vite与Windows debug/no-bundle构建通过，句柄65587退出0；当前EXE SHA-256为 `11d799dfab8c3c590858df9316a64d54d23a1f6c903894b82c65d821a7a22d33`。

没有交易所假日日历或权威市场来源；真实行情、账户、网络、API、设备与发布均未使用。本次解决规则演进与历史重放，不扩称全球交易所来源完整或 V01 放行。
