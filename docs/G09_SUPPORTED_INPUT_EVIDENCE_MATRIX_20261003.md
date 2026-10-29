# G09 已声明输入与剩余证据矩阵

2026-10-03；MC-00/05/09/12/13，Import/FundOrder/FundSettlement 分别负责来源、订单和结算。当前唯一编码者 `01a100c9-1f7e-7ed3-88d9-f28200ee2361`。本表是本地源码与已有收据的窄范围复核，不把历史测试冒成本轮重新运行；完整执行范围仍为总审计 G01–G24。

## 平台及输入

源码 `fund_platforms::FundPlatform` 与正常 FundPanel 一致：南方、建信、华安、景顺长城、广发五种来源身份。五者都只声明本地配置/导入/本人手工确认；`configured/enabled` 不证明 connected/verified。银行、支付宝等扩展不属于这五个平台的已接通能力。

| 已声明输入/能力 | 当前可定位证据 | 本轮判断与尚缺层 |
|---|---|---|
| 五平台本地 JSON v1、本人口述/抄录 v2 | [精度与身份收据](G09_PLATFORM_CODE_PRECISION_RECEIPT_20261003.md)：五隔离平台共10合法声明、80拒绝；同代码不同来源不合并 | 本地协议工程证据；没有五平台官方文件解析/接口/准确率证明。旧发行 receipt 的真实原始字节仍缺 |
| 加密账户原件：文字、DOCX、PDF文字/扫描、PNG/JPEG；本人选取候选 | [账户 OCR 收据](G09_ACCOUNT_OCR_RECEIPT_20261003.md)、[原件上传收据](G09_FUND_ORIGINAL_UPLOAD_RECEIPT_20261003.md)、[原件关联收据](G09_MANUAL_ORIGINAL_LINK_RECEIPT_20261003.md) | 有合成解析/本地 worker/认证和归档层；扫描部分复用冻结 worker 结果，不冒本轮实跑，也没有本人真实格式许可准确率 |
| 份额、NAV、日期/确认及估算状态 | [确认持仓收据](G09_CONFIRMED_HOLDINGS_RECEIPT_20261003.md)、[来源成本收据](G09_SOURCE_COST_RECEIPT_20261003.md)及正常 FundPanel | 不包含完整平台资产；QDII日期、估算和来源声明外部未验证保持独立 |
| 本人抄录 v4：剩余账面成本 | [来源成本收据](G09_SOURCE_COST_RECEIPT_20261003.md) | 份额匹配不代表成本匹配；旧v1–v3缺成本仍Unknown；更正经既有事件入口，不生成现金 |
| 账户可用现金声明/校准 | [现金存储](G09_ACCOUNT_CASH_CHECKPOINT_20261003.md)、[现金UI](G09_ACCOUNT_CASH_UI_CHECKPOINT_20261003.md)、[现金风险](G09_ACCOUNT_CASH_RISK_RELEASE_20261003.md) | 账户/币种/截止限定；没有将申请、估算或单基金成本当可用现金；真实本人现金GUI仍未验 |
| 待确认申购申请金额来源及跨配置历史/冲突/本人选择 | [最新正常UI](G09_PENDING_SOURCE_ADJUDICATION_UI_CHECKPOINT_20261003.md)、[存储/Native](G09_PENDING_SOURCE_ADJUDICATION_STORAGE_NATIVE_CHECKPOINT_20261003.md)、[裁决ADR](ADR_G09_PENDING_SOURCE_ADJUDICATION_20261003.md) | 公开17 storage /1恢复 /1 Native及正常DOM层有历史收据，本轮31SHA verify零差；不是唯一当前采用权威、完整在途或真实本人GUI |
| 待确认赎回申请份额 | [核心](G09_PENDING_REDEMPTION_SOURCE_CORE_CHECKPOINT_20261003.md)、[存储/恢复/认证Native](G09_PENDING_REDEMPTION_SOURCE_STORAGE_NATIVE_CHECKPOINT_20261003.md)、[正常父UI](G09_PENDING_REDEMPTION_SOURCE_UI_CHECKPOINT_20261003.md) | 工程链已贯通独立份额口径、精确基金身份、原件/声明绑定、明确确认、当时/当前、历史配置、完整ById及readonly恢复。当前UI11/11/相邻38/38/TS/754输入普通Release与新guest有独立收据；storage5/5/恶意恢复1/1/Native1/1为既有收据，本轮24SHA verify零差。本人真实来源/格式许可准确率及金融GUI未验，未确认不冒到账 |
| 已确认未到账、分次/合并实际结算 | FundSettlement现有事实和独立现金绑定；[现金风险下一能力](G09_ACCOUNT_CASH_RISK_RELEASE_20261003.md) | 订单页面不是来源对账；缺相应原件在途声明/冻结比较链，不借申购请求或赎回份额推算应收/到账 |

## 执行及外部边界

按 [赎回份额ADR](ADR_G09_PENDING_REDEMPTION_SHARES_SOURCE_20261003.md) 先公开核心 red，再原件/真实发布前缀/明确确认/历史和恢复，贯通认证Native、正常父UI、草稿失联核对和功能审阅。只读比较不写订单、持仓或现金。不实施唯一采用取代或修订关系。

真实来源格式/许可/抄录与OCR准确率、本人金融GUI、旧发行receipt字节、签名安装与发布均需具体授权样本或相应交付阶段，当前不能补造。若某项只剩这些条件，记录边界后按总审计依赖继续其他已授权G项，不能无限重复guest或精度分页合同。G09和G01–G24仍未完成。
