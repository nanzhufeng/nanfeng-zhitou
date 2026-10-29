# V04 原币终端与本地行情证据验收

2026-09-09；MC-08/MC-12 V04/MC-13、Bible08；ADR-061。单主代理。仅本机合成身份、已导入合成Flex交易和本地行情协议文件，不代表真实券商账号或完整V04验收。

## 用户结果与实现

身份工作区新增统一账户与市场视图：选择账户，读取现金、已确认交易数、原币数量/成本；本地报价与市场状态证据提供时点、采集时间、来源、原始SHA和覆盖程度，满足质量与时效条件后显示只读估算市值。官方账户值/购买力/跨币汇总仍Unknown；没有成交、调账或下单路径。

金融事实继续使用ledger_workflow/FileFlow的统一导入预览、确认和来源回执。financial_terminal仅组合已有Snapshot与market_intake::archive_input/inspect，精确Decimal无损乘法产生估算。仅Estimate/声明官方实时或延迟且未阻断的有效观察可参与估算，Stale/Conflict/Unknown/缺失/停牌/休市均不输出估算。即使质量声明官方，外部来源仍未验证，界面不将估算升级为官方账户值。

financial catalog v11复用现有market_intake事实SQL，保存实际输入与失败原文；不激活无消费者缓存或官方报价表。原始输入静态加密，恢复审计检查所有权/原始重解析/哈希，当前入口只接受input事实；active事实指纹包含非空行情证据，空表保留先前指纹兼容。恢复只读入口允许Terminal读取而禁止MarketFile归档。

连接器声明直接读取已有core capability。IBKR只保留既有同结构合成导出/Flex验证与文件回执，不声称真实登录、官方实时或全格式。东方财富文件/行情均Declared且未验证。本地JSON是应用审阅协议，不冒充供应商原始响应。

## 验证

- storage identity_workspace_contract：6 passed。新增终端契约：缺失与无市场状态Unknown、session证据后partial估算240、现金799/交易1保持、过期不可估值、原始证据备份恢复/重开、失败原文保留并阻断。
- native --lib：20 passed。新增真实Runtime请求合同验证身份主库读取、官方值Unknown、恢复只读允许查看且拒绝行情归档。既有active切换与恢复合同一起通过。
- TypeScript/Vite和固定Windows EXE构建通过；链接器仅输出import library生成信息。
- Bible53/53 SHA一致、git diff --check通过。context_gate运行失败仍因全局审计脚本缺失，未修改全局环境。
- 首次测试因缺市场状态而得到Unknown，修正测试补充显式session，未绕过共享日历门禁。首次UI定位因文件类型缺明确可访问名称失败，补aria-label后完整重跑通过。

## 真实Windows合成验收

实际WebView2中选择本地quote.json、填写来源/时间覆盖/本地展示权限并归档；无市场状态时Unknown；选择session.json后AAPL数量2、成本201USD、估算240USD且官方Unknown；覆盖partial。将最大年龄设0后Stale且估算Unknown。对另一个证券归档坏文件，显示失败证据和失败/Unknown。关闭重开后证据与有效报价估值保留，读取原始文件回执成功。

旧账户现金1093USD/799USD/6995HKD及交易数不变。行情原文均为本机合成，无真实CSV/API账号或联网行情。测试服务/应用仅按自有PID关闭，未删除历史与数据。

本地证据：`.runtime/validation/terminal-market/result.json`、`estimate.png`、`storage-test.log`、`native-test.log`、`build.log`、`ui-run.log`。最终EXE SHA-256：`88ef7512fefda42372dfea4b1a2ddb85f89c5d56ed97796dc00ee2db3e1cd70a`。

## 后续边界

当时失败证据按既有market_intake策略保留并阻断该证券；后续ADR-062已完成精确输入追加排除/保留审阅，见[V04审阅验收](V04_MARKET_REVIEW_VALIDATION.md)，仍不删除或静默忽略失败输入。自动刷新、来源授权、真实东方财富适配、官方账户快照、跨币总值和完整终端仍未实现。当前用户明确输入UTC偏移及证据日期，不用本机日期推断市场开闭。

本增量不关闭V04或V00–V10任一完整阶段，未发布、未接真实账户、未自动调账/下单、未使用Android设备。
