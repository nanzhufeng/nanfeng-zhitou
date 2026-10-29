# G11 已归档成交表映射 WIP 收据

2026-10-03，唯一编码执行者 `01a0fda2-3230-79e1-a296-e30c2acf31c2`。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读，其余前任停止编码。启动/阶段/交接实时双方 sol/high、targetVerified=true；下一次仍须重新核实，不固定未来设置。起始 WIP all977/tracked205；产品阶段末 all981/tracked205，零删除。无子代理、并行 coder 或 worktree。

**本段代码与最低核心/DOM验证完成，纵向工程增量尚未完成。下一唯一后继继续隔离存储、真实Native、旧CSV、普通EXE绑定，再沿G24推进总目标。** 无来源只阻来源验收，不跳客户端。

## 当前代码

- `crates/core/src/archive_trade_table.rs`：冻结原件/文字层、本人13列与64行模板、稳定声明source_id、逐字段原文与UTF8/可用页框、独立人工修正、精确金额/日期校验、全部唯一字段确认。独立派生解析版本，非真实机构模板支持证明。当前单词定位以冻结OCR文字顺序回链，真实PDF/词框金标尚未补。
- `crates/storage/src/financial_files.rs`：Ledger与FileReader共用来源重放，raw仍是精确原件；policy载确认及模板，Summary可回读字段来源；新派生source/canonical key包含声明来源，旧CSV键不变；归档exact幂等及精确回读。未写迁移。新方法仅编译验收，实际SQLCipher重开/入账/事务与去重仍未验。
- `apps/desktop-mobile/src-tauri/src/ledger.rs`：新 `archive_trade_table_preview/confirm/receipt` 请求。来源从当前身份已保存研究Original读取，根/owner门禁；Broker适配规范化后存原件，字段确认不入账。尚未实际运行新Native请求。
- `ResearchArchiveTradeTable.tsx`、`ResearchPanel.tsx`、`FileFlow.tsx`、`featureReviewCatalog.ts`：既有公司研究低频表单、逐字段核对/修正/旧授权撤销、保存不确定精确回读、来源历史显示、功能审阅独立行；无新增常驻按键。保存后从终端既有“已保存来源”选择，继续账户/证券映射与逐行确认。尚未本人登录、实际窗口与新EXE绑定。

决策正文 [ADR](ADR_G11_ARCHIVE_TRADE_TABLE_20261003.md)。现有PDF v4收据仍是上一已验产物；不得把旧EXE当本段新代码运行证明。

## 实际验证

- 首红：新核心公开derive因“尚未实现”FAILED。随后适配器实际要求Trades/Header和Trades/Data两列分节前缀，已接正确派生格式。早期PowerShell父调用尾部finally导致工具exit0但正文FAILED；已改捕获实际LASTEXITCODE、finally恢复后显式exit，使用taskArgs而非自动args。
- 最后核心 `archive_trade_table_contract` **4/4、零ignored**：映射与金额矛盾；逐字段缺失/重复、改模板/作用域/修正/原件拒旧授权与中文UTF8；非法时间/顺序/OCR数字/乘法溢出/缺列阻断；声明来源跨模板版本稳定、不同声明来源区别。`.runtime/g11-archive-table-core.log`。
- 新前台 `ResearchArchiveTradeTable.interaction.mjs` **1/1、零skip**，1292.3923ms：13字段全核对、12字段拒；模板修改撤旧授权；模拟保存响应丢失→精确回读证明缺失→保候选再次显式保存；没有file_confirm请求。纯DOM模拟回执，不是Native来源证明。
- `node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit` 实际exit0。
- 最后 `scripts/cargo.ps1 check -p nanfeng-zhitou --tests -j 1` **实际exit0**，19.48s；26lib/15lib-test既有警告未顺手修改。`.runtime/g11-archive-table-check.log`。
- workflow `hard_errors=[]`，`.runtime/g11-archive-table-workflow.json`。固定D缓存、jobs1/stack8388608，临时环境finally恢复；Node2048、单组concurrency1。

## 必须接续的验收与已知不足

1. 先实时模型/当前契约/本收据；从本段WIP继续，不重写架构或重复未改PDF。补存储公开use case测试：保原PNG/PDF与提取hash/真页/UTF8三框、逐字段授权、归档幂等及SQLCipher重开、owner隔离、恶意policy/参数拒。现有research_fixture可建立隔离身份与Original；FileReader是私有存储读取边界。
2. 真正贯通新来源→现有prepare_file→全部行决策→confirm_file_review→重开receipt/成交来源；证明未确认零金融写入、事务失败回滚、重复提交幂等、旧CSV不退化。特别证明同声明来源跨原件/模板版本重复拒、不同声明来源同Reference保近似重复人工审阅、不误硬合并。核心declared_source测试只证稳定键，不冒完整去重验证。
3. 新Native认证请求与前台绑定。补scope/unmount迟到、真实回读已保存分支、非法回执拒、修正值/理由/重核。前台当前只有1项模拟合同，不冒完整交互验收。本人confirmation时间/身份审计呈现尚未单列字段，须沿现有不可变确认记录补齐可回读信息。
4. 合同通过后新普通Release、必要Native/旧CSV回归与已获准guest真实窗口/保护收据；本轮没build/GUI/探针/provider外发。旧Release收据指向7525FEEF... EXE，资源927B5AC9...，仅属上一PDF产物。
5. 13列空白分隔仅首个有限增量；多行表格/字段区域、真实机构模板、持仓/基金结构、金额舍入口径与完整OCR→导入/校准尚未全完。继续G11，再G01–G24总目标。

当前所有产品编码/测试/构建已停止，后续仅交接派发。context65.05%后准备存储/Native证据阶段接续，禁止超过70%强行扩张。正式数据、凭据、设备不动；G01/G03新KeyP0、旧A禁复开/B不盲激活、G15首次GUI未证/schema5禁降级删表。禁四探针/清910凭据/换生产根/分页/明文fallback/provider外发/connectedAndroidTest/reset/clean/缓存整树复制/全局记忆修改。没有本段正式四根metadata与25SHA新核验，不能冒上一基线为本段已验。
