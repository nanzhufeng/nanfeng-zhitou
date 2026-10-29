# M3：旧通用现金域的显式审阅与正常继续

2026-10-08；对应MC-13、M3来源确认和原现金Journal。当前仅公开SDK验证，不表示Native、UI、ARM或手机已接通。

## 范围与唯一所有者

原 `Ledger`、不可变现金Journal和 `cash_source_bindings` 保持所有权。仅支持已有同刻集合均为 `ibkr-flex-economic-event-v1` 的原generic域，以及此域经本审阅追加的新版本。旧分红writer域、混合旧域、改正事件等未覆盖，不能将拒绝称为全部旧版兼容。完整同刻集合上限64条，超过上限明确拒绝，不截取部分集合。

原先不同稳定来源ID但同额同刻的新事件只有拒绝保护。新的公开路径为审阅准备→独立本人确认→现金预览→第二次本人确认；两层取消均不写金融事实。审阅不是金额／日期配对，也不授予全局排序许可。

## 绑定及新事实

审阅绑定原owner、账户和币种、精确外部账户、选定Raw及其SHA/parser/最新版本、稳定来源记录、完整人工映射、同刻active事件集合及seq/id/payload SHA、原现金和完整现金／trade前缀、来源别名前缀、本人单行理由和五分钟有效期。许可只存在Ledger内存，成功准备现金预览即消耗，错误使用也消耗；重开或统一清理预览归零。改源／映射／竞争／只读切换的完整合同仍须补，不把代码检查等同于这些全部已测。

新写入明确使用 `v2-reviewed-order` 证据，沿审阅的旧generic域分配原Journal下一order；不重写旧记录、旧域、旧版本回执或冻结报告，不假造时间，也不归一所有排序域。确认事务再次核对来源占用、最新Raw、来源别名、现金及trade前缀；使用原现金事件和原绑定表保存审阅见证，不新增表或账本。

新证明保存同刻事件引用而不递归复制旧证明。准备预览仍显示完整事件集合。见证与现金事件在同一事务提交，回执核对独立见证与完整重放的同刻集合；不是只验证payload哈希。理由、nonce、owner、mapping、来源及时间结构均须符合范围，错误证明不能进入正常现金或原组合收益读路径。验证器仅处理新generic `v2-reviewed-order`，其余旧版本保持原读逻辑。

历史现金前缀按新事件seq之前的完整记录重放。历史trade成员以不可变 `recorded_ms <= prepared_ms` 为边界，使用原validated_list排序和完整字段重建financial_prefix，不使用执行日期猜记录时点。事后倒填或同刻新增导致该边界不明确时拒绝，而不改变原证明；此时间边界还需专门合同。原冻结报告字节未更改，读出新坏证明时不得默默继续计算。

## 验证与剩余

### 2026-10-08 来源绑定及历史成员补强（01a11bb7）

在原公开不可变Journal与CashSourceBinding接口新增错误source_bindings_prefix样本，取得回执仍接受的有效红灯。集中验证器独立重建：仅当前owner/account、pre-review现金seq中的事件、binding.recorded_ms不晚于prepared_ms；排序沿原source_bindings，不复制/修改事实。因本次见证引用当前新现金事件，其seq不属于前缀，即使prepare/确认同毫秒也排除。正常以后记录的别名和旧执行日期但晚录入trade不重定义旧证明；后加倒填或同刻trade成员歧义不能加入旧批准前缀。

新增公开SDK合同覆盖same-clock引用集合缺/多/重复/错ID/seq/hash、错误owner/time、review错误mapping/account/Raw/stableID/token、原review及后续现金preview的有效期、冷开/显式discard、readonly恢复对象拒绝、Raw修订、独占ManagedVault锁拒第二写者、同一原Ledger的其他正常交易改变financial_prefix后confirm零额外cash事实。前缀含预先独立别名的合法审批和同毫秒commit仍可继续，只有最终胜出review写见证、nonce重试幂等、真实重开保持。

边界：不绕原独占锁制造第二同时写者；source-bindings-only竞争变更及Native Runtime真实目录切换仍待下一层。倒填/同刻trade样本的新trade通过原SDK保存后使读回拒绝，原现金事实保持；不能把该confirm错误称为新trade零写入。已有错误夹具（private API编译失败、第二ManagedVault InUse）均保留，不计业务红灯；真实Raw/金融数据不参与。最新SDK实际收据及下阶段边界见手机动态交接，不把旧包视为本次代码证明。

公开SDK有效红灯：合法旧generic同刻独立来源仍被拒；两个哈希合法的错误financial_prefix样本仍被回执接受；合法原FundAssetsV3范围的收益入口绕过Ledger.source验证而接受同一坏证明。错误seq类型、移动引用、不可变触发器、crate-private接口和无明确范围的收益夹具失败均独立保留，不计业务红灯，不删除触发器或修改旧事件。

最终9项目标合同、原多腿1、原经济事件1、原单净额4全部通过，零ignored。公开Journal／原绑定API仅在隔离tempfile/TestKeys新增坏样本，原事件没有UPDATE。最终收据 `.runtime/android-identity-qa/m3-legacy-review-green-return-01a11b58.json` 及同前缀adjacent三收据；库存仅证明所列源码稳定，不当作依赖图。

Native命令、原月档表单两次确认、ARM、当前新包、手机尚未实现／验证；旧3dce仅代表先前多腿层，设备仍627、AVD保持closed。无真实Raw、Token、用户资金事实或外部发布；PIL、负修订、全面去重、8对象及完整MASTER均保留，M3先M4。
