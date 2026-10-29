# M3 分红来源现金腿

对应总控 MC-03/04/05/14；当前 SDK 增量，不代表完整 M3 或手机来源验收完成。

原单净额模式保持：`cash_mode` 未传仍沿 existing cash，原 source-first 单腿 JSON、旧回执与 token 保持空字段省略。新 `cash_legs` 必须由本人逐个选择稳定 ID 和 gross_dividend/withholding_tax 角色，首腿为原主分红来源。禁止按同金额、日期或描述自动猜配税腿；无稳定身份仍遵原解析候选和人工审阅边界。当前新增支持首次来源腿，不自动接管已入账的腿；PIL、负修订和跨 CSV/Raw 去重仍属后续完整 M3。

原券商来源/公司行动应用/分红权益仍负责真实来源与 gross/tax/net。新模块只协调原账本：同 Raw、账户、币种、证券声明、时间及原权益逐项核对；合计使用核心公开 checked_add_exact/checked_sub_exact，不复制金额算法。原 Receipt 的 cash_root 是首腿标识，cash_roots 记录所有原 Journal 根；不额外写一条虚构净现金。每条现金与全部来源别名、原权益关联在同一个原 SQLite 事务提交。新回执版本 v2-cash-legs 绑定全部腿的原文 provenance、角色和根；旧 v1 路径不改变。

独立字面黄金样例：期初1000，买入2股×100、手续费1，原权益gross10/tax1.25/net8.75；原来源两腿分别10和−1.25，现金799→807.75。原市场入口再明确归档并由人确认合成期末报价100，独立预期外部资金0、总PnL7.75。仅隔离 SDK tempfile/TestKeys 假身份，无真实 Raw/Token、无用户财务写入。

证券归因沿原 settlement guard，仅额外允许完整原分红回执验证通过、且真实来源腿收入角色与本人分类一致的 Dividend／Tax。`source_bound_dividend_leg`先验证原owner/account/currency/amount/root/effective/recorded/source/version/proof，再读取已验证receipt的角色；不是凭source_ref非空放行Tax或Transfer。旧 attributor 拒绝Tax的红灯保留。

最新SDK完整黄金合同、严格错误源腿/证明、真实SQLite回滚、冷重开及非空只读恢复已通过，明确证券dividend10/tax−1.25/fee−1/total7.75。实际Native Runtime双腿取消/确认、主动丢弃首个完整确认响应后同token读取/重试、冷source stamp拒绝、只读恢复与返回通过；这是调用方丢失响应，不冒网络故障模拟。原单净额相邻4通过，当前ARM64 CheckOnly通过。详细源码库存/收据/失败与分层边界统一见 `.runtime/android-identity-qa/m3-tax-handoff-01a11a93-final.json`；实际Native DTO只在service下。库存绑定不当依赖图证明。

故障注入只在自己创建的隔离 SDK 数据库：真实触发器在第二个来源 alias 插入后 RAISE(ABORT)，确认现金全部、源绑定全部 SQL 字段与原基线相同、权益未booked、旧token读不到提交回执。ManagedVault 单实例锁仍遵守：关闭 Ledger 后安装/检查/删除测试触发器，再重开 SDK；不绕 InUse，不暴露生产故障注入接口，不复制活动 DB。

尚未验完：Native Runtime内直接调用完整证券归因（SDK已验）、正常 UI 的多稳定ID/角色显式选择、逐腿预览/精确回执与失响应核对、原账户报告撤下与重读、功能审阅、本轮包。PIL、负修订、跨Raw去重及完整M3不因上述合同绿而完成。真实源手机确认因缺 Raw/Token未验。当前627 QA包未含本轮改动，不是正式签名交付。
