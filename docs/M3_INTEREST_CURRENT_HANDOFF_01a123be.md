# M3 利息来源入口与八对象精确缺口

2026-10-10；唯一writer01a123be，ROOT只读。完整MASTER范围保持，不转M4。本轮沿MC-03/09/12/13/15-M3补利息来源入口；没有新金融算法、币种换算或利率计算。

## 当前闭环

原BrokerMonthEconomicSource仅fee/PIL，ParsedSource虽有interest数据但没有利息确认入口；新增入口合同首先4/4因入口/输入缺失失败。现在复用现有低频卡支持Interest，保留源正负、原币账户、explicit UTC、Internal和source/hash；原预览/本人勾选/确认/同token完整回执/加密pending不改成自动写入。不新增常驻导航。设置功能审阅复用ibkr_month_parsed_source项同步入口及留存建议，旧说明仍保留。

原private_task_drafts typed pending仅允许Fee/PIL；增加Interest，严格限定四种原Interest类型且Internal；不能存冒充利息的Other Fees，未放开CapitalFlow/Transfer/Dividend。新增Native共享Fixture子合同通过公开Runtime wire保存真实加密pending、取消、正负确认、重复幂等、同token冷回执及pending冷读。无真实身份/真实IBKR；不操作原AVD或主手机。

- Native `m3-interest-01a123be-native.json` exit0/complete/sourceStable，55.54秒，正2.75/负1.25，现金独立常数1000→1002.75→1001.5，每确认仅一个新事件；原token重复不重记，冷开回执精确。私有log SHA ede69afb77626049a0b9ee64bfc5f8b82562d35f709b046e5bcff1c963010e9b。
- 最终前台 **14/14、0skip**，7.6866998秒，`service/m3-interest-serial-final-ui-01a123be.log`。利息入口4、自己的实际Native DTO正负2、既有fee入口4与fee/PIL未知pending竞态4；Native DTO只在service私有，前台bridge/checkpoint仍模拟，不称App真实生命周期。
- TypeScript noEmit exit0；单个Node子进程2048，最终明确test-concurrency=1。早先合并10/10命令未显式串行，保留日志，以最终串行14/14为执行门禁证据。
- 实际Native DTO初次2/2失败于回执仍写旧费用/退款类别；修为利息收支，最终两个DTO场景通过。Native业务RS指纹当前0差；其7项声明输入中只有前台这处文案与生成时1差，Native旧字段标签不当作当前UI验证。不是完整依赖图，当前UI由最后串行合同证明。
- 固定D缓存、jobs1、原提交内存start6979321856/stop3758096384、600秒门槛保持；Native最小10770468864。仅Native合同编译，没有当前ARM/App/QA包/手机/签名交付；既有Market设备证据不重跑、不冒当前源码验证。

## 八对象：已有入口、证据与准确余项

| 对象 | 当前公开入口与关键已有证据 | 当前实际缺口 |
|---|---|---|
| 成交 | BrokerMonthTradeArchive→FilePrepare/FileConfirm；原Native source_assertions与storage/modules/broker_month_trade_review_contract已有原件/人审/解析与确认合同 | 不能以解析计数当成交入账；当前真实券商来源/首次真实对账及手机完整旅程未验，不泛称整个成交后端缺失 |
| 持仓 | BrokerMonthParsedRead/Rebuild→BrokerMonthSourceAudit.positions；standard_sources原件改版/冷读/只读恢复有数量成本字段证据 | 该月档来源卡尚未接来源持仓与本地持仓投影的首次对账入口/回执；源值审阅不是已校准仓位 |
| 现金流 | 同ParsedRead/Rebuild+cash_flows审阅；原经济Kind::CapitalFlow/Transfer及Mapping/Review/Confirm已有backend seam | 当前卡和typed pending未支持两kind；需要明确本人选择外部资本/内部转账及原币映射，不能借Interest Internal默认代替 |
| 分红 | BrokerMonthDividendSource+BrokerDividendPrepare/Confirm/Receipt；原正付、多腿、负更正、mixed period Native/存储链已有证据 | 真实producer/手机完整旅程与来源覆盖按对应证据逐项核；PIL独立补偿，不是普通权益，既有已绿链不重跑 |
| 费用 | BrokerMonthEconomicSource fee+Review/Preview/Confirm/Receipt；原Native fee/冷checkpoint与本轮相邻4+竞态4绿 | 当前ARM/App生命周期/真实来源层仍未验；不泛称缺确认功能 |
| 利息 | 当前Interest卡+原经济Interest wire+typed pending；本轮正负Native/重复/冷读+真实DTO前台闭环 | Broker Paid/Received已证；Bond两别名、真实来源/ARM/手机还未分别验，不称所有Interest已放行 |
| 公司行为 | ParsedRead/Rebuild→corporate_actions审阅；原standard_sources含quantity字段，Ledger既有CorporateApplication接口 | 月档公司行为来源尚未绑定原公司行为预览/本人确认链；不能把source FS数量或文本自动转换正式事件 |
| NAV | ParsedRead/Rebuild→nav_snapshots审阅；原standard_sources NAV末值及不可变Parsed回执有证据 | 当前卡仅来源NAV；未见此月档本地组合范围/估值时点/币种覆盖匹配的首次NAV对账回执，不能用现金余额替代NAV或补零 |

上述各source入口共同已有storage standard_sources与原Native八类各1非空固定fixture，不重跑那组或把本轮空envelope月钟当八类完整Schema。官方材料缺失只跳真实来源层。下一最大可闭合断点是现金流现有backend→明确边界的正常用户入口/检查点；或先核本地positions/NAV对账seam，防止重复既有Generic对账。当前本任务不再启动下一业务。

## 预算与交接

同步前SELF **WARN63.21% / 有效370055 / context>=60%**，原编排/forkAdapter真实证明与阈值不变；按ROOT要求仅完成当前利息最小闭环，停止后续源码/构建/测试/设备。最终门禁另留收据，不用同步前值冒终态。不自建任务、不消息ROOT。完整M3/MASTER未完成，原月钟收据与所有失败日志保留；无需为unit全当前字样重编译或重复114秒等待。

最终原SELF门禁 **WARN64.95% / 有效379622**，模型/权限guard再次targetVerified/permissionsMatched，`.runtime/android-identity-qa/m3-interest-01a123be-final-gate.json`；收口总收据`m3-interest-01a123be-closure.json`。该门禁在本段仅文档回填前实际执行，之后不再业务写入/构建/测试/设备操作。功能审阅最终已改为真实工程通过、正常App/ARM/手机/官方来源仍待验。

保留全部WIP/原库/冻结档案，无reset/clean/stash/commit/push/release、connected*AndroidTest、安全/记忆改动。回滚只撤本轮Interest类型/卡/typed pending分支与新增合同，保留Fee/PIL及全部前任WIP。原月份能力独立见M3_SYSTEM_CLOCK_CURRENT_HANDOFF_01a123be.md；新业务源码后不将旧月钟声明0差冒完整当前构建。
