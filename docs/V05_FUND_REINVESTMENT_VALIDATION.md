# V05 基金分红再投验收

2026-09-09；基线41e2d909，范围提交33a4813；MC-04/05/12/13，ADR-076。本地再投闭环完成，完整V05未关闭；成本尾差基础修复是下一必做。

## 改动与既有所有者

身份共享make_order和原基金申请选择增加reinvest_dividend。再投明确来源金额与distribution_ref，独立确认文件必须匹配该来源编号、候选ID、确认份额/金额/NAV及日期；归档、预览、取消、复选确认沿用原流程。来源编号按明确字符集保存，以基金身份和来源编号生成既有source_dedup，数据库原唯一约束阻断同账户基金重复再投。重复原文件返回原ID，重复确认/重复发布不追加事实。该边界不宣称能识别无统一编号的外部跨平台重复资料。

FundOrder/Confirmation、fund_position_projection及fund_cash_effects::InternalReinvestment保持唯一所有者，未复制份额、成本或现金计算；未新增schema。book_cost随确认再投资金额增加，但不表示外部投入增加。不另外新增CashDividend，不生成普通现金；现金桥明确Unknown，完整分红收益统计未实现。来源原文、当时投影、旧收据和对账继续可审阅。新可选Draft/Wire字段在缺省时不序列化，保留旧记录原字节；已含新字段的再投记录不能盲目交给旧deny_unknown_fields读取器，保留兼容版本或独立变更前备份，不删除历史降级。

恢复共享门禁此次实际发现缺口：此前prepare_fund_order可在恢复Ledger生成候选，archive/confirmation prepare/finish也未统一调用financial_writable。四入口现已统一先检查；prepare虽然只读计算，也按恢复仅审阅合同拒绝。此前V05“双层只读”笼统表述应收窄，不能由Native/UI阻断推定这四个Ledger接口已覆盖；本轮首次以四入口定向断言补齐。

## 验证

- 功能红灯：共享身份入口拒绝明确ReinvestDividend；red.log保留。恢复红灯：recovered.prepare_fund_order没有拒绝；green.log保留，未移除断言。
- 最终身份20/20；基金现金效果2/2；Native29/29；TS、前端及固定EXE构建通过。
- 身份黄金：申购20得10份，再投4得2份，最后12份/book_cost24；外部效果20，内部再投4，cash_dividend_entitlement0。取消候选与确认、未确认份额不变、错来源拒绝、同文件重试原ID、重复确认及重复来源不追加、旧确认快照不变、重开/恢复与四入口只读覆盖。
- Windows9项通过，两个截图已目视检查：UI选择再投及来源编号→候选取消→候选确认仍9份→独立确认预览取消仍9份→复选确认11份/book_cost22/现金分红应收0→重试/来源唯一性→独立新声明matched→重启→恢复只读。订单行仍显示其原锚点日期对账difference；新独立声明的matched不覆盖旧锚点或旧收据。
- Windows合成基金订单审阅事实9→14（候选、原文、确认、两次取消），独立基金资料5→6；原文件与收据逐项保留。原基金订单事实均存在，FX冻结、研究/估值、AI、监控、同步事实一致；普通账户现金1093/799/6995和成交8/1/1完全不变。
- QA目录 `.runtime/validation/identity-fund-reinvestment/`。权威storage-final.log/cash-effects.log/native-tests.log/build.log/result.json；自有EXE及回环服务finally退出，9349/17365无监听。context_gate仍因全局审计脚本缺失失败；未修改全局工具。SQLCipher VirtualLock1453与链接器提示如实保留。

## 已确认限制：下一必做的版本化成本修复

独立cost-tail.rs调用当前v1公开project：申购1份成本0.5、再投2份成本0.5、全部赎回3份价值1。字面期望剩余成本0；实测shares=0，book_cost=0.0000000000000001，realized_pnl=0.0000000000000001。cost-tail-red.log保留失败，不把该红灯混入通过数量，也不以本轮整除黄金宣称完整成本正确。

总控已明确安排紧接本轮的独立基础闭环：新版本全部赎回直接分摊剩余成本、部分赎回保留明确舍入；旧v1 Receipt/Confirmation/Anchor及工程缓存按原版本重放、冻结字节保真。不能直接修改旧project使所有旧收据漂移。本轮未改变v1算法，也没有隐藏或“修正”历史数值。

V05其他未完成项保留：转换、费用、撤单/失败、份额调整、真实平台来源、基金现金桥和资产身份去重。真实数据/账户/API/外部网络/设备分支未执行。

## 产物绑定

固定EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`；SHA-256 `18eb74fb553d0ab4f5ff219ed7bd39288bb3f431951f43145da09af395c96e1f`。

源码 492 文件，清单SHA-256 `0204c72202631790dbc38c5913619babe7953773001e659bfcaa72fe4025355b`。最终Git/交接绑定见QA/final-binding.json。

来源编号 `SYN-DIV-1788966555539`；订单 `26ab9b146656c623f45652681931699a`；确认 `68c3943dc55a83a5f133c26bc8a7f5ad`；新声明 `7fd537ff9288ff3c181b382b1c6e29f1`；恢复 `4cd2923ea1e6aef529876be825422fde`。

## 后续闭环（2026-09-09）

上文记录的v1尾差现已通过独立v2当前算法修复，旧v1历史保持原样；见 [成本版本验收](V05_FUND_COST_VERSION_VALIDATION.md)。原红灯仍是v1事实，不删除或改写。
