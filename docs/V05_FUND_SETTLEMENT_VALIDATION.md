# V05 基金独立结算与现金衔接验收

2026-09-10；基线c6c9938，范围提交575adfe，ADR-079，MC-04/05/12/13。本轮单确认/单现金事件的本地衔接闭环完成；完整V05及总控计划未完成。

## 唯一事实与实际金额

fund_settlements仅拥有原始结算资料及基金确认到现金事件的不可变链接，不拥有余额。events::append和新append_tx共用一个现金日志实现，cash_commands/cash_events继续是唯一现金所有者；基金确认只提供资格与确认金额，实际扣款/到账日期、金额和可选费用来自独立结算原文。新建与关联二选一，归档或取消预览均不产生现金和链接。

迁移28增加cash_source_bindings、fund_settlement_files、fund_settlement_receipts及不可变/唯一触发器。现金来源别名属于events owner：关联已有人工现金后，该来源命名空间+稳定编号不能再经公共append/append_tx或SQL插入新根事件。回执对订单、确认、现金事件及owner/source/source_ref分别唯一，no_replace覆盖这些冲突键。append_tx→bind_source_tx→回执保存同事务；新别名要求账户当前可写，历史别名仍按原记录审阅。

实际现金正负方向由已确认基金类型决定。缺确认、已终止、内部再投、未结算、缺实际日期/金额、身份/币种/确认指纹不一致均不发布现金；费用未知保留Unknown，不当作0。预览显示确认金额、实际净额、费用、直接差额和费用后未解释差额，差额不会隐式生成调整或改基金成本。实际结算可以早于基金确认，日期须晚于现金账户期初且不在未来。

现金账户视角用既有FlowKind::External表示流入/流出；基金侧External只相对基金范围；尚未把基金资产纳入总览时组合FlowKind::Uncertain。没有自动给cash_analysis写External分类、计算组合TWR/XIRR、补FX或把基金净值塞进总览。

## 预览、失效与历史

预览绑定精确来源、订单/确认、账户币种、现金日志及账户版本指纹；确认时重验现金来源和当前有效现金头。源码中新增Native统一结算上下文失效规则，位于Finance入口且早于恢复/切换/handle_*分派：进入结算准备/归档清除其他Runtime预览、Ledger现金/文件临时预览及ActiveControl切换预览；其他非只读操作先撤销结算预览。只读查询保留其有效预览，身份/锁定/恢复边界仍阻止写入。

界面编辑账户、衔接模式、目标现金、顺序或理由会清显示预览和复选；账户切换先清旧现金候选。结算和确认日期以设备时区可读显示，毫秒值保留在详情。没有新增常驻导航。

新建现金和来源链接都不可变；已有现金以后修订/冲正，当前回执行显示cash_revised_or_reversed_review_required，冻结现金record及原回执不跟随改写。不因当前冲正而破坏历史/备份审计，也不自动重建第二笔现金。

## 定向证据

- alias-red.log真实复现：已有人工事件被来源认领后，同来源仍可再创建现金。公共入口及SQL根事件门禁修复后绿色。
- native-cross-red.log真实复现FundPrepare→FundSettlementPrepare→旧FundConfirm仍能成功；同一请求序列和反向ResearchPrepare失效测试转绿。
- 核心3/3（core-final.log）：既有基金cash effects兼容，独立实际日期/金额/费用及未知费用、未确认/终止/内部再投、错身份/币种/确认来源、账户External与组合Uncertain。
- 存储31/31（storage-final.log）：现金日志8、身份23。新身份测试实际包含最终回执触发器失败后cash_commands/cash_events/cash_source_bindings均0、重试成功且幂等；新建与关联的独立算定余额；历史截止前余额；Link后人工冲正、旧回执保真；重开及实际恢复Ledger三写入口拒绝。非独立多项测试计数，不把单条复合测试扩报为多条。
- Native30/30（native-final.log），含交叉预览、未复选拒绝和恢复只读；TypeScript、前端、固定EXE构建通过。
- 默认feature下events_process_contract为0项，未列为进程故障验收。一次测试错误使用私有write_domain导致编译失败，改为公共write封装；身份测试初次跨循环倒退记录时间失败，改用递增测试时钟，未放松现金历史前缀规则。SQLCipher VirtualLock1453/链接器提示保留。context_gate仍因全局codex_thread_token_audit.py缺失失败。

## Windows真实路径与新增合成事实

Windows10组检查通过，QA result.json；两截图created-cash-settlement.png、linked-cash-conflict-recovered.png已目视审阅。固定EXE替换前用旧EXE捕获35条基金订单工作流事实、8份资料和原账户/其他领域事实，新程序迁移后逐项比较保真。

只新增一个独立CNY现金账户和SET基金样本。1000期初→独立申购实际扣款102（确认金额100、费用2）创建唯一现金后898→人工已有赎回到账1.9后899.9→界面关联该事件仍899.9、现金记录仍2条→冲正人工到账后898、当前链接争议且两个旧回执原样。界面验证编辑理由清预览/复选、取消零写入、两种方式复选发布和跨模式重复拒绝。新实际结算与确认保留不同原始毫秒值，不从确认字段复制。

重启和独立恢复重读结算/现金保持一致；恢复UI无写入口且直接请求拒绝。原3账户现金1093/799/6995、成交8/1/1及既有研究/估值/FX/AI/观察/同步事实保持。基金工作流35→41（两笔候选及各自确认文件/确认）；基金资料8→9。另新增2份结算来源、2条结算回执/来源别名及独立现金账户3条现金记录（扣款、人工到账、人工冲正）；原基金事实保留。

未使用真实资金/账户/API/设备或外部服务；仅既有17365回环身份服务。自有EXE及服务精确PID退出，9349/17365无监听，cleanup.log留证。原库、备份、恢复副本及失败日志保留。

## 限制、回退与绑定

本轮限单确认对应单个正值实际净额的现金事件，不覆盖合并扣款、分笔结算、零净额及批量分摊。现金分红产生流程、转换、复杂费税/份额调整、基金整体资产去重与总览、真实来源、完整收益边界等V05余项继续开放。新建外部来源现金的更完整纠错入口仍应复用规范现金修订流程；本轮Windows演示的是关联已有人工现金后的冲正，没有伪装验证所有纠错方式。

迁移28后的主库不可强行交给不识别新链接/来源防重的旧程序；回退使用匹配版本及独立变更前备份，不覆盖/降级现库或删表。

固定EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`；SHA-256 `6bc4c4e978a1ba03a87d714a79768c251db1f3c0157768853e31f43ac29e9f17`。
501源码manifest `c5cef55032ce9b4852bd3207d9b24db50c12e5128a55e0da598a18681d341e25`；构建前后逐文件一致。旧EXE `f69e62707e0327fdb8dafa442caecf91bae7c22530f5df3cee493f8fef4513e1`；旧基线JSON SHA-256 `432bd28b13edd61ee341137aa2aafbb191340b63b82a440ea41c989b05f82925`。QA `.runtime/validation/identity-fund-settlement/`；最终commit/clean/交接绑定见final-binding.json。

现金账户`c524935c43841792aba2c7a2d33f2e4f`；基金`SET_1789006616496`；声明`8d36977e69bb708470a074ac6d97e322`；订单ada0e725d1b40101e2f911331bdcd8c6, 9f153e5707bf6430580722abc5004909；结算回执2105b469b792930da138d2c0491ad48f, fdab14ee423a6eab5e5acbb8e13a3b3c；恢复`8d8c3a2d8687597571cef80d75ad45bb`。
