# G09 实际结算原件：精确现金事实比较

2026-10-03；MC-00/05/09/12/13；Import 拥有原件声明，FundSettlement 拥有结算事实，Journal 拥有唯一现金事件。唯一串行编码者 `01a1010f-3d49-7d70-b279-de2b09eab207`。完整 G01–G24 继续未完成。

## 已核事实与本地增量

`FundOrderConfirmation.confirmed_value` 是确认货币值，不是应收或实际到账。`fund_settlements::assess` 仅从独立 settled wire 的 actual_amount/date 产生实际现金口径；申购为负，赎回/现金分红为正。fee 缺失时 unexplained_difference 保持 None。split 每一笔有独立现金事件；merge 分配共享一个现金事件，cash_amount 是总额，不能按分配行重复相加。既有存储核验真实事件/别名绑定、分配合计及恢复，不另建现金真相源。

本增量比较独立原件明确声明的**一个精确现金事件**，不是整个订单的应收或结算总额。账户原件 ID/SHA、定位/映射理由、基金账户/配置、现金账户/币种、cash_event_id 与业务截止均须明确；存储应从既有已审计结算收据和 Journal 取得事实及真实发布前缀。核心复用 assess，分次只比较所选实际现金腿，不能把分次总额冒作该腿到账；合并须全部分配同现金根/账户/时点/方向且 actual/已知fee合计正确，完整后仅比较一次总额。缺分配、不完整来源/截止/金额、尚未 settled 均 Unknown；费用未知不会按确认值推算费用或应收。

合并完整性归现有 `fund_settlements::merged_cash_complete`，旧存储 `merged_complete` 和新来源比较共同调用；不保留两套分配算法。新比较协议独立转换金额明细时间为 integer_text，不重写旧结算收据。`cash_current` 必须由存储在同业务/知识/发布前缀的 Journal heads 审计得到，不能从 UI 传入；修订后当前 Unknown，当时冻结仍可复核。存储后续须冻结并核验结算 receipt rowid、Journal records/aliases 和订单/确认/终止的真实前缀；单有 collected_ms 或毫秒截止不证明事实完整，恢复不得接受截短前缀。

## 边界、验证与接续

先公开核心 red → 有金额独立样例、分次/合并、双截止/真实前缀、缺证据/错身份/重复事实/数值精度；再独立存储 prepare/明确confirm/幂等、冻结与当前、原件历史/完整ById、恶意恢复 → 认证Native DTO → 正常父UI/失联精确回读/功能审阅。源码未通过前层不冒后层完成。只读比较及独立不可变来源记录不创建结算/现金，不修订既有订单或唯一采用规则。新模块无 schema 迁移；存储阶段另核既有兼容边界。

已确认未到账的金额来源仍独立待补；不能以“确认值减实际现金”默认构造未到账余额。真实格式许可/准确率、本人金融GUI、真实旧发行receipt及正式发布仍需相应授权证据。只有外部条件阻塞时记录后继续其他授权 G 项。
