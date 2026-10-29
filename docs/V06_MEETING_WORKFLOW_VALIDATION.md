# V06 会议连续收益、期间复盘与归档验证

范围97c85a1、ADR-088，基线b2ae833，MC-06/12/13。MeetingWorkflow仅串接原收益与人工复盘组件，候选锁定Scope精确ID、币种、(from,to]与固定时差；行情/FX/NAV时效沿原默认并明确核对。保存收益后才进入正文，正文保存回填精确复盘ID，会议摘要/预览/确认仍独立。

## 实现与证据边界

PortfolioReturnsPanel加入可选上下文/保存回调及串行取消请求；InvestmentReviewPanel加入可选精确收益上下文/保存回调。独立入口保持。已有本期收益可从最近20份中按精确范围/币种/期间选择并审阅，数量限制显示；原历史按ID读取保留。退出不删已确认记录。

只读复核指出最初使用meeting_view不能清理预览；现为追踪实际Native收益/复盘token并调用原finish(publish:false)，退出与阶段转换均串行取消。Ledger仅对研究请求透传原错误。取消遇到Native明确已失效/已take的确定错误才清除本地token；网络、身份与未知错误保留流程和提示，不把未知结果当取消成功。

QA `.runtime/validation/meeting-workflow/`。baseline-red.cjs.log为旧固定EXE缺少候选连续入口的真实行为红，基线7账户、5旧复盘、3类型决定、1卖后计划、2旧收益与1会议归档。首次ui.cjs.log停止于测试探针未截获token，未生成新收益/复盘/归档；保留失败日志。ui-resume.cjs.log第二次也未取到token。probe-meta.json证实Tauri invoke不可写/不可配置，React当前分支preview为null而alternate为真实预览。修正QA仅遍历两分支并取最新prepared_ms，未改产品接口；probe只预览后退出。ui-final.cjs从实际组件预览状态读取Native令牌，前5组通过后等待归档成功提示超过15秒。archive-readback.json已确认精确candidate/review/parent及v2落盘，会议回读约10082ms；未重复提交。ui-complete.cjs从该已确认归档续做剩余合同，慢视图等待45秒。

frontend-exit-recovery.log含TS/前端构建通过；build-exit-recovery.log固定EXE成功。无Rust或迁移变化，沿用迁移35；前轮Native22不列为本轮重跑证据。539源码由build-source绑定。context_gate仍缺全局codex_thread_token_audit.py，未改全局。

## Windows连续路径

ui-final.cjs.log前5组与ui-complete.cjs.log续跑合并result.json最终10组通过：自动携带/锁定参数，收益预览编辑与退出不写；收益已由原接口取消后的退出恢复；UI收益独立确认；收益/复盘实际旧token退出后拒绝与复用既有收益；UI人工复盘确认后回填且未自动归档；UI归档第2版；所有旧金融/研究/冻结来源保持；重启；独立恢复只读；返回主库。

新增收益 `29c1cbb2a2dfd00e39e8693b1d95360d`，新复盘 `943629f6d672e51b70f44fdf613b1b43`，同八月候选归档第2版 `1f53d0d918b97582669eeaa6a91aee93`，独立恢复 `2f02323a26bd9a26fdafc8e47ca391d6`。前轮计划f4c12aaa079a2759bba8646ecc9416fb与第1版归档保留。原收益owner给出期初/末231、金额盈亏0 CNY、TWR0/1，严格XIRR容量限制保留。本人复盘引用旧类型决定，期间外/范围外状态保持。

7账户现金与完整成交数组、所有基金/研究/估值/AI/观察/同步、旧5复盘/3决定/卖后计划/2收益/会议第1版逐对象一致，未添加金融事件。三张return-preview/archive-preview/archive-recovery已目视审阅，原收益缺口和确认阶段清晰。已回主库清理自有进程，迁移仍35，不降级；旧恢复与故意冲突保留。53份Bible原字节一致。

539source SHA-256 `65e9202ca2d53091ee5d9fb6d3175f10596a59ecd2143380b86a0bc758a10576`，固定EXE `fa11989cdfb977f0a62e5bedafebfaffa1ff8414b9489a35c855b9ac7d5ababa`。final-binding.json提交后绑定commit/clean/source/EXE/handoff；没有把前轮Native22当作本轮重跑。

## 待办

本轮仅解决候选到原收益/复盘/归档的连续交互。已观测会议完整回读约10秒，后续优化需复用完整性审计而不能降低来源验证。计划版本化纠错/撤销、规范卖后价格及基准表现、归因与全执行覆盖仍为总控必做。未连接真实账户/API/AI，未碰Android，未推送或发布。
