# G09 独立待确认赎回申请份额来源

2026-10-03；MC-00/05/09/10/12/13。Import拥有来源声明与比较，FundOrder拥有请求/确认/终止事实；FundSettlement与唯一现金账本拥有实际结算，不改变其语义。[证据缺口](G09_SUPPORTED_INPUT_EVIDENCE_MATRIX_20261003.md)。

## 决定

新增独立 `fund_pending_redemption_source` 核心模块，口径 `pending_redeem_requested_shares`、单位 `fund_shares`、算法 `fund-pending-redeem-shares-source-v1`。Source必须明确owner/account/profile/catalog/fund/currency和原件ID/SHA、本人定位/映射理由、来源申请份额（可缺）、业务截止（可缺）及采集时间。同一币种的不同基金份额不能相加；catalog/fund为精确基金份额身份，不能按同代码或NAV猜对应关系。

复用已存在的身份事实EvidenceSet与FundOrder的 `lifecycle_at_known`：只加总精确catalog/fund、业务日不晚于截止、知识时间与真实发布前缀内仍Pending的Redeem.requested_shares。申请金额、估算、确认金额、NAV和实际结算都不替代份额。确认/撤单分别受业务截止、披露/录入时间和发布前缀限定；确认之后即退出“待确认申请”，是否到账另由结算来源合同处理。不新增交易、现金或份额变动。

缺来源份额/截止、证据完整性、请求份额时Unknown；完整已审计集合无该范围待确认请求时本地派生0，但缺来源仍Unknown。目标基金请求涉及reverses时保守Unknown，等待独立更正语义，不净额抵销。来源身份/单位/口径/时间/非负份额错误、重复序列/订单、非法生命周期及精确计算溢出拒绝，不截断、不补零、不转浮点。

比较保留单位/精确范围、双截止、前缀、参与订单ID、完整输入指纹和“本地请求份额减来源份额”差额。新增独立类型不变更旧申购Source/Preview/Receipt v1、旧裁决、schema5或现有请求/确认/终止/结算的序列化。纯核心不证明原件SHA真实性或complete与前缀完整性；后续只能由可信存储审计填充，不能由UI声称。

## 纵向放行及兼容边界

先最小公开失败合同→精确份额比较→缺值/多基金/多方向/跨知识前缀/确认撤单/更正及精度风险；再建立原件与配置归属、真实rowid/canonical前缀、prepare/明确confirm/幂等和完整精确查找、不可变当时比较/独立当前比较、30分页及恢复语义审计。随后认证Native真实DTO、正常FundPanel低频入口、父草稿/替换/失联锁定、readonly历史、功能审阅及必要相邻验证。每层独立收据。

没有用户真实资料与本人授权不做业务GUI或外发；不重复上一轮普通Release/guest。当前新增核心还未连接持久化或UI，不宣称完整在途、G09或G01–G24完成。独立新模块可停用而不删除旧证据；后续存储方案另记录确切兼容/恢复审计，不用ADR冒已实现。唯一采用修订关联继续保持原裁决ADR边界。
