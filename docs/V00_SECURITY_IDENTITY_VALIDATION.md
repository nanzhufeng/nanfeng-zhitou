# V00 证券与上市身份合同

日期：2026-09-03。基于 1ef17f6，对应 MC-03/04/09/12/13、D-06、ADR-020。完成本地证据目录内的最小 Instrument/Listing 身份及恢复合同；不据此关闭 V00、V01 或全部 D-06。

后续 ADR-021 已增加现金计算输入与引用审计，安装计算表的库使用数据4/审计4，原v2/v3仍保留兼容。见 [现金计算验证](V00_CASH_CALCULATION_VALIDATION.md)；以下84项和2b37b291产物为本证券身份增量的历史证据。

## 本轮结果

新增 `core::securities` 为领域规则所有者，`storage::securities` 为 SQLCipher 持久化适配器。目录、证据、证券、上市线、代码版本与候选复核具有明确引用关系，不从证券名称、代码或账户归属猜测统一证券。没有新依赖、行情抓取、真实证券/账户导入、持仓计算或产品页面。

| 对象 | 当前保证 | 明确边界 |
|---|---|---|
| LocalCatalog | 本地稳定 ID、不可变名称；SQL authority 固定 local_evidence | 不是认证用户、账户或全局证券主库 |
| IdentityEvidence | 来源、自然键、来源版本、原始字节、记录时间；内容及来源键不可覆盖，读回验证 SHA-256 | 摘要不是来源签名，不证明材料正确 |
| Instrument | 目录内稳定不可变 ID，类型、名称及来源固定；同名证券可以独立存在 | 暂不具备 Company、ISIN/FIGI 登记和元数据纠错流程 |
| Listing | 独立 ID，固定 Instrument、交易场所 MIC 形状、交易币种、时区标签；变更代码生成新版本 | 场所与币种只校验代码形状；时区未核验 IANA 库，也未进行交易日换算 |
| SymbolPeriod | 代码有效期采用 UTC 毫秒半开区间；同目录/场所/币种/精确代码不得重叠归属两个 Listing | 保留原代码大小写，不擅自归一化；不承诺覆盖停牌、退市、公司行动和所有市场代码规则 |
| MappingVersion | 待确认提案含来源/置信度；人工确认、拒绝、撤销均追加版本 | 人工 reviewer 是本地记录 ID，尚未绑定已认证主体；确认关系不会合并证券、换算 ADR 或改写持仓 |

A/H 可能属于同一发行人，ADR 可能关联基础证券，基金份额可能存在份额关系；这些都是需要证据和明确决定的候选，不代表同一经济证券。高置信度仍生成 pending，允许 pending→confirmed/rejected、confirmed→revoked；没有自动确认、自动合并或反向恢复被撤销决定的路径。替代提案需要新的来源记录/版本及新提案，不改旧决定。

Instrument/Listing 不引用 owner-scoped CurrencyRegistry 来声明市场真值。Listing.currency 只是来源记录的交易币种标签；账户币种启停不会改变证券身份。未来跨目录对齐或正式主库需另行设计，不使用名称/代码相同自动合并。

## 发布与历史

`save_listing` 在一个 IMMEDIATE 事务中先通过领域校验，再写不可变 Listing 头、版本、完整代码时间线，最后写 `listing_commits` 封口。封口记录保存期数、规范化时间线 SHA 和单调提交顺序。SQL 约束检查连续版本、非重叠时间线以及其他当前上市线的代码冲突；已封口版本不可追加子区间。

所有身份表禁止 UPDATE/DELETE，也用 BEFORE INSERT 阻止 INSERT OR REPLACE 重写旧键；来源自然键和对称候选键另有去重。外键保持目录内完整引用；确认必须有非空 reviewer/理由/时间，SQLite CHECK 对 NULL 的宽松行为已显式封堵。直接 SQL 可以留下未封口的错误数据，但读入口会失败，不能悄悄呈现上个版本。没有自动修复或删除这种数据的产品流程。

读取按实际封口顺序重放 Listing 版本，不能按 Listing ID 或记录时钟排序：某代码先从高 ID 证券退出，再分配给低 ID 证券，必须按发布顺序才能重现合法历史。旧完整版本继续可查。记录时钟是来源元数据，不充当跨时钟全局顺序；当前没有“按任意历史时点查询整个目录”的正式接口。

所有读写入口复用同一领域规则；精确重试不插新行，冲突的同 ID/版本拒绝。当前实现每次写入会重放目录，适合此阶段的小规模正确性合同，尚无大证券库性能证据。

## 恢复与版本兼容

`audit_cash_store` 沿用唯一全库读快照，加入本地目录、原始证据、Instrument、按发布顺序的 Listing 全版本、映射提案及人工决定全历史。对外结果仅包含版本、计数和整体事实 SHA；原字节/标识/理由等参与指纹，不在审计 DTO 中输出。派生现金 heads、新恢复库身份和平台密钥仍不影响事实指纹。

| 实际领域数据 | 备份 data_version / 审计版本 | 当前行为 |
|---|---|---|
| 账户币种及现金，不安装身份目录 | 2 / 2 | 保留原现金 v2 指纹；恢复不虚构空身份目录 |
| 安装身份目录，即使目录暂时为空 | 3 / 3 | 必须核对身份数据及全部版本；源与目标指纹一致后发布 |
| 数据契约与实际审计版本不相配 | 任意错配 | 拒绝；含身份库不能标成 v2，v2 库不能仅改包头冒充 v3 |
| 现金 v1、未知版本或算法非 1 | 不支持 | 拒绝，保留旧材料和兼容读取器，不自动映射旧字符串身份 |

通用恢复容器仍为 NFZBKP01，事件格式仍为 1；没有改写旧迁移片段或现有工程 catalog。新身份 SQL 仅在合成临时库显式安装：身份单领域合同使用自己的版本 1 catalog；现金综合合同在原 events/accounts 后追加独立版本 3。这里的版本号属于各自 catalog，不能复制到既有 Windows/Android 工程库。

恢复源校验通过也不能放松目标门禁。测试将恢复候选中的人工复核理由改为另一合法值，保留原 Schema 和相同计数：新指纹不同，目标没有 initialized/head，普通 open 拒绝，源仍完整。这个合同验证一致性，不证明源材料或人工决定的真实性。

## 执行证据

本轮新增 11 项测试：core 4、SQLCipher 5、Windows 独立进程 1、旧 v2 恢复兼容 1；扩展既有恢复合同检查证券指纹及同计数身份历史变化。全工作区 **84 项通过，0 失败、0 忽略、0 过滤**；Clippy `-D warnings`、fmt、TypeScript、Vite 和 Windows EXE 构建通过。

红灯记录包括初始 core/storage API 缺失、存储行数类型编译错误；直接 SQL 冲突测试曾因读取已脱敏的 VaultError Display 而误判，改为仅在合成测试中核对底层异常后，确认实际触发 `ambiguous listing code`。不把静态 SQL 或错误类型检查当作业务验收。

| 独立进程场景 | 实际结果 |
|---|---|
| Listing 版本/区间已写、尚未封口时退出 71 | 新进程读回原指纹，没有未完成版本残留 |
| `save_listing` 提交后、未回执退出 72 | 新进程读回新增完整版本，精确重试不重复 |
| 人工撤销写入事务内退出 74 | 决定及历史一起回滚 |
| `save_mapping` 提交后退出 73 | 撤销版本保留，原 Instrument 不合并、不改写 |
| 原本测试源平台密钥被移除后恢复；发布后退出 43 | 含身份目录的 v3 包恢复/重开指纹一致，原包和原源文件不变 |

测试只创建新的 TempDir 和随机测试平台凭据，凭据只按本次 ID 清理；没有枚举旧密钥。原工程库 **7** 文件、恢复工程样本 **13** 文件、Bible **53** 原文均保持原 SHA-256；App 路径变更数 0，旧 events.sql 变更数 0。

最终 EXE：`target/debug/nanfeng-zhitou.exe`，SHA-256 `2b37b291a2d896843e0e45676401db4b5152fe07b98154196e922cb36730546b`。本轮未启动 GUI、Android/AVD 或任何真实数据/API 流程。既有恢复 GUI 证据仍属于 1bef3115 产物。MSVC 中文“正在创建库”链接 stdout 提示已记录，构建退出 0。

关键日志位于被忽略的 `.runtime/`：`securities-red.log`、`securities-sql-red.log`、`securities-sql-first.log`、`securities-sql-diagnostic.log`、`securities-sql-green.log`、`securities-process-first.log`、`securities-full-tests-final.log`、`securities-clippy-final.log`、`securities-frontend-check.log`、`securities-build-final.log`、`securities-verification-final.json`。阶段 context_gate 再次因全局缺少 `codex_thread_token_audit.py` 失败，不能据此报告实际上下文占比；未修改全局工具或记忆。

## 后续与回退

D-06 后续仍需 Company/发行人、外部识别码的来源治理、上市状态与业务日期、正式导入候选、人工认证与审阅、账户交易对 Listing 的版本引用，以及含真实规模的性能与平台验证。持仓、估值、行情、基金份额换算均未由本轮实现。

回退代码不删除或迁移任何既有文件。新数据 v3 必须保留能识别身份历史的读取器和对应恢复材料；不能用只懂 v2 的程序静默忽略新表。当前仅存在本轮临时合成合同数据，未将现有工程样本转换为证券库。通知发送与 ECB 分支继续保持先前自动审批暂停状态。
