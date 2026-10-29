# GitHub 方案调研与采用边界

查阅日期：2026-09-02。服务于 [总控方案](../MASTER_CONTROL_PLAN.md)，本文件是研究依据，不独立改变产品、AI 或发布规则。

本次核查 **14 个公开仓库、39 个文件的许可证/说明/相关源码片段**。没有声称读完这些仓库，没有运行第三方项目、性能比较或实际金融接口。完整提交号、文件地址及已阅行范围见 [来源快照](GITHUB_SOURCE_SNAPSHOT_20260902.json)。以下“适合”“采用”是结合南枫智投约束作出的工程判断；上游能力及许可信息来自对应提交，之后可能变化。

## 1. 结论

没有一个仓库适合直接改名成为南枫智投。最值得参考的产品是 Wealthfolio，最有价值的金融语义和导入案例来自 Portfolio Performance。底层优先使用少量职责明确的库，AI 和同步只借鉴状态与接口设计，由本项目保持业务所有权。

本轮纳入总控方案的具体改进：收益率按计算范围识别资金流；数据库单一写入口；业务提交与同步 Outbox 原子一致；导入保留原始格式与逐行错误；数据库缺密钥拒绝打开；AI 重启恢复防止无依据重复付费；券商适配器只暴露只读能力。它们分别对应 MC-03/04/05/07/08/09。

## 2. 候选总表

提交日期是已阅分支 HEAD 的日期，**不是最新稳定版发布日期，也不是依赖锁定版本**。许可证栏是已阅根许可/包声明，实际引入前仍需核对所选发行版、子包和传递依赖。

| 编号 | 仓库与固定提交 | 提交 / 日期（UTC） | 已阅许可 | 当前处理 |
|---|---|---|---|---|
| GH-01 | [wealthfolio/wealthfolio](https://github.com/wealthfolio/wealthfolio/tree/d3056da2a9b19c4f8f05a47b9258178db88ed1d5) | d3056da2a9b1 / 2026-09-01 | AGPL-3.0 | 仅设计参考，独立实现 |
| GH-02 | [portfolio-performance/portfolio](https://github.com/portfolio-performance/portfolio/tree/fcf1d8bf6d4157cf0b45357a016cb2b876ea66cd) | fcf1d8bf6d41 / 2026-08-28 | EPL-1.0 | 金融语义和用例参考，不移植 Java |
| GH-03 | [tauri-apps/tauri](https://github.com/tauri-apps/tauri/tree/046a4da21c37ad8b959be7dfe607a181fb4cda21) | 046a4da21c37 / 2026-09-02 | Apache-2.0 OR MIT | 候选桌面基础 |
| GH-04 | [rusqlite/rusqlite](https://github.com/rusqlite/rusqlite/tree/a8f0a07bf65b28c05fa54b260d39707368ad9ed3) | a8f0a07bf65b / 2026-08-30 | MIT | 候选数据库访问库 |
| GH-05 | [paupino/rust-decimal](https://github.com/paupino/rust-decimal/tree/d4a9a8fd2ba6514a6111dabd0096e3294632f779) | d4a9a8fd2ba6 / 2026-08-25 | MIT | 候选定点十进制库 |
| GH-06 | [open-source-cooperative/keyring-rs](https://github.com/open-source-cooperative/keyring-rs/tree/d18b5c89a0a4e9192eebac82a508a1607378ea15) | d18b5c89a0a4 / 2026-08-29 | MIT OR Apache-2.0 | 生态参考；候选 keyring-core 加平台 store 需独立锁版本核验 |
| GH-07 | [tafia/calamine](https://github.com/tafia/calamine/tree/5c02e86e99ec5c1fb1dcc15e64c2bbaf19bff60d) | 5c02e86e99ec / 2026-08-26 | MIT | 候选表格读取库 |
| GH-08 | [BurntSushi/rust-csv](https://github.com/BurntSushi/rust-csv/tree/05612e87e6e92910d40d7214b70952b8434fef9b) | 05612e87e6e9 / 2026-08-04 | Unlicense OR MIT | 候选 CSV 读取库 |
| GH-09 | [langchain-ai/langgraph](https://github.com/langchain-ai/langgraph/tree/11ee185999b86bfea2d8c0e69cef9a5e37acf686) | 11ee185999b8 / 2026-08-28 | MIT | 仅状态恢复和人工中断设计参考 |
| GH-10 | [powersync-ja/powersync-js](https://github.com/powersync-ja/powersync-js/tree/08b125cf3d604c8a6087a562d154cae19bcff1f3) | 08b125cf3d60 / 2026-08-31 | Apache-2.0 | 仅同步接口参考，当前不引入 |
| GH-11 | [powersync-ja/powersync-service](https://github.com/powersync-ja/powersync-service/tree/3f28717cdf07a2f7c584a84148c6acfb372fa536) | 3f28717cdf07 / 2026-09-01 | FSL-1.1-ALv2 | 仅研究，当前不引入；每一版本满两年后的未来许可条款不能当当前 Apache |
| GH-12 | [wboayue/rust-ibapi](https://github.com/wboayue/rust-ibapi/tree/0f607d6dfa4e176f4cc48f67e99e30db110fca53) | 0f607d6dfa4e / 2026-09-02 | MIT | 后期只读接口候选 |
| GH-13 | [0xPlaygrounds/rig](https://github.com/0xPlaygrounds/rig/tree/931559ec007392ba15f4f4fd9548cbfd42c4d071) | 931559ec0073 / 2026-09-02 | MIT | Provider 接口参考，当前不引入框架 |
| GH-14 | [sqlcipher/sqlcipher](https://github.com/sqlcipher/sqlcipher/tree/63697beb0fafcb61faa7a3e6fd267036548ab11b) | 63697beb0faf / 2026-08-14 | BSD-3-Clause | 候选本地加密引擎；社区源码与商业二进制条款分开核验 |

## 3. 产品与金融核心：借鉴职责，独立实现

### GH-01 Wealthfolio

已阅 [产品说明](https://github.com/wealthfolio/wealthfolio/blob/d3056da2a9b19c4f8f05a47b9258178db88ed1d5/README.md)、[资金流分类源码](https://github.com/wealthfolio/wealthfolio/blob/d3056da2a9b19c4f8f05a47b9258178db88ed1d5/crates/core/src/portfolio/performance/flow_classifier.rs)、[写入事务源码](https://github.com/wealthfolio/wealthfolio/blob/d3056da2a9b19c4f8f05a47b9258178db88ed1d5/crates/storage-sqlite/src/db/write_actor.rs)、[持仓导入验证](https://github.com/wealthfolio/wealthfolio/blob/d3056da2a9b19c4f8f05a47b9258178db88ed1d5/crates/core/src/portfolio/snapshot/holdings_import_validation.rs) 和 [同步接口](https://github.com/wealthfolio/wealthfolio/blob/d3056da2a9b19c4f8f05a47b9258178db88ed1d5/crates/device-sync/src/engine/ports.rs)。

- 同一笔跨账户转账，在账户范围可以是外部现金流，在包含两端的组合范围是内部流；转出/转入关联未知时应保留未知。南枫智投将此写入收益率口径和测试，不用“转账”类型一刀切。
- 集中写入及事务内追加 Outbox 有明确代码依据。借鉴原子边界，具体是否需要独立写入 Actor 在负载验证后决定，不照搬它的 Diesel、队列容量或庞大服务文件。
- 持仓快照导入会校验日期、证券身份、数量、币种等；本项目保留该类预检，但快照不能替代交易真相源。
- 同步把存储、网络、凭据和游标分离，适合我们的端口边界；不采用它的完整云服务。
- 根许可证为 AGPL-3.0。本轮没有复制其代码、界面资产或测试夹具，不把它列为默认依赖。今后若要复用受许可约束的实现，先明确本项目分发方式并单独审核。

采用结果：MC-03、MC-04、MC-05、MC-09；验收 V02/V03/V10。

### GH-02 Portfolio Performance

已阅 [IRR 计算](https://github.com/portfolio-performance/portfolio/blob/fcf1d8bf6d4157cf0b45357a016cb2b876ea66cd/name.abuchen.portfolio/src/name/abuchen/portfolio/math/IRR.java)、[IRR 案例](https://github.com/portfolio-performance/portfolio/blob/fcf1d8bf6d4157cf0b45357a016cb2b876ea66cd/name.abuchen.portfolio.tests/src/name/abuchen/portfolio/math/IRRTest.java) 和 [IB Flex 导入](https://github.com/portfolio-performance/portfolio/blob/fcf1d8bf6d4157cf0b45357a016cb2b876ea66cd/name.abuchen.portfolio/src/name/abuchen/portfolio/datatransfer/ibflex/IBFlexStatementExtractor.java)。

- 借鉴不规则日期现金流、收敛困难等测试场景；测试期望值由南枫自己的独立口径重新确定，不抄测试就声称数学正确。
- Flex 按账户分别提取，处理币种、撤销记录及汇总行类型；XML 禁止外部实体/DOCTYPE 等措施值得纳入导入要求。
- 原实现含 double 运算与自己的成本语义，不作为本项目金额存储或默认移动加权成本的权威。
- EPL-1.0 项目；本轮只做设计研究，不移植 Java 桌面框架、解析器或夹具。

采用结果：MC-04、MC-05、MC-08；验收 V01/V02/V03。

## 4. 桌面与本地数据：基础库候选

### GH-03 Tauri

[工作区许可声明](https://github.com/tauri-apps/tauri/blob/046a4da21c37ad8b959be7dfe607a181fb4cda21/Cargo.toml)明确 Apache-2.0 OR MIT，GitHub API 的单个许可标签不完整。沿用 Bible 的 Tauri 2 + React/TypeScript 候选基线，不因存在示例就认定移动端能力已过关。Windows 打包、权限、文件、数据库和未来 Android OCR 仍需 V00 PoC。

### GH-04 rusqlite 与 GH-14 SQLCipher

[rusqlite 功能说明](https://github.com/rusqlite/rusqlite/blob/a8f0a07bf65b28c05fa54b260d39707368ad9ed3/README.md)包含 backup、bundled、sqlcipher 及 bundled-sqlcipher-vendored-openssl 等组合。需要按平台验证 SQLite 链接、加密后端、安装包和备份，不能同时拉入彼此冲突的 SQLite 构建。

[SQLCipher 兼容与密钥说明](https://github.com/sqlcipher/sqlcipher/blob/63697beb0fafcb61faa7a3e6fd267036548ab11b/README.md)明确：**不提供密钥时仍按普通 SQLite 工作**。所以“依赖了 SQLCipher”不等于“数据已加密”。南枫必须测试缺密钥/错误密钥拒绝读取、正确密钥恢复、敏感文件/备份同样受保护；仅检查文件头不足以证明整体加密完成。

社区源码 [许可证](https://github.com/sqlcipher/sqlcipher/blob/63697beb0fafcb61faa7a3e6fd267036548ab11b/LICENSE.md)为 BSD 风格许可；商业安装包、试用二进制与社区源码分开处理，不能据开源许可推定任何下载包都可分发。[官方许可说明](https://www.zetetic.net/sqlcipher/license/)。

采用结果：MC-03、MC-09；验收 V00/V03。

### GH-05 rust_decimal

[数值与序列化说明](https://github.com/paupino/rust-decimal/blob/d4a9a8fd2ba6514a6111dabd0096e3294632f779/README.md)支持字符串序列化，但精度有上限，约 28 位有效十进制数字。候选方案：Rust 负责正式金融计算，IPC/JSON 用规范十进制字符串，SQLite 使用受控表示，界面只格式化。乘除、溢出、币种精度和舍入需独立测试。不能通过“先转 JS Number 再转 Decimal”恢复已经丢失的精度。

该库不能自动解决 IRR 多根、无根、日期口径等问题；非线性求解另定算法、容差和失败状态。

采用结果：MC-04；验收 V00/V01/V07。

### GH-06 Keyring 生态

[当前生态说明](https://github.com/open-source-cooperative/keyring-rs/blob/d18b5c89a0a4e9192eebac82a508a1607378ea15/README.md)建议需要完整能力的应用直接选择 keyring-core 及所需平台 store，避免为了 CLI 示例引入全部存储实现；API 与平台库已经分拆。这里核查的是入口仓库，**尚未核查各候选子库所选版本及依赖树**。

本项目定义自己的 CredentialStore，Windows 先验证系统凭据存储，Android Keystore 后续验证。上游跨平台 GUI 的移动端 beta 不能当作南枫的设备验收。API Key、数据库密钥和同步密钥分开管理；账户切换不能串用引用。

采用结果：MC-09；验收 V00/V10。

### GH-07 calamine 与 GH-08 csv

[calamine 格式范围](https://github.com/tafia/calamine/blob/5c02e86e99ec5c1fb1dcc15e64c2bbaf19bff60d/README.md)和 [单元格类型](https://github.com/tafia/calamine/blob/5c02e86e99ec5c1fb1dcc15e64c2bbaf19bff60d/src/datatype.rs)显示数值单元格可能以 f64 表示。它是表格读取器，不是金融事实确认器。保留原文件、单元格地址、格式/单位及解析说明，日期和货币做领域校验，含公式/缓存值不能直接视为官方成交数据。

[csv 读取示例](https://github.com/BurntSushi/rust-csv/blob/05612e87e6e92910d40d7214b70952b8434fef9b/README.md)支持按记录和 Serde 读取。优先保留文本再按字段转 Decimal，明确编码、分隔符、引号、千分位、空值和错误行。只在用户确认的候选集上提交账本，不让解析器直写正式仓位。

采用结果：MC-05；验收 V03/V05。

## 5. AI：借鉴恢复机制，不引入平级代理竞争

### GH-09 LangGraph

[interrupt 的实现与说明](https://github.com/langchain-ai/langgraph/blob/11ee185999b86bfea2d8c0e69cef9a5e37acf686/libs/langgraph/langgraph/types.py)851–871 行指出，人工中断需要 checkpointer，恢复时从节点开头重新执行。这个事实直接影响付费外部调用：模型调用放在会重新执行的节点里，可能重复产生费用或副作用。

本项目采用持久化阶段、人工确认、attempt ID、输入快照、结果恢复的设计；不为桌面应用新增 Python/LangGraph 服务。已持久化成功结果可以复用；调用完成但本地尚未记录的崩溃窗口只能标记结果未知，查询供应商或让用户选择重试，不能保证第三方接口“恰好一次”。

采用结果：MC-07；验收 V08。

### GH-13 Rig

[框架边界](https://github.com/0xPlaygrounds/rig/blob/931559ec007392ba15f4f4fd9548cbfd42c4d071/README.md)和 [DeepSeek Adapter](https://github.com/0xPlaygrounds/rig/blob/931559ec007392ba15f4f4fd9548cbfd42c4d071/crates/rig-core/src/providers/deepseek.rs)可参考强类型请求/响应、供应商差异、缓存命中/未命中用量归一化。上游说明仍有破坏性变更。

本项目暂不引入 Rig 的 Agent 编排：App 自己拥有用户确定的模型角色、预算、正式写入门禁。若将来某适配模块确实减少维护且不削弱这些边界，单独提交选型记录。README 中的示例型号不是本项目模型目录，不据此替换用户指定模型。

采用结果：MC-07；验收 V08。

## 6. 同步与券商：验证之后再接

### GH-10 / GH-11 PowerSync

[客户端连接器](https://github.com/powersync-ja/powersync-js/blob/08b125cf3d604c8a6087a562d154cae19bcff1f3/packages/common/src/client/connection/PowerSyncBackendConnector.ts)把认证和业务上传分开，上传错误可重试。这启发我们的“至少一次传输 + 幂等应用”，不能把网络重试当作数据库交易的自动安全重放。

客户端 SDK 根许可 Apache-2.0；[服务端许可](https://github.com/powersync-ja/powersync-service/blob/3f28717cdf07a2f7c584a84148c6acfb372fa536/LICENSE)是 FSL-1.1-ALv2，包含当期用途限制和版本满两年后的未来许可安排，不能写成整套当前都是 Apache-2.0。[服务端部署说明](https://github.com/powersync-ja/powersync-service/blob/3f28717cdf07a2f7c584a84148c6acfb372fa536/README.md)还涉及特定后端和服务部署；本次没有验证与 Bible 的 Cloudflare/D1、客户端密文、冲突人工处理能直接匹配。

决定：当前不引入 SDK/服务，只借鉴上传边界和游标恢复。业务事件与同步信封分开，账本/Thesis 冲突不得静默覆盖。

采用结果：MC-09；验收 V10。

### GH-12 rust-ibapi

[连接与能力说明](https://github.com/wboayue/rust-ibapi/blob/0f607d6dfa4e176f4cc48f67e99e30db110fca53/README.md)面向 TWS/IB Gateway，包含交易能力；[账户查询接口](https://github.com/wboayue/rust-ibapi/blob/0f607d6dfa4e176f4cc48f67e99e30db110fca53/src/accounts/async.rs)提供 positions、account_summary 等只读查询。它不是无需会话的历史流水服务，也不意味着行情权限、历史覆盖或中文账户报表都已解决。

候选方案：先以官方导出/Flex 文件验证数据语义；API PoC 另核实会话、只读配置、历史范围、许可和断线恢复。App 只暴露明确白名单的查询契约，禁用下单与撤改单能力；如果不能建立可验证的只读边界，就保持文件导入路径。

采用结果：MC-08；验收 V00/V04。

## 7. 采用前的统一证据要求

1. 指定解决的问题、对应 MC 条款和唯一负责模块；没有具体收益就不增加依赖。
2. 选择发布版本/提交，记录许可文件、传递依赖、平台支持与维护状态；本报告 HEAD 不能直接替代锁文件。
3. 在隔离样本上验证最小业务闭环和失败恢复；账户、API、云资源接入按用户授权执行。
4. 若复制代码/资产/夹具，记录原始来源、许可义务、修改范围和分发安排；本轮没有复制。
5. 用本项目的独立金融口径和验收判断，不把上游测试绿色、星数、项目活跃度当作业务正确证明。

研究没有改变开发顺序。当前可执行的下一步仍是 V00 工程 PoC 计划；实际编码待用户下达开发指令。
