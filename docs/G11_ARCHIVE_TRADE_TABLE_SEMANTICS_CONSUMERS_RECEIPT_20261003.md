# G11 成交表语义、时间精度与消费者阶段收据

2026-10-03；唯一编码者 `01a0fdd6-bc44-74c1-8d9d-4cc933cef82c`。真实 local checkout，起始/产品末 all986、tracked205、零删除，已有WIP全保；无子代理、worktree、并行coder。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读；启动、阶段双方当前实核 `gpt-6.1-sol/high`、exit0且targetVerified=true。后继仍须再读取当前双设置，不固定未来设置。

**本有限增量的语义、精度和消费者合同已验，G11及G01–G24未完成。现停止产品源码/测试/构建，办理唯一串行后继，继续真实可渲染PDF/实际词框与普通Release阶段。**

对应 MC-05/06/09/12/13，承接 ADR_G11_ARCHIVE_TRADE_TABLE_20261003.md 及 G11_ARCHIVE_TRADE_TABLE_STORAGE_NATIVE_RECEIPT_20261003.md；既有原件/归档/映射/逐行确认/事务所有权保持，无数据库迁移，无真实provider外发。

## 产品变化

- `ResearchArchiveTradeTable.tsx` 保存与精确回读核完整候选语义：原件ID/SHA、原提取parser、模板source_id/名称/版本/列/行、修正值/理由、全部行字段及三框/UTF8位置。对象键序不影响语义，数组顺序仍保持。仅相同指纹不能让不匹配回执显示已保存；错误回执保uncertain，精确absent分支仍可再次明确保存。初始预览parser必须匹配原件的冻结提取parser（文字原件为utf8-original-v1）。
- `archive_trade_table::utc_ms` 转毫秒前要求纳秒余数能被1,000,000整除。亚毫秒输入不自动截断/舍入，预览显示可修正issue；原文完整保留，本人带理由修正后须重新解析及逐字段核对。旧CSV时间路径未改。合法毫秒含偏移等价/尾随零通过；账本非负范围保持。jiff0.2.35自身Timestamp上限为9999-12-30T22:00:00.999Z（253402207200999ms），超出直接拒绝，不把账本名义上限说成解析器可达上限。
- 下游分派无需新增产品修复：新来源通过既有实际原件/提交/行号/映射验证，以下真实合同证实，不以静态代码冒全路径。

## 本轮实际证据

| 边界 | 实际结果 | 日志 |
|---|---|---|
| 核心新表 | 5/5，零ignored，0.01s | `.runtime/g11-table-time-final.log` |
| 存储新表全合同 | 7/7，零ignored，4.26s，编译6.12s | `.runtime/g11-table-consumers-storage-final2.log` |
| 认证Native | 1/1，零ignored，0.40s，编译30.44s，15既有warning | `.runtime/g11-table-semantic-native.log` |
| 前台DOM | 7/7，零skip，5893.0456ms | `.runtime/g11-table-semantic-dom-final.log` |
| TypeScript | 实际exit0，空诊断文件 | `.runtime/g11-table-semantic-ts.log` |
| 旧Flex归档/重开 | 1/1，零ignored，0.37s | `.runtime/g11-table-semantic-old-flex.log` |
| 工作流 | hard_errors=[]，实际exit0 | `.runtime/g11-table-semantic-workflow.json` |

DOM明确设置并绑定本轮认证Runtime序列化 `.runtime/g11-table-semantic-native-snapshot.json`，不是普通EXE运行证明。Native增加亚毫秒倒序的JSON preview→issue→全部字段授权仍拒confirm；原件、scope、审计、精确重试及SQLCipher重开原合同继续过。

前台合同覆盖修正值/理由撤销全部旧核对、无理由拒解析、补理由新指纹与重新13字段确认；来源/版本/修正/parser不匹配预览拒；相同指纹下改变source_id、版本、修正、parser、raw或byte位置的保存和回读拒；原有缺列诊断、迟到scope/unmount、临时disabled保uncertain、实际Native已保存精确回读继续过。

消费者独立金标：原件买2×12.5、费0.1，后卖2×15、费0.1；起始现金1000，清仓后1004.8，净收益4.8、价格贡献5、费用-0.2，两筆成本项。实际 scoped sources、冻结收益、additive contribution、trade fee/tax及typed decision（2笔来源）通过。加密备份不含中文字原文；wrong-owner/wrong-material拒；关闭原句柄，使用独立密钥仓库恢复，原件、派生归档审计、金融提交receipt、普通read、scoped sources、contribution、costs、typed history精确一致，再次恢复重开；恢复写入拒。另在两个临时库先证生产immutable trigger拒UPDATE，再仅测试注入source_line=999，read/summary/scoped/decision/additive/cost/backup均拒；独立恢复库open审计也拒坏来源。未触碰正式库。

## 首红及夹具修正

- `.runtime/g11-table-semantic-red.log`：修正值/理由合同通过，source_id更改但沿用指纹的保存被错误接受，真实行为红灯；完整语义核验后green 6/6，再加初始parser核验最终7/7。
- `.runtime/g11-table-time-red.log`：真实亚毫秒逆序通过，行为红灯。`time-green.log`首轮4/5，夹具误认为jiff支持9999-12-31末尾；从锁定依赖源码核实实际上限后修夹具，final5/5，不放宽精度规则。
- `consumers-first.log`：夹具误用Workspace.path、open参数及FileSummary.raw，编译失败，非产品红灯。修后 `consumers-second.log` 实际1/1。
- `consumers-corrupt.log`、`corrupt-final.log`、`corrupt-final2.log`：夹具依次误预期additive/cost降级Unknown与可导出坏库，实际均已严格报“来源行/映射版本不一致”；改为精确拒绝断言，并独立注入恢复库测open审计。`consumers-storage-final.log` 为BackupInfo不实现Debug导致unwrap_err编译失败；改err().unwrap后最终7/7。未改产品验证为绿。

所有Rust经cargo.ps1固定D:/CodexBuildCache/nanfeng-zhitou-target；C/D空间启动分别约74.9GB/454.7GB。jobs1、RUST_MIN_STACK8388608、testthreads1，taskArgs数组，真实LASTEXITCODE后finally恢复；Node2048单组concurrency1。未build普通Release或启动GUI；未重复未改PDF v4领域/探针。

## 下一唯一纵向阶段

1. 实核模型/AGENTS/此收据及前收据/ADR；按规模窄读。当前合同已收敛，不重复跑全部未改PDF v4。新源码仍不能借旧7525FEEF EXE/927B5AC9 resources当实际运行证明。
2. 继续真实可渲染PDF/原PNG完整字节、真页及实际词框到新表字段；现存存储PNG完整编码，PDF仍仅冻结envelope。需新针对性实际引擎与表字段绑定合同，独立金标及真实引擎误差分别报告；不能把合成metadata称真实识别。
3. 再经app.ps1新普通Release，核盘/actualtarget/EXE未运行，必要Native/旧CSV回归、本版快照DOM、已获准guest真实窗口与保护收据。本阶段没有新核正式四根metadata及25SHA，勿冒旧基线。已获准guest根见PDF_RECTIFICATION_UI收据；不登录激活/探针。
4. 继续表格区域、真实机构模板、持仓基金、舍入口径与OCR导入校准，再沿总差距G24；缺真实Endpoint/来源仅阻来源验收，不跳客户端。

正式数据、凭据、设备、生产根不动；G01/G03新KeyP0/旧A禁复开/B不盲激活；G15首次GUI未证/schema5禁降级删表；禁四探针/清910凭据/明文fallback/分页放宽/provider外发/connectedAndroidTest/reset/clean/缓存整树复制/全局记忆修改。CURRENT/next/MASTER_GAP仅前置短指针并保存旧字节suffix校验。阶段变化以maintain-codex-workflow交接，不创建并行编码者。

唯一串行后继已创建并开始启动核验：`01a0fde9-632c-7450-8e69-9c205b607bf5`，同local checkout。创建前实时dispatchArguments显式传model/thinking，创建后真实ID双方当前sol/high、exit0且targetVerified=true；wait确认active/inProgress与启动核验commentary。前任未再产品编码/测试/构建；后继启动须自身再实核。三入口本阶段原字节suffix3/3保留于 `.runtime/g11-table-semantic-handoff-suffix.json`，派发指针另存 `.runtime/g11-table-semantic-dispatch-suffix.json`；最终all987/tracked205零删除。
