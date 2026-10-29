# 06｜行情、证券主数据与公司行为

## 1. Market Data Gateway

业务层只能请求内部标准化能力：

```text
get_quote(instrument_id)
get_price_history(instrument_id, range)
get_fx_rate(base, quote, as_of)
get_fund_nav(fund_id, as_of)
get_corporate_actions(instrument_id, range)
```

具体 IBKR、交易所、第三方行情、基金净值网站或手动导入均通过 `MarketDataProvider` Adapter。不得在持仓页面直接调用某个网站 SDK。

## 2. 数据源 Registry

每个数据源记录：

- 名称、Provider、市场覆盖
- 数据类型：quote/history/fx/nav/fundamentals/corporate_action
- 更新频率、官方延迟、时区
- 价格、限流、SLA（如有）
- ToS 与个人/商业使用限制
- 可信等级和当前健康状态
- 字段语义版本和最后契约测试时间

免费源无 SLA，不能被描述为“永久可靠”。

## 3. PriceObservation

建议字段：

- instrument/listing
- open/high/low/close/volume
- currency
- interval（tick/1m/daily 等）
- effective_at / recorded_at
- source_id
- raw_unadjusted_price
- adjustment_factor_version
- quality_status

第一阶段资产终端只需要准实时最新价与日线历史；无需先做盘口和超高频存储。

## 4. 实时/准实时定义

UI 和数据层都必须区分：

- `REALTIME_OFFICIAL`
- `DELAYED_OFFICIAL`
- `DERIVED_ESTIMATE`
- `LAST_KNOWN`
- `STALE`
- `MISSING`

“实时”不能只是一个营销标签；必须显示源、延迟和 `as_of`。

## 5. 行情缓存与降级

请求顺序示例：

```text
主行情源
→ 备用行情源
→ 本地最后已知价
→ 明确显示陈旧，绝不清零
```

缓存策略：

- 最新价按市场时段设置 TTL。
- 日线和历史一经验证即本地持久化。
- 数据源失败不得删除本地历史。
- 多源差异超过阈值进入异常队列，不自动选看起来更“新”的值。

## 6. 跳变和脏数据检测

规则示例：

- 单日价格变化超阈值且无公司行为，标记疑似异常。
- 币种、单位或小数位突变。
- 基金净值比前一日异常偏差，结合拆分/分红判断。
- 停牌时不得把无成交价误判为 0。
- QDII 净值日期和境外市场估算日期不同，必须分别标识。

阈值可按资产类型配置，不能一刀切。

## 7. CorporateAction

公司行为类型至少包括：

- CASH_DIVIDEND
- STOCK_DIVIDEND
- SPLIT / REVERSE_SPLIT
- RIGHTS_ISSUE
- SPIN_OFF
- MERGER / ACQUISITION
- SYMBOL_CHANGE
- EXCHANGE_CHANGE
- ADR_RATIO_CHANGE
- FUND_DISTRIBUTION / FUND_SPLIT

CorporateAction 不等同于普通交易；它用于解释并生成持仓/成本调整。处理结果必须可重放、可审计，且保存原始事件来源。

## 8. 复权数据

- 保留未复权原始价格。
- 复权因子和版本独立保存。
- 图表可显示前复权/后复权，但决策快照应保存当时实际看到的价格口径。
- 数据源后续修正复权因子时，不得无记录地改写过去的决策环境；需要记录新版本并决定是否重算分析视图。

## 9. 财务数据初期范围

第一阶段优先美股/SEC/公司 IR：

- Revenue、Gross Profit/Margin
- Operating Income/Margin
- Net Income/EPS
- Operating Cash Flow、CapEx、FCF
- Cash/Debt、Share Count
- 分部收入/利润和管理层指引

A 股、港股和跨会计准则映射属于后续能力；数据模型预留标准化层，但不得假设所有市场科目天然一致。

## 10. 数据许可

外部行情、财报和基金数据接入前必须登记：

- 是否允许本地缓存
- 是否允许在产品中展示
- 是否允许商业产品/多用户
- 是否允许二次分发
- 抓取限制和速率

个人使用可行不等于未来 SaaS 可用，必须在 Registry 中分开记录。
