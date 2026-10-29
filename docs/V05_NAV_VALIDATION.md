# V05 基金净值观测验证

本增量只建立本地 SQLCipher 的基金净值证据与解析缓存，不连接基金平台、行情接口或真实账户。

- `fund_nav_observations`（Schema 27）为追加式事实：基金、币种、净值、收集时点、来源指纹、置信度及 QDII 标记必须完整。官方披露值还必须提供净值日期和披露日期；估算值不得伪造这些日期。
- `fund_nav_resolution_cache`（Schema 28）仅保存可重新导出的结果。每次读取均校验 SHA-256、规范 JSON，并从净值事实重新解析；任一新增观测、篡改或同一最新净值日的官方数值冲突都会使旧缓存失效。
- 解析优先使用截至查询时点已披露的最新官方净值；没有官方净值时才返回估算；冲突、缺失或无效输入返回 `Unknown`。估算值不能被转换为官方值。
- 备份恢复的现金域门禁现在接受数据版本 2–28，并将两类记录的数量与规范化内容计入审计指纹。恢复前和重新加密后均须得到完全一致的审计结果。

定向验证：

```powershell
cargo test -p nanfeng-storage --test fund_nav_contract --test fund_nav_process_contract --test cash_recovery_contract
cargo clippy --workspace --all-targets -- -D warnings
```

这些测试覆盖事实表不可更新、缓存篡改与来源陈旧拒绝、冲突官方净值拒绝、进程在事务前异常终止的回滚，以及 Schema 28 加密备份恢复。它们不证明任何真实基金数据的正确性或外部平台可用性。
