# V05 已保存未确认基金订单终止验收

2026-09-10；基线650bf190，范围提交c5becef，ADR-078；MC-04/05/12/13。本增量本地闭环完成，完整V05及总控计划仍未关闭。

## 事实与读取边界

唯一不可变事实FundOrderTermination存储在fund_order_terminations，身份迁移27追加该表及互斥/不可变触发器。LocalWithdrawal仅撤回本地待办；SourceCancelled/SourceFailed保存独立来源声明，不证明平台在线真实性，也不向平台发请求。原订单和确认保留，不通过reverses或全局过滤实现终止。

公共confirm_tx/terminate_tx及SQL触发器双向互斥；INSERT OR REPLACE同时检查id及order_id，不允许换ID替换旧事实。来源批次编号按精确订单关联，不跨订单错误去重。同ID同事实重试成功且不新增记录。终止原文仅归档、取消预览都不写终止；确认先完成或终止先完成时，另一预览发布失败。已终止订单的迟到确认原文仍可归档，界面显示冲突并禁止发布确认。

共享lifecycle用于行状态和在途数；规范读取验证互斥，投影/现金/对账承接同一规范事实。待确认/已终止订单本就不产生份额和现金，不改变成本v2。业务生效前仍Pending。known_ms仅约束终止的recorded_ms；旧订单和确认的知识范围由上层前缀裁剪，不宣称完整双时态引擎。

终止前缀只由内嵌FundReconciliationReport.termination_end拥有，默认0并省略0，Receipt/Anchor外层不重复维护。旧前缀0和旧指纹字节保留，新非空终止上下文才扩展指纹。冻结收据/锚点按自身前缀重放；当前工程对账缓存按最新终止事实失效，不能将旧缓存当当前值。本地撤回复用原候选冻结身份锚点，不要求当前profile仍启用，资格由不可变订单及事务Pending检查决定。

## 定向验证

- 状态红灯red.log：旧行缺少显式Pending。guards-red.log复现换ID替换旧终止及跨订单同批次误拒绝；cache-red.log复现新终止未使当前缓存失效。均有对应绿色契约。
- 最终存储42项：终止5、身份22、持仓缓存4/独立进程1、对账缓存8/独立进程1、现金效果独立进程1。覆盖身份/账户/catalog/fund/来源/审阅者错配、双向竞态、预览取消、幂等、生效/记录时间、原文未发布、来源失败与取消、重开和实际恢复Ledger只读。
- Native29项通过，新增终止预览未复选拒绝及新入口恢复只读门禁；TypeScript、前端构建、固定EXE构建通过。identity-final.log、guards-final.log、shared-final.log、native-final.log、build.log为证据。
- identity-external.log曾因测试丢弃恢复结果后仍持有可写主库句柄而失败；改用financial_recovery::prepare/confirm返回的恢复Ledger后通过。未为该测试错误禁用主库幂等。一次Cargo目标名称错误未执行测试，不计通过。
- SQLCipher VirtualLock1453及链接器信息保留。context_gate因全局codex_thread_token_audit.py缺失失败，不以此冒充检查通过。

## Windows实际路径

固定EXE通过10组检查，见QA result.json。旧EXE事先只读捕获23条订单审阅事实、7份资料；迁移后的新EXE逐项精确比较旧文件、收据、Anchor/Confirmation和其他领域事实。实际UI完成未复选保存禁用、取消仍Pending、再次复选保存本地撤回；两个独立来源终止共用同批次编号而属于不同订单；归档不自动终止；迟到确认保留并拒绝发布；新业务日期声明的pending为0。

随后新增第4笔本地终止验证新冻结收据termination_end=3不随后续终止变为4；当前读取使用4。重启、独立恢复后新旧事实精确一致，恢复界面无撤回写入口，直接写请求拒绝。两张截图已目视审阅：local-withdrawal.png、source-failure-recovered.png。

有意新增4笔合成申购候选及其终止（2本地撤回、1来源失败、1来源取消）、1条预览取消、2份终止原文、1份迟到确认原文，以及1份基金声明。订单工作流事实23→35，资料7→8；原基金保持11份/成本22，普通账户现金1093/799/6995、成交8/1/1及FX/研究/估值/AI/观察/同步事实保持。

未使用真实账户/资金/平台API/外部服务/Android；仅既有回环身份服务。自有EXE/服务精确PID清理，9349/17365无监听，cleanup.log留证。所有原库、备份、恢复副本及失败日志保留。

## 产物与回退

固定EXE：D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe；SHA-256 `f69e62707e0327fdb8dafa442caecf91bae7c22530f5df3cee493f8fef4513e1`。

496源码文件；manifest SHA-256 `aef0e8ce7e208821989bb3233780c172746a8fe570d400c0d68c77abf5967e45`；构建前后逐文件匹配。旧EXE `a32eeed34d890ff977888f8cfb67fc34c88501900f57f483d6d72109bbb32d22`；旧基线JSON SHA-256 `944ec0bcac80acd08e743d9664eca26696b9fc8f1ec86fd58161a15cc005dce6`。QA目录`.runtime/validation/identity-fund-termination/`，完整commit/交接绑定见final-binding.json。

订单：6c2f7da20632dd1b0b03a4359faac8d9, 4aefc879b9c0945c9ba28b5ec79b9f0a, ec1195afe0592dec960fc6c28db72768, 23a7d4d96a42c148e5c817974a7513f9；新声明`fba3157dd86167bcb0d00a7e46ae50e8`；恢复`b01be2a365c5c691679c2a97d877c8ec`。

新迁移和终止事实不能交给不认识该事实的旧程序。回退应使用独立变更前备份/副本及匹配版本，保留当前主库，不降级覆盖或删表。下一增量由总控分派；转换、现金分红、费用、份额调整、真实来源、现金桥及资产去重等V05余项仍未完成。
