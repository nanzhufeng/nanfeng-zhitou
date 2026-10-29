# M3 ETF 原持仓数量与成本比较策略

2026-10-11；MC03/09/12/13/14/15/16。ROOT只读协调，writer01a12a40唯一执行；完整MASTER仍Active，M3前不跳M4。

## 问题与决定

原Ledger/证券目录及原投影已有ETF，但单条比较、覆盖及audit_facts的支持条件只接受Stock。直接把Etf加入共同判断，会使历史ETF Unknown被重新解释或导致旧认证恢复包审核失败。

采用明确比较策略版本：无cost_proof和v2保持原STK/Long/单位乘数/Stock语义；新本人登记Etf回执使用v3，支持STK/Long/单位乘数且精确映射到本人稳定Etf。当前Stock继续产出v2，不改变其既有合同；未知策略版本审核拒绝。覆盖报告增加comparison_policy_version=3，但仍非持久化事实、source_scope_complete=false和partial。parser版本、Raw、解析hash、Schema、金融算法、原账本与事件均不改。

策略版本与local_policy中的原成本算法版本分开。v3复用原Ledger.read_at/PositionProjection与原账面成本，不由来源校准；数量与成本金额分别比较，数量差异与成本差异不得互相掩盖。已交收成本缺条件仍待补。STK、symbol及人类名称均不自动分类ETF；使用本人已登记原件、精确Conid/币种/报告时点和原Trade/Cash确认账户关系，来源分类与用户映射各自保留。

不扩FundUnit、Short、非单位乘数、非STK/非SUMMARY、杠杆计算或交易功能，不声称全ETF/全账户/完整Query/生产IBKR支持。来源未映射、缺本地、缺来源及不支持继续呈现中文状态与原因，不补零。

## 冻结与恢复

实际旧v2 ETF Unknown由生产改动前原公开Runtime正常登记ETF、确认独立买入、归档来源并生成。原Runtime的Backup/RevealRecovery保存原认证包；没有手造旧Receipt、改数据库行、伪造parser版本或将新规则降级冒称旧事实。变更后经原RecoveryPrepare/Confirm进入本人只读恢复，冷重启后明确重开恢复工作区，原公开Receipt/List读取和认证审核通过，旧JSON原字节/sha、状态与金额精确相同；只读写入仍拒绝。

同命令查询仍在现有幂等分支返回已保存回执，再按其冻结版本审核；原分支不改。本轮实际验证新v3冷启动同命令精确返回、改变映射同命令冲突拒绝及新命令伪造kind拒绝。旧v2仅在原认证只读恢复库实际冷读；未将其提升为可写主库，也不冒称旧可写主库升级同命令实测。旧无proof路由保留原代码语义，但真实v1包实物仍缺。

正常单条消费者接受2/3、拒未知策略，数量/成本显示中文；覆盖同样拒未知版本和完整旗标。恢复页明确历史v2 ETF不支持语义不因当前能力升级，拒未知版本，blocked加入epoch清理及渲染门禁。原功能审阅ibkr_month_parsed_source同步，无新导航；原件/技术详情保持折叠。

## 验收、回滚

独立买入2份×100加fee1，字面预期成本201；与broker成本201匹配，202只成本差异，数量3只数量差异。原公开Runtime和实际DTO、认证旧包恢复、组件、两ABI QA构建/实际验签分层证据见[M3 ETF交接](M3_ETF_POSITION_CURRENT_HANDOFF_01a12a40.md)。真实IBKR、完整Query、旧真实v1、手机与正式发行不借工程绿灯。

回滚仅撤本ETF策略/版本审核、消费者与功能审阅增量，保留原1743WIP、Raw、旧回执和账务；v3回执一旦保留，不可悄悄用旧审计器忽略其版本。历史恢复材料只在隔离合成证据目录，不外发。
