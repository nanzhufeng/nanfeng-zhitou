# M1 手机私人来源到冻结决定

本增量对应 MC-03/05/06/09/10/12/13/14/15/16/18，保留完整 11 模块、M0–M5、G01–G24 与 MC-17。唯一源码执行者为当前手机交接所列 owner。

实际断点：Android `mobile_identity` 已允许来源确认、对账与研究发布，但私人估值读写、发布及决定预览/确认未列入公开白名单。隔离公开手机合同实际返回 `ANDROID_OPERATION_UNAVAILABLE`，见 `.runtime/android-identity-qa/m1-native-red-receipt.json`，不是权限配置故障。

手机复用原 `Ledger`、`identity_valuation` 与 `research::decisions`。`research_session::InvestmentSession` 只协调估值和决定的临时预览令牌，不拥有金融事实、公式、冻结记录或来源；不新增数据库、计算算法、AI角色、交易授权或生产账号。仅接通本增量必要的估值 View/Candidate/Prepare/Finish 与决定 Listings/Prepare/Finish，其他未接动作继续显式拒绝。

临时预览与当前身份/账本一致：锁定、关闭、授权失效、恢复目录切换清除；依据现有 `fund_session::preserves_settlement` 读请求分类，其他写流程使不匹配的预览失效。预览准备清理研究、基金及账本未决审阅，确认沿原 Ledger 的 TTL、源指纹和明确确认校验。只读恢复目录仍由 Ledger 拒写。

主要验收：合法隔离 CSV 来源→原候选取消/本人确认/重试幂等→资产持仓及原文定位→保留持仓对账差额→私人研究发布→程序估值取消/人工发布→本人决定取消/明确冻结→非空加密备份取消/只读恢复→真实 drop/reopen→返回原库。原文、完整冻结值和不可变数组逐项保真；研究读报告只有 `request.as_of_ms` 与其 `input_fingerprint` 是查询派生值，不能扩大排除范围。

Host 临时 fixture 可用既有 owner 的公开八字段绑定合成恢复包，仅用于同身份恢复核验；模拟 Transport 绝不联网，不授予 App/服务端身份，不持有真实会话凭据。恢复材料及完整预期值仅写 `.runtime/android-identity-qa/service`，包标明合成，不覆盖旧原包或当前库。当前金融、普通资料、偏好/AI、配置、身份及材料按独立 owner 保真。缺事故材料只阻旧状态恢复，不阻这条合法业务链。

Host 合同不等于手机写入或真实来源；源码绑定 APK、原 AVD 正常系统选回/只读审阅/两屏/冷 App 保持及当前各 owner 保真另列实证。真实金融来源、旧事故恢复、非空 AI、基金旧栈溢出和正式交付仍按完整总控验收，不由本 ADR 标绿。回滚仅撤销本次会话适配、合同、功能审阅条目和 ADR，保留所有 WIP、原包与真实数据。
