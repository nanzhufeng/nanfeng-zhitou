# V06 规范报价来源与显式选择验证

范围62ed9cf、ADR091，见[V06_SELL_PRICE_SOURCES_SCOPE.md](V06_SELL_PRICE_SOURCES_SCOPE.md)。M38复用原market_prices表与market_intake唯一取价/质量/确认所有者；身份包装负责证券归属、当前本人、时点、预览前缀和只读门禁。无现金、成交、持仓或卖后报告写入。

## 工程证据

QA `.runtime/validation/sell-price-sources/`。storage-red.log为行为红；storage-quality.log关闭Unknown但blocked=false时误当可确认的问题，质量白名单沿原owner枚举。新v2重验selection-core-final.log 11项全部通过：混合合法offset、集合内冲突、空/重复/未排序/未知/跨身份/知识截止外选择、未知快照版本、262历史选择2条、选择集合超限及旧v1字节重放。历史容量red明确保留；知识截止失败用例曾设在资料收到之后，修正测试时点后通过。

固定夹具crates/core/tests/fixtures/market_snapshot_v1.json从提交34dfdf6的原始market_intake.rs独立生成，旧源SHA256 3895009a2bd274f5ce9517f77478b3393caf62200ea8998e45ff85121a3c818b；JSON4856字节，SHA256 3eb6add721f4cb7b75c5021314bb5dfee87004c1660f64bbb47aebd2af32524f。正常测试不生成该文件，当前反序列化/重放/再次序列化原字节相同。生成器仅保留.runtime，初次缺少公开trade_executions模块重导出导致编译失败，未修改旧owner源码，补齐测试模块依赖后生成成功。

storage-selection-final.log身份综合1项通过：原确认取消/过期/幂等/归属、缺源/陈旧、原文审阅前缀变化、旧快照冻结、显式集合规范排序/排除拒绝、目录游标和坏游标、重开/备份只读恢复。market-owner-selection.log原存储7及进程崩溃原子性1通过。native-selection.log身份路由23项全部通过，含候选目录和显式集合；默认线程栈，未增加栈或删完整审计。

TS、frontend-selection.log通过；固定EXE build-selection.log 25.21秒。547源码指纹86e6eec228d2c2b22e1f8bf1d6630206eb46b21bd92b9a26f4e0a466df640402；EXE 7aa6235a9b8413e1d5fed59547033386ed06aab2b03873ebe76781bec5f7d8b6。context_gate仍缺全局codex_thread_token_audit.py，失败日志保留，不修改全局。

## 容量与语义边界

None不增加字段且保留v1原256历史限制/旧指纹；Some为v2，最多256选择，元数据历史上限65536，超过明确拒绝而非静默截断取价。目录每页256按ID游标，可逐页查看；未选来源原文继续审计，冻结未选ID。所选来源Complete仅是该集合声明，不代表全历史一致。长期门禁仍需按输入前缀流式校验和精简未选证明，避免每快照复制大量ID，目录分页不等于容量已解决。

## Windows实际路径

首轮ui.cjs因datetime-local规范化格式失败，无新增输入；ui-final归档6条后遇原SYN/AAPL合法+480历史与UTC0混合，v1全部历史选入导致质量Unknown。两轮失败和只读元数据诊断保留，未删或全局排除旧历史。ui-selected只复用6条原输入，移除归档动作；合并progress中前轮已完成缺源/编辑取消证据，最终10组通过。三份v2快照：资产期末 `3cfde4ad891cb6c8d332593d987d7e20`（USD16.5）、基准起点 `e3d56eba819d2f7db43f810f8bb25424`（USD100）、基准期末 `c0cddf90715329acb29125fdd4d252b5`（USD105）。每端冻结精确2条原输入，原SYN/AAPL +480历史保留，未新增金融事件或卖后报告。确认质量、币种、实际观察/目标/知识截止、来源集合和精确ID字节均核对，重启保持。

原7账户现金1093/799/6995/898/80/80/231及完整成交、基金/研究/估值/AI/观察/同步、6复盘/3决定/3收益、全部卖后与会议历史逐对象一致。旧M37恢复ef3c673882b56abeb384e72d27e40c91只读且新ID不可读取；新M38恢复 `cff4bb5b68162c367f4c3c0242462415` 精确保留三快照和全部旧来源，拒绝写入。已回M38主库，自有17365/9349清理。price-preview/benchmark-snapshot/quote-recovery三图审阅，53Bible原字节一致。final-binding.json提交后绑定源/EXE/commit/clean/handoff。


本来源闭环不等于卖后收益计算或MC06完成。后续连续实现程序价格及基准表现，含分红/再投/拆并股/公司行为/复权版本/跨币总回报仍必做；归因、全执行覆盖、研究分支及会议回读优化仍在总控进度。无真实API/账户数据/Android/外部发布。
