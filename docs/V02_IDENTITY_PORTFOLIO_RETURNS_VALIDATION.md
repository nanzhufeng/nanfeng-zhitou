# V02 身份组合范围收益验收

2026-09-10；MC-04第8–11条、MC-12/13、D-07；ADR-082。范围提交 c570563，近似触发补充 d40ee25；基线 ce68b0b。完成明确范围→现金流审阅→金额盈亏/TWR/XIRR分别展示→明确冻结→重开/独立只读恢复。本增量不是完整收益归因、V02/V05或总控全部完成。

## 2026-09-11：同日跨币种非零费用税费的最小隔离增量

先前同币非零费税闭环不证明跨报告币正确：核心曾在 `USD -105`/`EUR +90` 的同日已结算双腿上直接返回 `transfer_fee_tax_currency_mismatch`。现只开放有同 owner、同业务点、原币费用税费、已归档直接 FX 的双腿；storage 同时将 `USD 100` 本金以业务点 `USD→EUR=0.9` 精确核对为贷方 `EUR 90`，并冻结 `USD -5` 费税为 `EUR -4.5`。报告外部流仍为0、版本为 `identity-scope-return-v2-fee-tax`，不将本金伪记为收益或外部流。

跨日、在途/过渡腿、缺/冲突 FX、两腿本金换算不符仍拒绝；未扩展为多跳 FX 或一般跨币种转账。核心合同 19/19、身份存储合同 38/38 均在本地合成 SQLCipher 工作区通过；证据在 `.runtime/validation/v02-cross-currency-fee-tax-20260911/`。未运行桌面 UI、恢复或真实业务路径，故不称完整 V02 验收。

## 实现与计算边界

core/storage `portfolio_returns::scoped` 是既有组合收益所有者的身份适配入口；financial_summary仍唯一产生起止资产总值。同一已确认范围、业务区间(from,to]、知识截止及现金/基金/交易/行情/FX前缀构成来源；不用工程portfolio_aggregation另造总额。迁移31保存不可变身份收益报告，读取/恢复审计按内嵌范围、前缀及算法重新验证。旧strict_returns、portfolio_returns v1/v2/v3及资产总览冻结保持原语义与字节。报告与预览响应装箱，Native按操作分派独立handler，避免再次扩大主act栈帧。

范围内活跃现金必须逐项解释。普通Internal已移除，不能凭一句reason把转账内部化。利息/分红/费用/税分类要求符号、来源定位和明确非转账声明；这是报告层用户声明，原人工Cash没有结构化类别，故不称外部认证，也不回写账务类型。双边转账必须两腿互选、同owner/币种/业务点、相反且守恒金额、明确零费税，复用portfolio_returns腿顺序与守恒校验；部分匹配阻断。跨日/跨币种/有费在途不在本次身份适配可用范围，不改变旧工程版本已经实现的能力。

基金结算按精确持仓与现金的范围关系处理：两侧都纳入为内部流；只纳入现金为实际现金方向外部流，只纳入基金为相反方向外部流。同一知识和现金前缀必须仍能证实关联现金活跃；冲正后不能靠历史receipt存在继续算单侧入金。固定结算分类不能由用户反转。

金额盈亏=期末−期初−外部净入金，使用精确Decimal。它与实现/未实现盈亏拆分不同。TWR沿strict_returns精确有理数所有者，期初/期末及每个外部流前后值校验守恒；流节点由用户给出完整范围独立估值证据，不能由流后减入金伪造流前。缺网格只影响TWR，不隐藏可得金额/XIRR；非正资本等收益率限制同样不抹掉独立可得金额。

严格XIRR保留strict_xirr原算法、UTC ACT/365、根状态与容量诊断。只有用户请求且严格结果为算术容量/次数/预算NotAvailable，才另运行ADR021既有有界近似：范围[-0.9999,100]，工程绝对误差预算1e-8，最多512流/32非零日期/36500日跨度及100000计量预算；不是认证区间。严格多根/无根/Undefined不触发近似挑有利根；近似自身多根、不确定、无根、超限如实显示，Err保留明确issue，不吞为未请求。没有更换或放宽严格求解器，没有近似金额入账。

## 定向测试与失败证据

证据根 `.runtime/validation/identity-portfolio-returns/` 为本地忽略目录。

| 验证面 | 当前结果 | 日志与重点 |
| --- | --- | --- |
| 核心新适配 | 4通过 | core-final.log；31/21%黄金值、缺网格指标独立、现实闰年近似、多根不降级、双腿边界 |
| 既有组合核心相邻回归 | 13通过 | core-final.log；共17核心测试，旧转账/在途/修订语义保持 |
| 身份存储新用例 | 2通过 | storage-final.log；当前/冻结/迟到知识/重开/恢复、双边与单侧范围 |
| 基金范围收益适配 | 1通过 | storage-fund-boundaries.log；在既有账户夹具补本次新断言，非重新宣称基金阶段放行 |
| Native身份门禁 | 18通过，默认线程栈、串行测试 | native-green.log；收益旧预览、复选、跨操作失效、锁定与只读 |
| TS/前端/固定EXE | 通过 | frontend-final.log、build-final.log |
| Windows完整操作 | 5组通过 | ui.log、result.json；初始业务构建 |
| 最终中文展示 | 2项只读复验通过 | ui-final-resume.log、final-display.json；复用同一冻结/恢复 |

核心红灯 core-red.log 为期望金额31而结果None；core-green.log保留最初Decimal比较编译失败，core-green2.log才是首次单例绿。storage-compile.log和storage-new.log保留适配编译与测试恢复API误用失败；修正后各专项通过。native-final.log为17通过/1失败，捕获恢复只读allowlist漏放收益历史；只补收益Sources/History读取入口后native-green.log18通过，Prepare/Finish仍拒绝。日志名final本身不代表通过。

初次并行Native编译验证native-compile.log出现VirtualLock资源告警，最终串行核心/存储/Native定向日志均无该告警；未提高线程栈或改系统内存配置。最终仅有既有测试编译警告/链接产物提示，未声明全量Clippy或全仓测试通过。

黄金样例：100→年中110、外部入金100后210→两年末231，金额31、TWR21/100；缺节点保留金额与独立XIRR。现实2024-01-01到2025-01-01的100→110，严格容量诊断保留，近似与独立高精度预期0.099713585934在1e-8内一致。多根−100/+230/−132保留多个根，不跑近似挑单根。

身份Pair专例：AB期初200，同点−10/+10两腿互选，外部净额0、金额0；只改一腿External时部分匹配导致金额不可用；只选A时−10为External、金额仍0。普通internal JSON拒绝，Unknown不提供金额。基金专例证明两侧内部、只基金+20/只现金−20外部、用户翻转固定分类失败以及现金冲正后的单侧链接争议。

## 实际Windows与数据保留

首次完整业务构建以真实Windows WebView2执行，使用独立合成样本：新CNY账户 `bf95b4119cc8cbffbffdddd76e1f1ddf`，期初100，新增+10利息/+100外部入金/+21利息，期末231。用户界面逐笔分类、来源及非转账确认；无节点时金额31及明确请求的近似XIRR可见、TWR缺节点。随后实际填写流前110/流后210及证据，确认收益口径，复选冻结。

实际区间2024-01-01至2026-01-01，冻结金额31、外部净流100、TWR21/100；严格XIRR诊断irregular_date_polynomial_degree_limit，另列近似比率0.099901357259。数学输出不证明这些合成输入来自真实机构。

- 范围：`81de0f06eb1b177f57bd8f1ee9e31152`。
- 收益冻结：`f99d6c77e31040bc58fcc2e9cf543ea3`。
- 唯一新增独立恢复：`8dc208985c95e6a4fad043967e354fe0`。
- 三条独立现金记录：cada6528e71e9acac33260ae52728566、58631d8cd62ab25adcc99300c5f3b513、50a2a3fa580caac6a47a4ca453d77b9c。

原6现金账户余额1093/799/6995/898/80/80、47条基金工作流事实、原14份基金File/Receipt、全部原资产冻结、研究/AI/估值/关注/同步事实精确保留；新账户使总账户数6→7。旧基金A100、AB因冲突Unknown和冻结200未被重新解释。收益工作流本身只新增报告，不写现金/交易；三条现金是通过原入口建立的独立验收样本。

实际关闭重开后冻结完整对象一致；独立只读恢复可读该报告和来源值231，Prepare/Finish拒绝，最后返回主库。初始完整流程使用EXE `3be8b9a42460dc85ed56013d69f24416206ba85465d1c303a93c34743b86fbe4`、source manifest `6b2e2409df9da6916c49ad358b09f1738bf2a453a30ce4bec152e537156c9f81`。

目视后仅将英文求解原因转为中文解释，保留冻结数据。最终展示复验第一次ui-final.log在恢复切换后点击旧DOM超时；增加等待切换请求完成后ui-final-resume.log通过。复用原冻结及恢复，没有再建账户/现金/报告/备份恢复。初始两截图与最终final-main-return-31.png、final-recovered-return-31.png分别保留，联系表已目视，中文原因、31、21/100、近似标注及未外部认证边界可见。

## 最终交付绑定与剩余项

固定验收EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`；最终SHA-256 `9849d685fb6e960fda029a6c2398b9fdf5e75c6f2ddf1e54fa9b350c7f093c95`。511源码清单为build-source-final.json，manifest SHA-256 `d436a922e4f23384a4d5bab1c241970f09057cdabaa767d14b1766fbdeb574c3`；原始字节与路径集合复核一致。最终代码提交/handoff SHA见final-binding.json。

Bible原53文件SHA保持，git diff --check通过，自有EXE与回环服务退出，无17365/9349监听。context_gate仍因全局缺失codex_thread_token_audit.py失败，证据context-gate.log，不改全局工具也不冒充通过。

未接真实账户/API/密钥、Android或外部发布。严格任意日期XIRR、收益归因/已实现未实现拆分、跨日跨币种有费转账的身份适配、复杂基金业务和其他总控缺口仍开放。后续按总控选择下一实际功能，不把本次合成证据等同个人稳定版放行。
