# G10 独立权益进入真实月历 G12 复盘与会议

2026-10-04，唯一串行编码者01a10698-bb68-7860-b82a-d0801abcdefe，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。启动及Native阶段实时双ID模型校验均gpt-6.1-sol/medium，exit0/targetVerified。MC-00/06/09/12/13；Return Engine拥有收益与原金融来源，Journal拥有本人复盘和会议。完整G01–G24未完成；本轮Native绿不替代完整正常UI/当前App。

## 正常策略选择

新增MeetingPolicy.interaction.mjs。原组件没有策略选择，实际ui-red01退出1；MeetingWorkflow新增明确v3/v4选择，未选禁继续，读取来源精确携带所选策略、原范围和真实期间。旧冻结续用仍直接携带原完整冻结对象进入InvestmentReviewPanel，未重算/解释旧v3。ui-green01策略与旧精确历史续用共2/2、零skip，总11033.6358ms；tsc01退出0。策略未在功能审阅journal原行同步，须完整链后补；未新增常驻按键。

## 实际金融事实与独立金标

原identity_general_mixed_tests.rs夹具抽成native_general_mixed_calendar_case；旧四参数入口传monthly=false，旧时点/策略/返回JSON形状保持。新native_monthly_independent_entitlement_review_meeting_recovery传true。先core::period生成2024-01自然月UTC真实from=1704067199999、to=1706745599999，再t(n)=from+(n-200)*(to-from)/200生成所有金融事实/独立原件/实际费用税款/FX/知识日期，绝未篡改冻结DTO或伪造会议期间。

金额、数量、事件顺序、端点价格/NAV和逐事件FX仍原独立手算：opening USD1219/EUR975.2、closing1376/1238.4、profit157/263.2；price20/18、nav113/101.7、dividend28/24.64、interest3/2.7、fee-4/-3.46、tax-3/-2.69、FX0/122.31。账户22/119.91、基金135/143.29；原件父子、rights28→fee1/tax2→net25再投10份、两笔资本费用、定存两份来源均保留。日期跨度会改变严格收益率/容量状态，不把旧XIRR率称为新金标，资金盈亏与实际事件换汇逐项独立断言。

native01错误选bin，0tests，只是命令错误；native02 lib编译E0603私有civil_from_days，改用已有chrono日期API；native03业务真红“基金预览过期或身份不一致”，因为按月历放大了预览到确认间隔，修正仅monthly分支相同操作时点，未改产品TTL；native04真红“报告币、业务/知识时点或时效无效”，31天超过原market/FX一天门禁，改合法1天时效、月历两端实际报价/会话日期，NAV保持合法31天。native05最终release lib编译31.43s、1/1零ignored13.44s，exit0。所有日志保留，不冒前四次通过。

## 公开 Runtime 完整链

真实portfolio_return_sources→prepare→未确认拒→完整同源期间覆盖声明→finish→contribution。然后公开InvestmentReviewPrepare/Finish：完整人工正文/原收益精确ID/下期行动与真实due，未确认拒后重新预览；完整sources.returns等于原冻结。公开MeetingPlanPrepare/Finish保存真实月历计划；MeetingArchivePrepare/Finish本人摘要、精确reviewID、真实period、原preview_token，未确认拒后新token明确确认。archive.review完整bytes等于原review，锁定拒读→Offline重开保持原完整归档。

两币归档后公开Backup/RevealRecovery→RecoveryPrepare/Confirm→只读MeetingView/原收益精确读取；与原完整归档/收益一致，MeetingFinish只读拒写，锁定拒读→Offline/List/Open再读两币完整对象仍一致。仅同device/Keys本机恢复，不冒异机/newKey/本人GUI。

g12_monthly_wire逐次直接serde_json::to_string实际Response，保持Native字段顺序；audit native从native05提取两币22份sources/return_preview/return_saved/contribution/review_preview/review_saved/plan_preview/plan_saved/archive_preview/archive_saved/reopened原wire。actual01共5390750bytes，binding01绑定原logSHA；解析只存盘/统计，不全文进上下文。另保原完整recovery四次回包在actual.recovery.passes；这是serde_json::Value旧捕获，若UI需要恢复来源指纹，须另从实际原Response提wire，不删除字段或弱化指纹。包与材料不进入日志，TempDir正常自动清理，未为UI保留材料。

## 唯一下一主闭环

当前普通EXE仍前任G14的608517A7/resources2CF502B6/813inputs，不含本轮会议兼容或新策略。尚未原正常MeetingWorkflow→PortfolioReturnsPanel完整实际query/choices/reviewed/reason/coverage→InvestmentReviewPanel全部正文/actiondue→MeetingCalendarPanel精确summary/archive/confirmToken与历史/readonly重挂。必须严格核完整实际请求及原Native预览/回包，不用无条件fixture应答；实际对象不改字段、不排序重算来源、不合成替代。UI行动ID可用受控crypto.randomUUID对齐实际333...原id，用户正常日期输入须按实际UTCdue核对；所有正文/收益范围/覆盖声明原字段完整对齐。再功能审阅journal原行、相邻UI/旧Native夹具、tsc、新普通App source绑定和实际窗口/hiddenhelper/finally，之后回原完整24选择较大余项，非停于局部green。

原正常会议/草稿/精确历史早有实现，不重复写；参考G12_MEETING_ENTITLEMENT_LINK_CHECKPOINT_20261004.md、V06_MEETING_WORKFLOW_VALIDATION.md和G04_ORDINARY_RELEASE_MEETING_ACTION_DRAFT_JOURNEY_RECEIPT_20261001.md。原旧A/B不能运行；真实资料/许可/本人GUI/可信锚/异机/newKey/签名仅阻具体层，完整工程持续，G23V10独立后置。

## 保护与交接

startup实际-uall1266全WIP保，三入口1024058/194804/186184原字节保持，48组全历史suffix/原24行保护；25保护SHA及330正式metadata零差。前任唯一失损旧g10-reinvestment-v2-adjacent.log限定false-true仍为事故，不重采原manifest或冒恢复。新.runtime/g12-meeting-monthly-audit.py保存startup、prior、entries、native、capture/verify；前任meeting20在本轮开始逐项零差，现MeetingWorkflow为意图变更。workflow02 hard_errors=[]。所有手工apply_patch，固定D/jobs1/stack8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally；Node2048单进程concurrency1。

本执行者在真实context59.43完成native05与actual提取后停止产品源码/测试/构建，仅静态收口和唯一同模型后继。不因累计rawTokens派发。后继先等.runtime/g12-meeting-monthly-handoff-ready-01.json，ready前只读、不改文件/产品操作；ready后实核env模型、完整本检查点/前任G12与G14/原24/串行图，继续唯一串行。禁subagent/并行coder/worktree/reset/clean/缓存整树复制/connectedAndroidTest；所有shell显式真实checkout，不回信只读主线。三入口混CRLF/LF不全篇重编码，不用脚本prepend，以新检查点/ready路由。

唯一后继01a106ad-9cff-7833-b860-ef2b44af9f66已按派发前实时主线model=gpt-6.1-sol/thinking=medium显式创建，创建后双ID校验exit0/targetVerified；wait_threads确认active/inProgress/error=null，已开始只读等待ready。静态收口真实context62.15，不再产品操作；最终当前WIP1268，原1266路径全部保持。完整UI/App及全部目标由唯一后继继续，本文不冒已完成。
