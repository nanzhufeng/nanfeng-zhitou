# G10 独立权益收益进入 G12 会议：红灯与首层兼容

2026-10-04，唯一串行编码者01a10687-628d-7df1-b1ab-83903ca72a7d，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。MC-00/06/12/13；Return Engine拥有冻结收益策略与来源，Journal拥有本期复盘及本人会议归档。不改变算法/schema/旧冻结。完整G12与G01–G24未完成，当前只是首层兼容，绝非主要链完成。

## 当前已确认事实

G14正常恢复UI/App主要链见G14_ABSENT_ORIGINAL_RECOVERY_UI_APP_CHECKPOINT_20261004.md。原完整24和串行图已读。旧会议正常收益→复盘→归档、精确收益历史和草稿生命周期早已实现并有旧普通GUI收据，不重写或重复这些代码。此次实时缺口为MeetingWorkflow新query、meetingWorkflowRead和meeting_calendar.rs归档校验全部只接受fund_assets_v3；已经支持的非零独立权益收益fund_entitlements_v4不能进入本期链。

新增MeetingEntitlementReturn.contract.mjs直接消费旧实际Runtime完整general-entitlement actual01，不手造冻结DTO；USD/EUR完整v4收益逐项按原期间/币种/精确scope匹配。ui-red01退出1，实际matchesMeetingReturn=false。公开Storage现有完整meetings_with_history_scale夹具抽成meetings_with_policy；原两个旧测试仍显式FundAssetsV3，新增FundEntitlementsV4测试。storage-red01编译成功14.63s，0/1零ignored0.71s，真正prepare_meeting_archive返回“期间复盘的身份、日期、范围或币种与会议不匹配”；不是编译错误。

首层修改只扩大两处既有精确匹配，允许v3/v4并保留原owner/期间/币种/精确scope/复盘来源/版本门禁；不允许legacy/trade_date策略。ui-green01实际v4冻结匹配退出0。storage-green01编译1m19s、1/1零ignored1.95s，包含原完整归档版本/隔离只读恢复与重开、来源损坏拒绝。Storage新夹具只有现金与空groups，不能冒真实非零独立权益、费用或FX的会议主链；完整一般mixed实际Native夹具必须继续用于后续。

## 必须继续的主要链

MeetingWorkflow新建query仍硬编码fund_assets_v3，尚未修改。下一本人明确选择新收益策略、预览携带精确策略；复用旧冻结则携带旧策略，不能重算/解释旧v3。继续原公开Runtime：已有非零一般mixed独立权益、原费用实际日期/FX来源→完整期间覆盖→新收益冻结→本人复盘→精确会议归档→锁Offline/重开/只读恢复，所有完整冻结对象和来源原字节保留。再原正常MeetingWorkflow/InvestmentReviewPanel/MeetingCalendarPanel完整input与实际预览token/本人确认绑定，读取历史归档及精确来源。不是仅allowlist两个字符串就完成。

参考实际源码：apps/desktop-mobile/src-tauri/src/identity_general_mixed_tests.rs::native_general_mixed_entitlement_case，现原时间200→400与真实月历不匹配，需要在隔离新夹具中用实际月历边界生成全链，不能伪造归档period或改已冻结DTO绕验。原金标USD157/EUR263.2、权益28/24.64、实际fee-4/-3.46、term_sources2均保留；新实际期间独立金标须解释。旧contracts在crates/storage/tests/meeting_calendar/contract.rs（由identity_workspace_contract.rs引用），calendar::core::period用真实月历，旧正常路径见G04_ORDINARY_RELEASE_MEETING_ACTION_DRAFT_JOURNEY_RECEIPT_20261001.md及V06_MEETING_WORKFLOW_VALIDATION.md。

当前普通App仍608517A7/resources2CF502B6/813inputs，仅包含已完成G14阶段，不包含本轮会议后端/前端兼容。尚未原会议完整UI、tsc或新App，不冒包含。功能审阅会议原行也待全链分层同步。所有Rust固定D/jobs1/8388608/testthreads1/finally；Node2048单进程。所有shell显式真实checkout，所有手工编辑apply_patch，禁并行coder/subagent/worktree/reset/clean/缓存复制/connectedAndroidTest。

三入口原字节保持1024058/194804/186184，47组全历史suffix/原24/25保护330正式持续保留；旧唯一日志事故限定false-true不阻工程、不冒找回。G14旧evidence01保作旧快照，本文静态纠正G14检查点路径简写及audit suffix后另出02，不覆盖原manifest。真实来源/本人GUI/newKey/可信锚/异机/签名只跳具体层；完整24继续，G23V10独立后置。G03Windows新Key8P0禁旧A/B、清910、Sessionfallback，正式数据/凭据/设备不扩大。

产品操作停止于真实context59.0，Rust/Node/本人App均无本次在运行；之后只静态文档、审计与唯一接续。起始1262全部WIP保留，当前1266（新增两份测试及两份检查点）。后继先等.runtime/g12-meeting-entitlement-handoff-ready-01.json，ready前只读，不改文件/产品操作；就绪后核真实env模型门禁、完整本doc/G14doc/原24/串行图，再唯一串行继续正常会议实际全链及完整目标。不回信只读主线，不以首层green或此检查点结束。

唯一后继01a10698-bb68-7860-b82a-d0801abcdefe已用实时主线model=gpt-6.1-sol/thinking=medium显式创建；创建后双ID模型门禁exit0/targetVerified，wait_threads确认active/inProgress/error=null，正在只读等待ready。静态收口context60.95，未因累计rawTokens派发，原编码者不再执行产品操作。三入口保持原字节，后继从ready及本检查点接续。
