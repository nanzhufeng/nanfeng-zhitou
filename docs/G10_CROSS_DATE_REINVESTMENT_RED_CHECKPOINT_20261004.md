# G10 跨日期权益与确认：公开 Ledger 真实 red 接续

2026-10-04；串行编码者01a10442-b74b-7602-91f0-e7ef43a3594c；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。完整G01–G24继续，当前仅第一公开行为red成立，尚未生产实现或green，不以零费税金标收缩终态。MC-00/04/12/13，候选合同见ADR_G10_CROSS_DATE_REINVESTMENT_20261004.md。继承既有资金/独立权益来源与金融冻结，不增虚构现金腿。

前一G04已完整收口：G04_SETTINGS_DRAFT_LIFECYCLE_CHECKPOINT_20261004.md与g04-settings-draft-evidence-01.json新20 SHA零差；7最终/相关旧报告币2/tsc02、相邻29属base微调前；普通App9646F985/resourcesA2000989/781源码inputs零差/21.01s/6094响应窗hiddenhelper/finally0。不是Native偏好保存/本人GUI/平台Key/安装发布。三入口当前998552/167051/166233字节以及原997172/165807/165310和所有更早suffix保持，G04 manifest不得重采。

当前源码storage portfolio_returns/scoped/mixed_factors.rs要求 rights.effective_ms=confirmation_date_ms=order_date_ms=nav_date_ms；core ReinvestmentLeg及UI只有at_ms一个时点。直接删等式会使UI来源审查和权益FX语义不一致，必须新版本和分列时间。独立确认原件允许较早独立权益日期，正常净资产/原冻结收益已成立，才测试新归因。

唯一新测试fund_reinvestment_factor_tests::frozen_cross_date_rights_use_entitlement_fx_not_confirmation_fx复用公开Ledger路径：USD现金1000，基金100份NAV2；225独立权益25USD，250确认新增10份NAV2.5，末110份NAV3。EUR FX200=.8、225=.82、250=.85、400=.9。原opening960/closing1197/PNL237/无外部流断言均先通过；coverage冻结后新NAV应94.5、dividend20.5、FX122、total237，当前NAV Null实际失败。不是编译/环境red。独立权益不能由终点倒算，确认FX.85不能冒权益FX.82。

.runtime/g10-cross-date-reinvestment-red-01.log为唯一原运行，exit101；test profile unoptimized+debuginfo固定D缓存，编译2m41s，实际1failed/0passed/0ignored/167filtered，业务0.50s；整个静默期保持同句柄90735，没有重启或并行。运行已结束，无产品测试/App/helper在运行。runner手工apply_patch，cargo.ps1/真实taskArgs数组/jobs1/stack8388608/testthreads1/LASTEXITCODE/finally。后继不要重跑red制造进展，必要后续使用适当已有Release测试配置，先核真实既有缓存和合同，不复制缓存。

仅修改新ADR、旧storage再投测试文件与新runner/证据：新增mutation8，独立FX225=.82及crossdate期望；旧invalid mutation5从249改为未来251，以继续测试权益晚于实际确认的实质无效日期。原零费/实际费税/旧恢复等断言未弱化。当前尚未计算v5：测试只写候选字段reinvestment_at_ms断言，core/storage/UI尚无此字段实现。旧测试文件SHA与费用28 manifest有意差，旧清单不重采；G04新20全部零差。历史g10-reinvestment-v2-adjacent.log原SHA119cefea…未恢复，历史保护false/单例授权true，不冒恢复。

下一同一跨日期主能力继续：先实现并验证公开Ledger零费第一金标，然后复用现有v4独立毛权益/实际fee/tax/净额与完整原件来源，核费用实际时间语义后覆盖跨日期非零实际费税；不能仅以零费green转其他小任务。候选v5保留at_ms为权益换算时点、新可选reinvestment_at_ms为确认时点，旧v1–v4缺字段省略字节保持。权益/确认都在区间内为第一步；权益在from前/期内权益期外确认/独立未到账与端点权利必须核净资产当前来源如何计入，防双算，另立实质输入边界而非永久Unknown。不放宽audited_sequence/raw/identity/closing-prefix/coverage/FX审计。须完成core/storage/正常+readonly恢复/实际NativeJSON/actualDTO UI/旧版本相邻/tsc/源码绑定普通App后才称该子闭环完成。

所有原24行、跨日期/独立未到账/双端转移/定存实际本金利息/既有证券fund_contribution_legs/allocate及additive/general mixed仍保留。G03新KeyWindows8仍P0，禁旧A-B循环/旧B/清910/明文Sessionfallback；真实资料许可/准确率/可信锚/本人GUI/凭据/签名发布缺层仅暂跳。唯一串行，不回复只读协调线程；无子代理/并行coder/父Git/worktree/reset/clean/缓存复制，全部源码测试文档临时脚本手工apply_patch。60仅收口、70前唯一显式同主线实际模型/强度后继，等ready后才操作产品。所有环境禁止connectedAndroidTest。
