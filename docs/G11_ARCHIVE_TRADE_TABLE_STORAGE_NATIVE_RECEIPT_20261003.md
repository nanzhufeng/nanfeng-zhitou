# G11 成交表存储与认证 Native 阶段收据

2026-10-03；唯一编码者 `01a0fdbd-35e8-7652-8bcf-2b2cd86e93b3`。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读；启动及阶段双方实核 `gpt-6.1-sol/high`、targetVerified=true，后继仍须实时再核。起始 all983/tracked205，全保无删除。真实 local checkout，无子代理/worktree/并行 coder。对应 MC-05/06/09/12/13，ADR_G11_ARCHIVE_TRADE_TABLE_20261003.md；上一 WIP 收据保留。

**本阶段存储、认证Native请求、快照绑定DOM已验。整个表格增量、G11及G01–G24仍未完成。当前已停止产品源码/测试/构建，仅办理唯一串行交接。**

## 产品变化

- `financial_files.rs` 新 `archive_reviewed_table` 从真实owner/服务时间生成不可变字段确认审计：确认人/时间、原件ID/SHA、预览指纹；精确重试先校验所有规范化再回读，保初次审计。FileSummary返回此审计；无迁移。
- 新来源自然键明确为owner、本地账户、稳定声明来源、Reference，不含listing。同来源跨原件/模板版本重复；同Reference改证券Conflict；不同声明来源保NearDuplicate人工ImportDistinct。旧CSV键不动。
- `is_file_trade_source` 仅做来源家族分派，六处读取接续实际 `validated_import_source` 校验原件/commit/行/映射：普通read、financial_summary、financial_recovery、portfolio_returns scoped/additive、研究decisions。当前新成交只实测普通read与金融summary，其他消费者、备份恢复尚需针对性合同，不能以分派代码冒全路径通过。
- Native `ArchiveTradeTableConfirm` 调用新审计入口。新增 `identity_archive_trade_table_tests.rs`，沿现有隔离身份Runtime、JSON请求及返回序列化边界。
- 前台模板与修正按字段语义比较，数组顺序仍受约束；scope/unmount拒迟到，catch/finally均绑定代际。临时disabled保草稿/uncertain；有结构issues可显示缺列诊断、禁保存。保存/回读核owner及时间审计；历史显示稳定source_id/确认人/UTC时间，低频入口不变。

## 实际验证与首红

- `.runtime/g11-table-storage-red.log`：首编译错读Snapshot.cash，改为view.cash。
- `red2.log`：真实0/5，缺审计、换listing仍New、新来源read缺证据；两个夹具活库二开InUse。未放松库互斥；测试先drop真实句柄。
- `green.log`：真实3/5；不可变触发器拒UPDATE是正确保护。腐损重放测试先证明SQL拒写，再仅在临时库绕过指定触发器注入腐损。事务夹具首回被近似重复规则拦住，改逐行明确ImportDistinct，并要求真正失败包含 `injected table commit failure`。
- **最终存储6/6、零ignored，2.32s**：`.runtime/g11-table-storage-final2.log`。精确归档幂等/SQLCipher重开、原件/审计/来源/回执回读；未确认零成交；owner/缺字段/旧指纹/篡改规范化/生成CSV代原件拒；同来源跨版本Duplicate、改证券Conflict、跨来源NearDuplicate；第二行来源INSERT注入失败后trade_executions、import commit、来源关联、file receipt全零，再有效review一次成功。
- PNG是真正完整编码的独立合成PNG；PDF为冻结档案完整性测试envelope，非真实PDF渲染/识别证据。合成冻结OCR字段金标：中文UTF8半开范围、PDF第2页、原框/处理框[175,20,185,30]、PDF毫点框[87500,17000,92500,22000]；raw逐字节回读、原Original及提取重开相同。**尚须真实可渲染PDF/实际词框快照绑定，不冒真实OCR准确率。**
- **旧Flex CSV 1/1、零ignored，0.35s**：`.runtime/g11-table-old-flex-regression.log`，旧parser/source/归档及成交重开保持。
- **认证Native 1/1、零ignored，0.54s**：`.runtime/g11-table-native-final.log`，编译44.79s，15既有警告；初次测试Box类型错误保在native.log，后修夹具。JSON preview/confirm/receipt、13字段授权、scope owner/entity、错误key/lease拒；exact归档幂等、审计、释放金融句柄后SQLCipher重开；无金融提交。`.runtime/g11-table-native-snapshot.json` 是实际该测试返回序列化，不是普通EXE实跑。
- DOM键序首红 `.runtime/g11-table-dom-keyorder-red.log`；绑定Native第二轮因同值input不触发React变化导致夹具仍saved，修为明确重挂载，不改产品放行。
- **最终DOM4/4、零skip，3377.2414ms**：`.runtime/g11-table-dom-native-final2.log`。包含实际Native序列化预览/已保存精确回读/非法确认owner拒；对象键序不同可过，12字段拒/模板改撤权/保存丢响应→精确缺失后再显式保存；scope-preview/迟到save/unmount；临时disabled保uncertain；缺列诊断可见禁保存。此DOM不是本人登录GUI或Canvas证明。
- TypeScript实际exit0：`.runtime/g11-table-ts.log`。workflow hard_errors=[]：`.runtime/g11-table-workflow-final.json`。固定D缓存、jobs1/stack8388608/testthreads1，参数数组taskArgs、真实LASTEXITCODE后finally恢复；Node2048单组concurrency1。

## 下一唯一纵向阶段

1. 启动先模型门禁、AGENTS、此收据/ADR；前台补修正值+理由/旧授权、语义不匹配拒等剩余合同；新来源其余消费者/备份恢复针对性验证。不要重复未改PDF v4领域/探针。
2. 真实可渲染PDF及PNG来源的完整字节/真页/词框金标到新表字段；明确冻结合成元数据与真实引擎证据层。
3. 新普通Release经app.ps1并核盘/actualtarget/EXE未运行；必要新Native/旧CSV回归与已获准guest真实窗口/保护收据。当前未build/GUI/provider外发；旧7525FEEF EXE/927B5AC9资源仅上一PDF产物，不能证明本代码。本阶段未新核正式四根metadata/25SHA，不能冒旧基线。
4. 表格区域/真实机构模板/持仓基金/舍入口径及OCR导入校准仍未完成；完成客户端再沿G24总目标，缺真实Endpoint/金融来源仅阻来源验收。

正式数据/凭据/设备不动；G01/G03新KeyP0、旧A禁复开/B不盲激活、G15首次GUI未证/schema5禁降级删表。禁四探针/清910凭据/生产根替换/分页/明文fallback/provider外发/connectedAndroidTest/reset/clean/缓存整树复制/全局记忆修改。阶段前context_gate，60%完成最小阶段不扩张，70%前紧凑交接。CURRENT/next等原字节以suffix保存，不覆盖历史事实。

唯一串行后继已创建并开始核验：`01a0fdd6-bc44-74c1-8d9d-4cc933cef82c`，同真实local checkout。创建前实时读原主线dispatchArguments并显式传model/thinking；创建后真实ID实核双方 `gpt-6.1-sol/high`、exit0且targetVerified=true；wait确认active/inProgress及启动核验commentary。前任只办文档交接，未再产品编码/测试/构建。后继启动仍须自身再实核，不保证未来设置。
