# 身份文件到原币账本、现金核对与隔离恢复验收

2026-09-09；ADR-058。负责人为当前单主代理。对应 MC-03/04/09/12/13；本次增量不关闭 V00–V10 任一完整阶段、不缩减总控方案。

## 已实现

真实身份入口继续逐请求核验 key/access_id。实际证券显式 MIC/类别/时区/有效起点，账户支持 USD/HKD/CNY/EUR/JPY/GBP/CAD/AUD/SGD 原币，分别记账，不制造 FX 合计。文件原文与解析策略保存在身份加密库；预览、取消、逐行决定、整文件确认、持久回执和来源审计复用原金融事实。恢复材料显式显示在密码输入框，不写明文旁存文件。

两个版本清楚区分：南枫规范交换格式不是券商原生格式；IBKR Trade Confirmation Flex 适配按[官方字段配置](https://www.ibkrguides.com/reportingreference/reportguide/trade%20confirmation%20configuration.htm)构造合成文件，支持本次字段集合、列顺序变化及引用字段，不宣称所有 IBKR 活动报表兼容。来源交易所经人工映射到领域 MIC，STK 的具体分类仍由用户明确确认。

## 行为证据

- storage identity_workspace_contract：4 项通过，包括新双原币文件预览零交易、取消失效、缺组拒绝、确认幂等、来源可读、仅加密备份文件、隔离恢复视图完全相等，以及既有身份隔离/创建恢复合同。
- import_batches_contract：7 项通过，含新增事务中途失败测试：两组交易已经写入后，在实际 financial_trade_sources 插入一条链接，再主动失败；交易、批次提交和来源链接全部回滚，原命令可成功重试。缺组预检查不冒充此回滚证据。原重复、近似重复、错误行、缓存/原文合同也运行。
- securities_contract：5 项通过；engineering_ledger_contract：7 项通过，含既有进程租约/响应丢失恢复与原金融黄金值。
- core CSV 引号/多节/原始行号 1 项；原生 broker_adapter 1 项，覆盖可变表头、引用逗号/换行、来源账户、符号转换、明确时间、缺失交收日/账户与不支持资产。

## 真实 Windows 用户路径

本机 Better Auth + 原生 Tauri/WebView2，通过实际登录控件和文件输入选择 synthetic Flex 文件。两次早期 QA 脚本定位失败（相对 locator 与隐藏 option 等待）没有产品失败；修正定位后接着已有预览执行，没有重复创建账户。

- 建立文件验收 USD 期初1000、HKD期初10000；文件 U_SYN 含 AAPL/NASDAQ 与 0700/HKEX，人工确认 XNAS/XHKG、Stock 与有效起点。确认前两账户零交易。
- AAPL买入2×100，佣金1；0700买入10×300，佣金5。确认后分别现金799 USD、6995 HKD，各一条交易和一条已验证来源说明。
- UI现金核对799→matched、800→difference、空余额→unknown。仅现金数值比较，不证明报表完整。
- UI创建加密备份、显式取出隐藏材料、恢复到新隔离目录；界面显示已恢复，活跃库不替换。截图已检查，输入及提示可见。
- 原生 IPC 再归档相同原文、逐行判定duplicate并明确skip，零新增；注销后旧文件访问拒绝。
- 停服务、终止并重启原生进程，明确离线进入后只读文件回执与来源；799/6995保持，旧Alice账户1093保持。Bob与旧工程库未改写。

本机证据在 `.runtime/validation/identity-files/`：ui.json、edges.json、offline.json、restored.png、storage-tests.log、engineering-tests.log。原始测试凭据不进入文档/提交。最终 EXE（固定当前验收程序）SHA-256：`81e1149e36b85faecc29050055fe8f2b362cd7469e8d1953c971941c03c6c332`。最终二进制已再次离线启动并只读验证两新账户/旧Alice余额与所有来源回执。TS/Vite、离线Windows构建、Clippy（无诊断）、fmt、diff检查通过；构建仅输出MSVC生成import库的linker提示。Bible53文件SHA-256均与清单一致，变更文件凭据模式扫描无命中。

## 限制与后续

未使用真实用户 CSV/真实证券账户；未完成原生券商通用报表、公司行为、跨币费用、DST推断、完整来源持仓对账或跨进程任意备份导入UI。单文件上限2MiB/1024记录，未知格式拒绝。完整 V00–V10、生产身份邮件和跨平台范围继续保留。全局 context_gate 仍缺 codex_thread_token_audit.py，未宣称通过。
