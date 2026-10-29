# 南枫智投 AI 投研工作流设计 v1.0

> 文档定位：南枫智投 Project Bible 可直接合并模块  
> 版本：v1.0  
> 日期：2026-08-10  
> 核心目标：把“证据 → 财务 → 产业 → 预期 → 估值 → 安全边际 → 仓位 → Thesis → 跟踪 → 复盘”固化为可持续运行、可验证、可追溯的个人投资操作系统。  
> 重要原则：AI 用于提升研究效率与解释能力，不替代确定性计算，不替代最终投资决策。  
> 架构约束：南枫智投必须拥有独立 AI Provider Framework；南枫 AI Hub 仅作为可选增强层，不得成为基础依赖。

---

# 1. 总体判断

南枫智投未来最有价值的方向，不是再做一个“会聊股票的 AI 助手”，而是把用户已经形成的投资方法论固化为一套 **可持续运行的 AI 投研工作流**。

传统 AI 投资助手通常停留在：

```text
用户提问
  ↓
LLM 搜集信息
  ↓
生成一篇分析
  ↓
结束
```

南枫智投应升级为：

```text
数据 / 财报 / 新闻 / 行业资料 / 市场价格
                    ↓
              Evidence Layer
               原始证据层
                    ↓
              Data Normalize
              标准化数据层
                    ↓
            Deterministic Engine
          确定性财务与估值计算
                    ↓
              Research Engine
            AI 研究与解释层
                    ↓
            Expectation Engine
          市场预期与 Price-In 层
                    ↓
             Thesis Engine
             投资逻辑状态机
                    ↓
            Valuation Engine
       合理估值 / 买点 / 安全边际
                    ↓
             Position Engine
        仓位 / 分批 / 风险预算
                    ↓
              Watch Engine
          持续监控与触发器系统
                    ↓
            Decision Journal
           投资决策与复盘沉淀
```

最终目标不是“AI 给答案”，而是：

> **让每一次投资判断都有证据、有计算、有逻辑、有价格、有仓位、有失效条件，并且能够持续跟踪判断是否发生变化。**

---

# 2. 设计原则

## 2.1 证据、计算、解释、决策四层分离

这是整个系统最重要的架构原则。

### 第一层：Evidence

回答：

> 原始事实是什么？

包括：

- 财报原文
- 10-K / 10-Q / 20-F
- 公司公告
- Earnings Call
- Investor Presentation
- 官方行业数据
- 政府统计数据
- 市场价格
- 分析师一致预期
- 新闻与政策原文

AI 不允许改写原始数据后覆盖源数据。

---

### 第二层：Calculation

回答：

> 根据原始数据，确定性指标是多少？

程序计算：

- Revenue Growth
- EPS Growth
- Operating Margin
- FCF Margin
- CapEx / Revenue
- ROIC
- ROE
- Net Debt
- CAGR
- PE
- Forward PE
- EV / EBITDA
- EV / FCF
- PEG
- DCF
- Reverse DCF
- 股东回报率
- 分批买入价格

所有确定性计算优先由代码完成，不交给 LLM 心算。

---

### 第三层：Interpretation

回答：

> 为什么会发生？

AI 负责：

- 增长来自哪里
- 利润改善是否可持续
- FCF 为什么变化
- CapEx 是否有效
- 技术路线是否领先
- 竞争优势是否增强
- 行业供需是否变化
- 市场预期是否过高
- 管理层执行是否符合此前承诺

---

### 第四层：Decision

回答：

> 现在值不值得买？买多少？错了怎么办？

输出：

- 当前价格
- 合理估值
- 理想建仓价
- 极具吸引力价格
- 安全边际
- 分批比例
- 仓位上限
- 上涨空间
- 潜在回撤
- 核心风险
- Thesis 失效条件

最终决策必须允许用户覆盖 AI 建议。

---

# 3. AI 投研主流程

完整流程建议拆成 10 个阶段。

---

## Stage 0：Research Universe

建立研究对象池。

包括：

- 已持仓
- 观察仓
- 自选股
- 行业主题
- ETF
- 基金
- 竞争对手
- 上下游公司

每个对象必须拥有唯一 Entity ID，避免：

- Alphabet / Google 混淆
- Meta / Facebook 混淆
- BRK.A / BRK.B 混淆
- 台积电 ADR 与台湾本地股票混淆

推荐结构：

```json
{
  "entity_id": "US_GOOGL",
  "name": "Alphabet",
  "ticker": "GOOGL",
  "market": "NASDAQ",
  "currency": "USD",
  "sector": "Communication Services",
  "industry": "Interactive Media"
}
```

---

# 4. Stage 1：Evidence Layer

## 4.1 目的

AI 投资系统最大的风险之一不是“分析不好”，而是：

> **输入数据本身错了，但后续流程全部建立在错误数据上。**

因此必须建立独立 Evidence Layer。

---

## 4.2 每条证据建议保存字段

```json
{
  "evidence_id": "",
  "entity_id": "",
  "source_type": "",
  "source_name": "",
  "source_url": "",
  "published_at": "",
  "retrieved_at": "",
  "period": "",
  "metric": "",
  "original_value": "",
  "normalized_value": "",
  "currency": "",
  "unit": "",
  "confidence": "",
  "is_primary_source": true,
  "raw_excerpt": ""
}
```

---

## 4.3 Source Priority

建议建立来源等级。

### S 级

第一方原始来源：

- SEC
- 公司财报
- Investor Relations
- 官方公告
- 官方财报电话会
- 政府统计数据库

### A 级

高可信专业数据：

- Bloomberg
- FactSet
- S&P Capital IQ
- Reuters
- LSEG

### B 级

专业媒体：

- CNBC
- WSJ
- FT
- Nikkei
- 财新等

### C 级

聚合网站 / 二手信息。

### D 级

社交媒体、自媒体、未经核实内容。

默认原则：

> 核心财务数字不得仅使用 C/D 级来源。

---

# 5. Point-in-Time 数据机制

这是建议新增的重要能力。

普通投资 App 很容易出现“未来数据污染”。

例如：

2025 年 6 月回看某家公司时，系统却使用了 2026 年后来修正的数据。

因此所有研究必须支持：

```text
As Of Date
```

例如：

```text
Research Date:
2026-08-10

Data Available As Of:
2026-08-10 16:00 ET
```

这样以后复盘：

> “为什么当时买入？”

看到的是 **当时真正能获得的信息**，而不是事后诸葛亮数据。

这是专业投研系统和普通 AI 聊天工具的重要差异。

---

# 6. Stage 2：Financial Screening

## 6.1 核心目的

从大量公司中快速找到值得深入研究的对象。

---

## 6.2 建议筛选维度

### Growth

- Revenue YoY
- 3Y Revenue CAGR
- EPS YoY
- Operating Income YoY
- FCF YoY

### Quality

- Gross Margin
- Operating Margin
- FCF Margin
- ROIC
- SBC / Revenue
- CapEx / Revenue

### Balance Sheet

- Net Debt
- Interest Coverage
- Current Ratio

### Shareholder Return

- Buyback
- Dividend
- Share Dilution

---

## 6.3 Growth Quality Score

建议建立：

```text
Growth Quality Score
```

例如满分 100：

| 模块 | 权重 |
|---|---:|
| Revenue Growth | 20 |
| Operating Profit Growth | 15 |
| FCF Growth | 20 |
| Margin Quality | 15 |
| ROIC | 10 |
| Balance Sheet | 10 |
| Dilution / Shareholder Return | 10 |

避免只根据利润同比做排名。

---

# 7. Stage 3：Industry Research

## 7.1 行业研究必须回答的核心问题

不是简单介绍行业，而是回答：

1. 行业是否处于长期增长趋势？
2. TAM 是否持续扩大？
3. 增长驱动力是什么？
4. 行业利润最后流向哪里？
5. 产业链哪一环拥有最高议价权？
6. 哪些环节正在被商品化？
7. 是否存在技术替代？
8. 资本开支周期处于什么阶段？
9. 市场是否已经过度乐观？
10. 行业增长最终能否兑现成自由现金流？

---

## 7.2 行业研究模板

```text
市场规模
↓
历史增速
↓
未来 3—5 年增长驱动力
↓
产业链
↓
价值量分布
↓
议价权
↓
技术路线
↓
竞争格局
↓
供需周期
↓
CapEx 周期
↓
政策环境
↓
风险
↓
市场预期
```

---

# 8. Stage 4：Company Research

每家公司应建立标准化 Research Card。

---

## 8.1 Business Model

回答：

- 公司到底靠什么赚钱？
- 收入来自哪里？
- 利润来自哪里？
- 最大客户是谁？
- 客户为什么不换供应商？

---

## 8.2 Moat

建议拆成：

```text
Technology Moat
Network Effect
Scale Advantage
Switching Cost
Brand
Distribution
Data Advantage
Cost Advantage
Regulation
Ecosystem Lock-in
```

每项：

```text
0 = 无
1 = 弱
2 = 中
3 = 强
```

---

## 8.3 Competition

必须同时保存：

- 主要竞争对手
- 市场份额
- 技术差距
- 毛利率差距
- 成本差距
- 产品差距

---

## 8.4 Management Execution

不要只保存 CEO 讲话。

应该比较：

```text
此前承诺
vs
实际结果
```

例如：

```text
2025Q4:
Management Guidance:
CapEx growth will moderate

2026Q2:
Actual:
CapEx +45%

Result:
Guidance Accuracy ↓
```

长期形成：

> Management Credibility Score

---

# 9. Stage 5：Expectation Engine

这是建议在原始视频工作流基础上重点新增的一层。

优秀公司并不意味着优秀投资。

投资回报取决于：

```text
实际结果
vs
市场预期
```

---

## 9.1 需要保存

- Consensus Revenue
- Consensus EPS
- Consensus FCF
- Forward PE
- 市场增长预期
- 隐含利润率
- 股价隐含 CAGR

---

## 9.2 Reverse DCF

推荐加入 Reverse DCF。

普通 DCF 问：

> 公司值多少钱？

Reverse DCF 问：

> 当前股价已经隐含什么增长？

例如：

```text
现价：$300
↓

隐含未来 10 年 FCF CAGR：
18%
```

再判断：

> 18% 是否现实？

这个方式尤其适合高估值科技股。

---

## 9.3 Expectation Gap

定义：

```text
Expectation Gap
=
Fundamental Outlook
-
Market Implied Expectation
```

最终可形成：

```text
Positive Gap
Neutral
Negative Gap
```

---

# 10. Stage 6：Valuation Engine

## 10.1 必须多方法估值

禁止只用 PE。

建议同时支持：

- PE
- Forward PE
- PEG
- EV / EBITDA
- EV / FCF
- FCF Yield
- DCF
- Reverse DCF
- Historical Multiple
- Peer Multiple

---

## 10.2 输出必须是估值区间

示例：

```text
Current Price: $250

Fair Value:
$220–270

Ideal Entry:
$190–210

Highly Attractive:
<$180
```

---

## 10.3 Safety Margin

```text
Safety Margin
=
(Fair Value - Current Price)
/
Fair Value
```

建议分层：

```text
<0%
高估

0–10%
安全边际不足

10–20%
一般

20–30%
较好

>30%
高吸引力
```

具体阈值允许按行业调整。

---

# 11. Stage 7：Position Engine

这是很多 AI 投资工具缺失的一层。

投资不是：

> 买 / 不买

而是：

> 买多少？

---

## 11.1 输出

```text
Initial Position
Add Position
Target Position
Max Position
```

示例：

```text
现价：
观察

进入理想买点：
建仓 20%

下跌 10%：
增加 20%

进入极具吸引力：
增加 30%

确认 Thesis 强化：
增加 20%

保留：
10%
```

---

## 11.2 仓位必须同时考虑

- 估值
- 确定性
- 波动率
- Thesis 强度
- 行业集中度
- 当前组合暴露
- 单一公司风险
- 宏观周期

---

# 12. Stage 8：Thesis Engine

## 12.1 Thesis 不应该是一段文章

而应该成为结构化状态。

建议：

```text
🟢 Strengthening
🟡 Unchanged
🟠 Weakening
🔴 Broken
```

---

## 12.2 Thesis Dimensions

每个公司持续监控：

```text
Revenue
Margin
FCF
CapEx
ROIC
Market Share
Technology
Competition
Management
Valuation
Industry
Regulation
```

每项状态：

```text
Improving
Stable
Deteriorating
Unknown
```

---

## 12.3 Thesis Event

每个重要事件产生：

```json
{
  "date": "",
  "dimension": "",
  "old_state": "",
  "new_state": "",
  "evidence": [],
  "reason": "",
  "impact": "",
  "confidence": ""
}
```

这样可以形成完整 Thesis Timeline。

---

# 13. Thesis Break Conditions

每次买入前必须提前定义：

> 什么情况下证明自己错了？

例如：

```text
GOOGL Thesis Break Conditions

1. Search market share 连续下降
2. AI 搜索导致广告变现持续恶化
3. Cloud 增速明显落后 AWS / Azure
4. CapEx 持续高增长但 FCF 无改善
5. 核心利润率持续下降
```

不要在股价下跌后才临时找理由。

---

# 14. Stage 9：Watch Engine

Watch Engine 是系统从“研究工具”升级成“投资操作系统”的关键。

---

## 14.1 Trigger 类型

### Time Trigger

- 日
- 周
- 月
- 季度
- 财报日

### Event Trigger

- Earnings
- Guidance
- SEC Filing
- CEO Change
- M&A
- 新产品
- 政策
- 诉讼

### Metric Trigger

例如：

```text
Forward PE < 25
FCF Yield > 4%
Revenue Growth < 15%
Gross Margin < 65%
CapEx Growth > 40%
```

### Price Trigger

```text
进入合理估值区
进入理想建仓区
进入极具吸引力区
```

---

# 15. Signal → Alert → Decision

不要所有信息都通知用户。

应该分三级：

### Signal

系统后台检测到变化。

### Alert

达到重要阈值。

### Decision Required

需要用户重新判断。

例如：

```text
Microsoft Azure Growth
38%
↓
30%
↓

Signal:
增长放缓

↓

如果连续两个季度：
Alert

↓

同时 FCF Margin 下滑：
Decision Required
```

这样可以避免信息过载。

---

# 16. Stage 10：Decision Journal

这是非常重要的长期资产。

---

## 16.1 每次投资必须记录

```text
Date
Price
Action
Position
Reason
Thesis
Valuation
Expected Return
Main Risk
Invalidation Condition
```

---

## 16.2 以后必须能回答

```text
为什么买？
为什么加仓？
为什么卖？
当时知道什么？
后来发生了什么？
错误属于哪一种？
```

---

# 17. Mistake Taxonomy

建议给复盘增加错误分类。

例如：

```text
Data Error
Valuation Error
Thesis Error
Timing Error
Position Error
Expectation Error
Behavior Error
Macro Error
```

长期统计：

```text
用户最常犯的错误是什么？
```

这会变成南枫智投非常有价值的个人能力增强模块。

---

# 18. AI Agent 架构

不建议一个 Agent 包办全部工作。

建议拆分。

```text
Research Orchestrator
│
├── Evidence Agent
│
├── Financial Agent
│
├── Industry Agent
│
├── Competition Agent
│
├── Expectation Agent
│
├── Valuation Agent
│
├── Risk Agent
│
└── Thesis Agent
```

最终由：

```text
Synthesis Agent
```

合并。

---

# 19. Agent 权限边界

AI 可以：

- 搜集
- 摘要
- 解释
- 比较
- 分类
- 生成假设
- 发现异常

AI 不应直接：

- 修改原始证据
- 覆盖历史财务数据
- 删除历史 Thesis
- 自动买卖证券
- 未经校验写入关键财务数字

---

# 20. AI Provider Framework

南枫智投必须独立运行。

推荐：

```text
Nanfeng Zhitou
│
├── Core
│
├── Market Data Layer
│
├── Evidence Layer
│
├── Research Engine
│
├── Valuation Engine
│
├── Watch Engine
│
└── AI Provider Framework
     │
     ├── OpenAI
     ├── Gemini
     ├── Claude
     ├── DeepSeek
     ├── OpenRouter
     ├── Local Model
     └── 南枫 AI Hub（Optional）
```

原则：

> 没有南枫 AI Hub，南枫智投仍必须完整支持本地配置 Provider 并正常工作。

---

# 21. Provider Routing

不同任务不必使用同一个模型。

例如：

```text
Document Extraction
→ 低成本模型

Financial Reasoning
→ 高推理模型

News Classification
→ 快速模型

Deep Research
→ 高能力模型

Simple Tagging
→ 本地模型
```

系统应允许设置：

```text
Task
Provider
Model
Fallback
Cost Limit
```

---

# 22. Confidence System

建议每个重要 AI 判断增加：

```text
Confidence
```

例如：

```text
High
Medium
Low
```

并说明：

```text
Evidence Count
Primary Source Ratio
Conflicting Evidence
Missing Data
```

不要让 AI 输出“确定语气”掩盖数据不足。

---

# 23. Contradiction Detection

这是建议新增的高价值功能。

例如：

管理层说：

> AI CapEx 将提高长期效率。

但数据显示：

```text
CapEx ↑
Depreciation ↑
FCF ↓
Operating Margin ↓
```

系统自动提示：

> Management Narrative 与 Financial Evidence 出现背离。

这比普通财报摘要有更强投资价值。

---

# 24. Narrative vs Numbers

建议专门建立：

```text
Narrative Score
vs
Financial Score
```

例如：

```text
Narrative:
Strong

Numbers:
Weak

Result:
⚠ Narrative Divergence
```

用于识别：

- AI 概念炒作
- 新能源概念
- 机器人
- SaaS
- 新技术周期

---

# 25. Earnings Diff Engine

每次财报不要重新生成一整篇报告。

应该重点回答：

> **和上季度相比，什么变了？**

推荐自动输出：

```text
Previous Thesis
↓

New Evidence
↓

Changed Metrics
↓

Unexpected Changes
↓

Thesis Impact
↓

Valuation Impact
↓

Action
```

这会比普通“财报总结”更节省时间。

---

# 26. 预期差框架

每次财报建议同时比较：

```text
Actual
vs
Guidance
vs
Consensus
vs
Previous Quarter
vs
Market Reaction
```

避免只看：

> 超预期 / 不及预期

而忽略市场已经提前交易。

---

# 27. CapEx Efficiency

对于 AI / 云计算公司尤其重要。

建议增加：

```text
Incremental CapEx
↓
Revenue Growth
↓
Operating Profit Growth
↓
FCF Growth
```

重点监控：

```text
每新增 100 亿美元 CapEx
带来多少新增 Revenue / EBIT / FCF
```

这是未来判断 AI 基础设施投资回报的重要指标。

---

# 28. Technology Cycle Tracker

针对 AI、半导体、云计算、存储等行业增加：

```text
Technology Cycle
```

例如：

```text
GPU Architecture
HBM Generation
DRAM Cycle
NAND Cycle
Process Node
Data Center Power
Liquid Cooling
Networking
```

防止单纯从财务数据看到过去，而忽略下一轮技术切换。

---

# 29. Portfolio Context

单股分析不能脱离组合。

例如：

单独看 NVDA：

> 值得买。

但组合已经：

```text
NVDA
MSFT
GOOGL
AMZN
TSM
```

那么本质上已经高度暴露：

> AI CapEx Cycle

系统应该自动提示：

```text
Portfolio Factor Exposure
```

---

# 30. Portfolio Exposure

建议支持：

```text
Sector
Industry
Country
Currency
Factor
AI Exposure
Cloud Exposure
Semiconductor Exposure
China Exposure
Interest Rate Exposure
```

从而决定：

> 好公司是否还应该继续加仓。

---

# 31. Scenario Engine

每家公司至少生成：

```text
Bear
Base
Bull
```

例如：

| Scenario | Revenue CAGR | Margin | Exit Multiple | Fair Value |
|---|---:|---:|---:|---:|
| Bear | 8% | 25% | 20x | $180 |
| Base | 13% | 29% | 25x | $240 |
| Bull | 18% | 32% | 30x | $320 |

同时给：

```text
Probability Weighted Fair Value
```

---

# 32. Risk Map

不要只列“宏观风险”。

建议分：

```text
Business Risk
Competition Risk
Technology Risk
Regulation Risk
Financial Risk
Valuation Risk
Execution Risk
Portfolio Risk
```

并给：

```text
Probability
Impact
Monitor Metric
```

---

# 33. Research Memory

南枫智投的核心资产不是 AI 输出本身，而是：

```text
用户自己的 Research Memory
```

包括：

- 公司历史判断
- Thesis 变化
- 估值历史
- 财报观点
- 交易记录
- 错误复盘
- AI 与用户观点冲突

最终形成：

> 用户自己的投资知识图谱。

---

# 34. AI 与用户观点冲突机制

AI 不应该自动迎合用户。

当发现：

```text
用户判断
vs
最新证据
```

存在冲突时，应提示：

```text
⚠ Thesis Conflict
```

例如：

> 用户认为 AWS 增长正在重新加速。

但最新两个季度：

```text
增长率：
17%
→ 15%
```

系统必须明确指出。

---

# 35. Research Quality Score

建议每份研究报告显示：

```text
Research Quality
```

计算依据：

- Primary Source Ratio
- Data Freshness
- Evidence Coverage
- Conflicting Evidence
- Missing Metrics
- Calculation Validation

例如：

```text
Research Quality: 92/100

Primary Source: 88%
Missing Metrics: 2
Conflicts: 1
```

---

# 36. 自动化错误放大防护

AI 自动化最大的风险：

```text
错误数据
↓
错误判断
↓
错误估值
↓
错误监控
↓
持续错误
```

所以必须设置：

### Guardrail 1

关键数字优先第一方来源。

### Guardrail 2

确定性计算禁止 LLM 直接输出最终值。

### Guardrail 3

关键估值需要数据完整性检查。

### Guardrail 4

异常值触发重新验证。

### Guardrail 5

来源冲突不得静默覆盖。

---

# 37. 数据冲突机制

如果：

```text
Source A:
Revenue = 100B

Source B:
Revenue = 104B
```

系统不应该自行选择一个覆盖。

应该：

```text
Conflict Detected
```

并记录：

```text
Source A
Source B
Possible Reason
Recommended Source
```

---

# 38. 推荐的公司主页结构

```text
Company
│
├── Overview
├── Price & Valuation
├── Financials
├── Thesis
├── Evidence
├── Earnings
├── Industry
├── Competition
├── Risks
├── Watch
└── Journal
```

---

# 39. 推荐的首页工作流

首页不应该只是行情。

推荐：

```text
Today
│
├── Thesis Changes
├── Price Entered Buy Zone
├── New Earnings
├── Important Evidence
├── Portfolio Risk
└── Decisions Required
```

重点回答：

> 今天有什么需要我处理？

---

# 40. 推荐的研究输出模板

每次 AI 深度研究最终固定输出：

## 1. Investment Conclusion

明确结论。

## 2. Current Price

数据时间。

## 3. 3–5 Year Thesis

长期逻辑。

## 4. Financial Quality

收入 / 利润 / FCF / CapEx。

## 5. Competitive Position

护城河。

## 6. Market Expectation

Price-In 程度。

## 7. Valuation

合理估值。

## 8. Entry Price

理想建仓价。

## 9. Highly Attractive Price

极具吸引力价格。

## 10. Position Strategy

分批比例。

## 11. Upside / Drawdown

上涨与回撤。

## 12. Risks

核心风险。

## 13. Thesis Break Conditions

逻辑失效条件。

## 14. Watch Metrics

未来监控指标。

---

# 41. 云计算公司示例工作流

针对：

```text
Microsoft
Google
Amazon
```

每季度自动：

```text
Cloud Revenue
↓
Cloud Growth
↓
CapEx
↓
Depreciation
↓
Operating Income
↓
FCF
↓
Backlog / RPO
↓
AI Monetization
↓
CapEx Efficiency
↓
Valuation
↓
Thesis Update
```

最终输出：

```text
Microsoft

Thesis:
🟢 Strengthening

Reason:
Azure growth acceleration
AI revenue improving
FCF pressure manageable

Valuation:
Fair

Action:
Hold / Wait for better entry
```

---

# 42. 系统最终应该回答的五个问题

对于任何投资对象：

### 1.

这是好公司吗？

### 2.

未来 3—5 年会变得更好吗？

### 3.

市场已经预期多少？

### 4.

当前价格值得买吗？

### 5.

如果买，应该买多少？

如果系统只能回答前三个，它仍然只是研究工具。

能够回答第四、第五个，才真正进入投资系统。

---

# 43. MVP 优先级

不建议首版全部开发。

---

## P0

必须：

- Evidence Layer
- Financial Data
- AI Research
- Valuation
- Thesis
- Watchlist
- Decision Journal

---

## P1

第二阶段：

- Expectation Engine
- Reverse DCF
- Thesis Timeline
- Earnings Diff
- Scenario Engine
- Portfolio Exposure

---

## P2

后续：

- Research Quality Score
- Management Credibility
- Contradiction Detection
- Narrative vs Numbers
- Technology Cycle Tracker
- CapEx Efficiency
- Mistake Analytics

---

# 44. 不建议首版做的事情

暂不建议：

- 高频交易
- 自动下单
- 复杂量化策略
- 秒级行情
- 自动复制交易
- 大型社交投资社区
- 过度依赖实时新闻流

南枫智投核心优势应该是：

> **长期研究 + 估值 + Thesis + 个人投资体系沉淀**

而不是和专业交易软件竞争。

---

# 45. 核心竞争力

未来南枫智投真正难复制的不是：

```text
AI 模型
```

因为模型所有人都能调用。

真正的壁垒是：

```text
用户长期投资历史
+
Research Memory
+
Thesis Timeline
+
Decision Journal
+
个人估值体系
+
个人错误模型
```

随着使用时间增加：

> 系统越来越理解用户是如何投资的，以及用户最容易在哪些地方犯错。

这是长期复利资产。

---

# 46. 最终架构定位

南枫智投不应定位为：

```text
AI Stock Chatbot
```

也不应定位为：

```text
行情 + AI
```

更合适的定义：

> **Personal Investment Intelligence System**

即：

> 个人投资智能系统。

其核心循环：

```text
Observe
↓
Research
↓
Verify
↓
Value
↓
Decide
↓
Monitor
↓
Review
↓
Learn
```

形成闭环。

---

# 47. 最终原则

整个系统必须坚持以下原则：

### Principle 1

公司很好 ≠ 当前价格值得买。

### Principle 2

利润增长 ≠ 高质量增长。

必须看 FCF。

### Principle 3

行业增长 ≠ 股东回报。

必须看竞争与价值分配。

### Principle 4

AI 可以解释，但不能取代确定性计算。

### Principle 5

所有结论必须能够追溯到 Evidence。

### Principle 6

所有买入必须拥有 Thesis Break Conditions。

### Principle 7

仓位是投资判断的一部分，而不是投资后的附加项。

### Principle 8

研究不是一次性的，而是持续更新的状态机。

### Principle 9

自动化不能掩盖错误，而要放大验证能力。

### Principle 10

最终资产不是 AI 报告，而是长期沉淀的个人投资认知体系。

---

# 48. 推荐冻结的核心数据流

建议将以下流程作为南枫智投长期核心架构冻结：

```text
Data Sources
     ↓
Evidence Layer
     ↓
Normalization
     ↓
Deterministic Calculation
     ↓
Financial Analysis
     ↓
Industry Analysis
     ↓
Company Analysis
     ↓
Expectation Analysis
     ↓
Valuation
     ↓
Thesis
     ↓
Position
     ↓
Watch
     ↓
Decision Journal
     ↓
Review
     ↓
Research Memory
```

原则上后续新增功能均围绕这条主链扩展，不轻易破坏主流程。

---

# 49. 对现有南枫智投 Project Bible 的建议

建议后续正式并入 Project Bible 时，将本工作流拆成以下模块：

```text
AI Research Architecture
Evidence Architecture
Financial Engine
Expectation Engine
Valuation Engine
Thesis Engine
Watch Engine
Decision Journal
Research Memory
AI Provider Framework
```

其中：

**AI Research Architecture + Evidence Architecture + Thesis Engine**

建议作为南枫智投区别于普通投资管理软件的三大核心产品能力。

---

# 50. 一句话定义

> **南枫智投不是帮助用户“问 AI 买什么”，而是帮助用户把自己的投资方法论变成一套可验证、可计算、可持续监控、可复盘进化的个人投资系统。**
