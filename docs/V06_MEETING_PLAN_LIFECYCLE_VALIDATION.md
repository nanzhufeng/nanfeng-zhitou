# V06 会议计划版本修订、撤销与恢复验证

范围5e3422e、ADR-089，MC-06/12/13与Bible14.10。沿research::meeting_calendar所有者，计划新版本保存原链/父状态/递增版本，撤销追加事实，明确恢复生成新版本。新版本ID生成新候选；旧范围、日期、候选和已确认归档保留，不自动继承已完成状态。

## 状态与兼容

只有当前有效计划可新增初次归档；历史已确认归档仍可按原期间/Scope/币种追加纠错。默认读取有效计划，历史版本和撤销记录可查。同范围/币种/频率最多一个有效链；撤销释放逻辑范围，恢复遇另一有效链冲突时拒绝。预览理由/复选、父head、单次token、事务游标和恢复只读不变。

迁移36将原会议schedule_key改为非唯一历史索引，保留id及(root,version)唯一/不可变触发器，原rowid及全部列逐字节复制。Plan新增可选revision字段，旧None省略；无撤销事实时沿原审计字节形状，保证M35来源/备份兼容。新的当前状态由原owner审计和事务游标共同维护，不增加金融算法或金融事件。

## 工程证据

QA `.runtime/validation/meeting-plan-lifecycle/`。storage-red.log为计划修订未实现的行为红。storage-green.log前2项通过，storage-complete.log最终3项：修订/取消/过期/陈旧预览/有效链防重/撤销/恢复/冲突/重开与只读，M35会议表到36所有原列/rowid/二进制正文保留及不可变/版本约束，历史归档在计划撤销并恢复为后继版本后仍可追加第3版。

native-test.log首次栈溢出，native-split.log仅拆测试步骤仍失败。诊断证明深层复盘保存成功，第一次MeetingPlanPrepare已生成预览，随后公共响应中账户读取成功、证券读取时溢出。量化Plan280B/Prepared176B/Fact16B/Archive272B/View176B/Request192B/Runtime7608B，而Response10784B。保留native-diagnostic/native-stage/native-stack-stage/native-read-stage日志。

将会议处理器各分支重复构造Response改为窄操作后单次构造公共Response；不减少账户、证券、回执或来源校验，不提高RUST_MIN_STACK或线程栈。native-single-response.log最小路径含临时尺寸探针2项通过；删除全部临时探针/诊断输出后native-final.log完整22项默认栈串行通过，包含修订/撤销/恢复、token/复选/上下文/锁定与只读、历史原来源。

TS与frontend.log通过，build.log固定EXE成功，构建前541源码build-source绑定。53份Bible原字节一致。context_gate仍缺全局codex_thread_token_audit.py，未改全局。

## Windows实际运行

ui.cjs.log/result.json最终10组通过：修订预览编辑/取消不写；新版本独立日期与原候选/归档保留；有记录撤销/重复及初次归档拒绝；撤销释放范围后新建、恢复冲突拒绝与明确恢复；被替代计划历史归档仍可修订；原全部金融/研究/来源保持；重启；旧M35恢复只读；新M36恢复只读；返回主库。

原月会计划f4c12aaa079a2759bba8646ecc9416fb不变。修订v2 `84ced0b1c74ebe767a29e08fdb6a721f` 改为2026-07起日历季度、固定UTC0、CNY；撤销状态v3 `46042ad99db3b386724b11c3a9a5a8b9`；同范围新链 `d2a23dea4e8ef43528c3f98abc2ff6f5` 后也有记录撤销；原链明确恢复v4 `0e8eb692f4c73dcd22b5b5f4e8b3982c`。当前Q3候选未到期、未继承旧月会归档。旧月会原两版归档保留，并追加历史摘要第3版 `cb0127fa370c0dcf590280ba15c8b6f1`，原期间收益及复盘精确ID不变。

旧7账户现金1093/799/6995/898/80/80/231、全成交数组、基金/研究/估值/AI/观察/同步、6版复盘/3类型决定/3收益及卖后计划逐对象一致，未新增金融事件。M35恢复2f02323a26bd9a26fdafc8e47ca391d6用新EXE只读打开，原1计划/2归档一致且拒写，未迁移旧恢复。唯一新M36恢复 `06130c08baa0ab9e68a9b2976c3b79eb` 保留4份计划、2次撤销和3版归档。

revision-preview/cancel-preview/lifecycle-recovery三图已目视审阅，版本/原链/固定时差/撤销保留范围明确。已返回M36主库并清理自有进程，旧备份恢复与故意冲突保留，不使用旧EXE降级现库。

541source SHA-256 `1680c3db8826007bd425a602ec9ab22c7e6cf2c89fcd416d805d4eaec3c67c50`；固定EXE `d828f622d75e20a662c06e0ba6229507031e3a1a548859255cacd1610ab1881e`；final-binding.json提交后绑定commit/clean/source/EXE/handoff、storage3/Native22/Windows10。

## 未完成总控项

卖后计划相同的有记录纠错/撤销随后独立闭环，规范卖后价格与基准表现、归因、全执行覆盖和会议约10秒完整回读优化仍必做。当前完成不代表MC-06或完整总控完成。未接真实账户/API/AI，未触及Android，未推送或发布。
