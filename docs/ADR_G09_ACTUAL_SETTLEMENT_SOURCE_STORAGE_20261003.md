# G09 实际现金原件比较：存储增量合同

2026-10-03 攻击实核补充（唯一串行后继 `01a1013f-371f-77c3-bca7-551e61e1126e`）：真实 private financial_migrations catalog、合成同 Keys/ManagedVault 包，先通过 VerifiedBackup 认证再运行恢复金融审计。错误比较及 facts/orders/confirmations/terminations/settlements/cash_records/aliases 七个单独截短，均用真实 prepare 生成比较/指纹/ID（错误比较另重 ID/SHA），保留原 capsule，恢复拒绝且 sentinel/目录不变、公开精确读取和业务备份拒绝、Journal 原文不变。首次测试 InUse 是夹具未释放 Ledger 的锁，修正后日志 `.runtime/g09-settlement-source-recovery-public-red.log` 实际 1 passed/1 failed、exit101：失败是同毫秒全自洽 body+capsule 替换被恢复接受，**是产品安全期望的有效 red，不算恢复拒绝已闭合**。

已确认的可信边界：新来源记录、capsule、哈希及 rowid 都是同一个可重写加密数据库内的本地证据。包认证证明使用提供的恢复码认证了该包，不证明它是此前本人确认的那份数据库；拥有数据库解密/写权限且能重新生成认证包的主体可以制作另一全部自洽历史。真实试验先保存同毫秒追加前的合法 preview，再追加订单/确认/终止及第二条实际现金，确认完整 preview，最后同时换成早前 preview 与相应 capsule：普通恢复接受、旧确认内容不同。不得把换名后的威胁边界观测测试通过当作修复 red，也不能通过第三个同库哈希、UI bool、扩大时间 floor（会破坏合法同毫秒后来发布）声称解决。

需要独立于可重写包的信任输入，才能拒绝这种替换：例如本人已在可信位置保存的原始备份指纹，或事先可信且私钥不随数据库/恢复包给出的签名发布锚与统一发布序列。新机器如何取得可信公钥/指纹、离线可用性、凭据恢复与原发布顺序必须另立认证/恢复 ADR 并获需求决定；本增量不擅自改变现有恢复协议或引入外发服务。当前把完全自洽重写列为明确未闭合边界；不承诺已防止有密钥主体伪造历史。可继续独立合并、历史列表和本地只读功能，但后续层必须保留此限制，G09/真实安全交付不放行。

2026-10-03；MC-00/05/09/10/12/13。Import 拥有本人声明原件，FundSettlement 拥有既有结算，Journal 拥有现金。遵守[核心 ADR](ADR_G09_ACTUAL_SETTLEMENT_SOURCE_20261003.md)。不构造应收、不新增或修订结算/现金。

新 `fund_settlement_source_reviews` 在明确确认事务按需安装，带不可变触发器；不改 schema5、旧收据或旧审计的无新来源字节。Draft 只接受精确 owner/account/profile、账户原件 ID/SHA、独立声明金额/截止/定位映射理由和既有 cash_event_id/cash_account/currency；不接受 UI catalog/fund、事实金额或 cash_current。复用 `fund_pending_source::source/evidence` 审计配置、原件及订单四前缀；实际所选现金绑定须已经发布且属于对应本人基金配置，不能输入任意现金 ID。

预览冻结真实结算 receipt rowid、订单 identity facts/canonical orders/confirmations/terminations、Journal cash_events rowid 和 cash_source_bindings rowid。既有 `receipts_prefix` 验证结算原文/Journal/别名；核心 KnownSettlement 的 fact_seq 使用真实 rowid，cash_current 来自所选现金账户按冻结发布记录、知识时间重建 Journal heads。原件声明与现金比较仍由唯一核心 compare/assess/merged_cash_complete 决定。split 只比较所选腿，不要求整个订单已结清，不推导剩余未到账金额。

确认事务重算完整当前预览，因此同毫秒后来订单或现金发布也使新确认 stale；同 ID 完整内容重试先返回已经审计的原收据。历史按冻结前缀重放，当前单独比较；ById 完整精确返回，30 条分页和旧配置原件读取允许 readonly 恢复，prepare/confirm 仍禁止恢复写入。

另存不可变 publication capsule（真实边界、配置与事实指纹），与收据 body 独立核对。严格早于审阅时刻的已审计订单、结算、Journal 和别名不得被截短；现金所需订单/确认/别名必须在该前缀。**本地 capsule 和 SHA 不提供外部签名信任**：攻击者若能同时重写整个加密数据库和所有相关证据，需要独立讨论可信锚；不能把本文当成同毫秒恶意恢复已验。下一必须在内部存储恢复测试模块使用真实 private catalog，先公开恢复 red，再验证重哈希比较、七前缀及同毫秒替换攻击。已有外部测试 catalog 私有编译错误不算产品 red，不扩大公开 API 只为测试。

当前仅公开基本存储、真实 Journal 修订、分次、历史和良性恢复证据。新增来源完整合并/恶意包/历史配置列表仍待验；认证 Native、正常父 UI、功能审阅和新 App 另层实施。G09 与 G01–G24 均未完成。
