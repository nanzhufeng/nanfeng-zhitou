# 南枫智投｜IBKR 自动结单与数据归档方案

> 开发规格 v1.0｜2026-09-29

## 1. 架构结论

采用双轨：**Flex Web Service 负责结构化数据，IBKR 官方 PDF
负责凭证归档**。CSV/Flex 用于计算，PDF
用于核对；原始文件永久保留，解析数据必须可重建。

底层定义通用 `BrokerProvider`，IBKR 只是第一个
Provider，未来接富途、长桥等时不重写投资分析层。

## 2. 数据目录

``` text
data/brokers/ibkr/
├── raw/YYYY/YYYY-MM/
│   ├── activity.csv
│   ├── activity.sha256
│   └── metadata.json
├── statements/YYYY/IBKR-YYYY-MM.pdf
├── parsed/
├── logs/sync/
└── config/ibkr.json
```

`raw/`、`statements/`、`parsed/`、`logs/` 全部加入
`.gitignore`，不得上传 GitHub。

## 3. Token 安全

Flex Token 禁止进入普通 JSON、LocalStorage、日志、Git、普通备份。
Windows 使用 Credential Manager/DPAPI，macOS 使用 Keychain。抽象
`SecretStore.get/set/delete/exists`，业务层只通过
`secretStore.get("ibkr.flex.token")` 读取。Query ID 可以普通保存。

## 4. 设置入口

`设置 → 数据与同步 → 券商数据 → Interactive Brokers`

顶部状态卡显示：连接状态、最近同步、数据截至月份、下次同步时间、异常原因。

设置项： - `[ON/OFF] 启用 IBKR 数据接入`：默认
OFF；关闭只停止请求，不删除 Token/历史数据。 -
`[ON/OFF] 自动同步月度数据`：配置完成后默认 ON。 - Access
Token：只显示掩码，提供"修改/删除"，禁止显示完整 Token。 - Query
ID：可编辑。 - `[测试连接]`：执行 SendRequest → ReferenceCode →
GetStatement → 格式/账户校验。 - `[立即同步]` - `[补齐历史数据]` -
`[ON] 保存官方 PDF`：默认 ON。 - `[OFF] 邮件自动归档 PDF`：Phase 2
再启用。 - `[ON] 同步失败通知` - `[ON] Token 到期提醒`

## 5. 自动同步

默认每月 6 日 10:00 开始检查上月数据。不要假设 6 日一定生成。

建议重试窗口：

``` text
6日 10:00 / 22:00
7日 10:00 / 22:00
...
10日 10:00 / 22:00
```

成功一次后停止本月重试。

请求日期必须显式计算：

``` text
fromDate = 上月1日
toDate   = 上月最后一天
```

不要只依赖 Flex 模板里的 Last Month，这样才能补历史和精确重跑。

## 6. Flex Query 内容

至少包含： - Account Information / Base Currency - Beginning NAV /
Ending NAV - Cash Report - Trades：Symbol、Asset
Category、Currency、Date/Time、Buy/Sell、Quantity、Trade
Price、Proceeds、Commission、Realized P/L、Conid、稳定交易 ID - Open
Positions：Quantity、Cost Basis、Mark Price、Position Value、Unrealized
P/L - Dividends - Withholding Tax - Interest - Fees - Deposits &
Withdrawals - Corporate Actions - FX

首次启用必须用同月份官方 Activity Statement 做一次人工对账，确认 Flex
模板没有漏关键章节。

## 7. 原始数据原则

`activity.csv` 是 Source of
Truth：禁止覆盖、人工修改、格式化或重新排序。下载后立即生成 SHA-256。

同月份重新下载而 Hash 不同，保存 `activity.v2.csv`，metadata 标记
`source_changed=true`，禁止静默覆盖。

metadata 保存
broker、period、downloaded_at、query_id、flex_version、sha256、parse_version、status；**绝不保存
Token**。

## 8. 标准化层

业务层禁止直接依赖 IBKR CSV：

``` text
IBKR CSV → IBKR Adapter → Normalized Broker Schema → Portfolio Engine
```

标准对象至少包括
Trade、Position、CashFlow、Dividend、Fee、Interest、CorporateAction、NAVSnapshot。未来其他券商只增加
Adapter。

## 9. 幂等与去重

优先唯一键： `broker + account + recordType + IBKR sourceId`

没有稳定 ID 才用日期、Symbol、数量、价格、金额等生成 hash。数据库必须
UPSERT。重复同步同月份不得产生重复交易、分红或费用。

## 10. 状态机

``` text
IDLE
REQUESTING
GENERATING
DOWNLOADING
VERIFYING
PARSING
COMPLETED
RETRY_WAIT
FAILED
AUTH_REQUIRED
VALIDATION_FAILED
```

UI 必须显示具体阶段和具体错误，不能只有"同步失败"。

## 11. API 与错误处理

固定使用 Flex Web Service v3。

``` text
SendRequest → ReferenceCode → GetStatement → 校验 → 保存 → 解析
```

生成中采用退避：2s → 5s → 10s → 20s → 40s，禁止高频轮询。

错误分类： 1. Timeout/5xx/仍在生成：自动重试。 2. Token 失效/Query ID
无效：进入 `AUTH_REQUIRED`，停止无意义重试。 3.
月份错误、账户不符、空文件、Schema 缺失、解析失败：保留
Raw，但禁止写入正式投资数据库，进入 `VALIDATION_FAILED`。

## 12. 校验

每次同步至少验证： - 数据日期属于请求月份； - Account ID
属于已绑定账户； - 文件非空； - 必要 Schema 存在； - 关键数值可解析； -
同月份文件进行 Hash 比较。

解析失败绝不删除原始文件。

## 13. PDF 归档

Phase
1：`导入 PDF → 识别 Account/Statement Period → statements/YYYY/IBKR-YYYY-MM.pdf`。

Phase 2：用户在 IBKR 开启 Monthly Activity Statement 的 Email with
Attachment，并明确授权邮箱后，南枫智投只识别符合严格规则的 IBKR
官方邮件和 PDF 附件。禁止自动点击邮件链接，禁止保存 IBKR 密码。

月度完整度： - CSV + PDF：`✓ 双源完整` - 只有
Flex：`● 数据完整 / PDF 缺失` - 只有
PDF：`● 官方结单已保存 / 结构化数据缺失` - 都没有：`○ 未归档`

## 14. 数据归档 UI

入口：`投资账户 → IBKR → 数据归档`

按年月显示完整度。点击月份显示 Flex 下载/校验/解析状态、PDF
状态、下载时间、Hash、Parser 版本，并提供"查看数据 / 打开 PDF /
重新同步"。

增加"数据健康"页：连接状态、Token、Query ID、最近结构化数据、最近
PDF、缺失月份、解析异常、下次同步。

## 15. Token 到期

保存 `expiresAt`（Token 本体仍只进 SecretStore），在到期前 30 天、7
天、1 天提醒。新 Token 必须先测试连接成功，再替换旧 Token。

## 16. 日志与备份

日志允许：请求时间、Query ID、HTTP 状态、必要
ReferenceCode、Hash、解析数量、错误码。 禁止：完整
Token、密码、2FA、完整结单正文、无必要的完整账户号。账户号 UI 默认脱敏。

必须备份 `raw/`、`statements/`、metadata；`parsed/` 可重建。Token
默认不进入普通备份。

设置导出只能保存 `enabled/queryId/autoSync/tokenConfigured`，绝不包含
Token。新机器恢复后要求重新输入 Token。

## 17. 推荐默认值

``` text
IBKR 数据接入          配置完成后 ON
自动同步               ON
每月开始检查           6日 10:00
失败自动重试           ON
重试截止               10日
保存原始 Flex          ON（不可关闭）
解析并入库             ON
保存官方 PDF           ON
邮件自动归档 PDF        OFF（Phase 2）
同步完成通知           OFF
同步失败通知           ON
Token 到期提醒         ON
```

## 18. 首次配置向导

1.  明确只使用 Flex，不需要 IBKR 密码和 2FA。
2.  引导创建 Activity Flex Query。
3.  展示推荐字段。
4.  填 Query ID。
5.  输入 Flex Token。
6.  填/确认 Token 到期日。
7.  测试连接。
8.  下载最近完整月份。
9.  校验并解析。
10. 导入同月份官方 PDF。
11. 首次对账通过后标记配置完成。

## 19. 开发顺序

**Phase 1 核心**：BrokerProvider → SecretStore → Flex v3 Client →
测试连接 → 手动同步月份 → Raw+Hash+metadata → Adapter → Normalized
Schema → 幂等入库 → 归档 UI → PDF 手动导入。

**Phase 2 自动化**：Scheduler → 6---10 日重试 → Token 到期提醒 →
数据健康 → 历史补齐 → 失败通知。

**Phase 3 增强**：经授权的 PDF 邮件归档 → Flex/PDF 自动对账 → 多 IBKR
账户 → 多券商。

不要第一版一起做完。先确保"手动同步一个月份 → Raw → 校验 → 解析 →
幂等入库"整条链路完全正确，再加 Scheduler。

## 20. 验收标准

-   Token 不出现在日志、Git、普通设置导出、UI 明文。
-   不保存 IBKR 用户名、密码或 2FA。
-   同月份同步两次不产生重复数据。
-   Parser 升级后可从 Raw 完整重建。
-   下载失败不破坏上一份有效数据。
-   月份/账户/Schema 不正确时禁止入库。
-   自动同步关闭后没有后台 IBKR 请求。
-   Token 失效后停止无意义请求并明确提示。
-   IBKR 字段变化限制在 Adapter 层，上层 Portfolio Engine 不直接依赖
    CSV。

## 21. 官方接口约束

截至 2026-09-29，IBKR 官方文档确认： - Flex Web Service 可通过 HTTPS
获取预配置 Flex Query，运行时不需要再次登录 Client Portal。 - Token
可设置 6 小时至 1 年有效期，并可选择限制来源 IP。 - 使用 SendRequest
生成报表并取得 ReferenceCode，再用 GetStatement 获取报表。 - 官方建议
Flex Web Service 使用 v3。 - SendRequest 有 1 req/s、每 Token 最多 10
req/min 的限制。 - Client Portal 支持 Monthly Activity Statement 的
Email with Attachment。

因此本方案不做网页自动登录，不保存 IBKR 登录凭证，也不通过模拟浏览器绕过
2FA。
