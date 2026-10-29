# G18 正常到期现金与两端来源更正：实际 Native 检查点

2026-10-04，唯一串行编码者01a106de-7a13-7010-90db-5ed52d51475a，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。G17 ready=true后接管，真实env模型门禁启动及派发前均gpt-6.1-sol/medium、exit0/targetVerified。MC-00/06/09/12/13；Ledger/TermDeposit拥有现金绑定与修订，Summary拥有汇总，界面仅输入与呈现。本轮只完成下述Native范围，完整G18和G01–G24仍未完成，不能以局部绿结束。

## 实际公开链与独立金标

新增identity_term_matured_tests.rs，通过原send_finance/Runtime::act公开路径：合成USD账户期初1000，归档中文IBKR活动报表原raw，line8已确认支出-100→未确认开户拒→本人确认本金100、1月1开户/1月3到期；line10已确认到账102→未确认结清拒→本人明确Matured/1月4/实际利息3/税1/扣费0。实际到账102=100+3−1，利率保持未知，非银行真实原件。

本人两端来源更正preview：原line8/10，替代line9/11，修订本金120、1月2开户/1月5到账122；精确版本/token确认，预览不写现金/原完整定存bytes保持，确认后六cash为两旧腿、两冲销、两新腿。独立金标1000−120+122=1002，本金120/支出-120/到账122/实际利息3−税1=净2、已结清未收回本金0；无第二账户混入金标。四份公开ActivityCashImportReceipt精确原eventID/fileSHA/行号及旧reversed=true、新false；重复confirm already_confirmed、旧draft版本拒，原FileSource完整摘要保留。

SummaryRead按现有设计强制绑定当前known_ms，不把两次实时query/rows/fingerprint差异冒完整零差。本人未确认SummaryFreeze拒→确认该次实际query/fingerprint冻结→SummaryHistory原完整bytes保存。锁Offline重开→同device/Keys Backup/RevealRecovery/RecoveryPrepare/Confirm只读→再次锁Offline/List/Open：每次完整DepositView、全部cash_events、cash view、整个summary_history bytes相同，当前summary独立total1002；原FileSource完整file对象一致且明确is_object防空值假相等。readonly拒更正preview/confirm。未冒异机/newKey/真实材料恢复、本人金融GUI或生产服务。

NF_G18_MATURED_WIRE=1逐次直接serde_json::to_string实际Response原序列，29份wire不删除字段，actual01为1959893bytes，binding01绑定native05原logSHA及actual SHA/bytes。只输出合成安全回包，不输出Keys、恢复包/材料；TempDir自动回收。

## 红灯、根因与最小修复

native01为STATUS_STACK_OVERFLOW；native02最小entry/runtime/account_preview标记证明不是测试函数入口即溢出；独立native_term_activity_archive_single_authenticated_request red01单次合法身份归档也溢出，定位FileArchiveActivity落入原act_general大分派。接入已有act_narrow_finance：归档活动、FileSource、ActivityCashImportPreview/Confirm/Receipt/Cancel、TermDepositRead/Open/Settle、ImportedSettlementCorrectionPreview/Confirm/Cancel。保原身份/撤销/离线/只读门禁与execute_context实际领域调用；readonly只补FileSource和ActivityCashImportReceipt读取，不给写授权，不扩大栈、不改金融算法。

native03栈崩溃消失后正常失败：最小夹具英文不符合入口已声明中文ACTIVITY_V5（完整链raw一直是中文）；以及闭合本金小计None被错误unwrap。只改最小夹具匹配支持格式，断言实际projection.outstanding_principal0和无positive本金小计；不放宽识别、不把None改生产0。native04失败为实时SummaryRead强制更新known_ms，改为实际公开freeze→完整history验证，不剔除DTO字段。native05去全部诊断probe，release lib编译30.65秒，2/2零ignored、1.12秒、exit0。原失败logs不改不重采。

## 当前边界、保护与后续

尚未补完整公开PortfolioReturnSources/Prepare/Finish及原利息费税贡献收益链、原更正前FrozenSummary保持、只读四份导入回执整对象恢复、全部新窄路由身份/撤销/只读相邻合同；需要下一执行者在此同一完整主要G18闭环内继续，不重复提前支取旧GUI。原G18_EARLY_WITHDRAWAL_NORMAL_REOPEN_RECEIPT_20261001.md已有真实隔离GUI，不冒首次实现。

TermDepositPanel既有DepositReconciliationCard已呈现settled_cash_corrections两端历史/根/登记/raw凭证，430行附近预览已呈现四组旧根及替代fileID/SHA/行/账户/日期/金额；不要沿G17历史缺口假定定存也缺。下一完整读原Panel、TermDepositUtc.interaction/Panel.contract、实际29wire与精确request，再用正常表单/默认未勾/独立本人确认/全部request/token/来源历史验证。具体缺字段再补产品，不用无条件fixture/删raw/篡改FrozenDTO。readonly恢复显示完整对象并验证无写。收益/来源链补全后功能审阅、相邻Node2048单进程concurrency1、tsc、固定D普通App更新和隔离真实窗口响应/finally清理，回完整24继续。

当前普通App仍G17的819inputs/EXED510F9DB/resources8038ABE9；本轮Runtime修复未构建入普通EXE，不能称当前App已含本轮代码。无Node/UI/相邻或新App证据，真实银行原件/准确率/许可/本人GUI/可信锚/异机/newKey/生产服务/签名仅阻具体层，不能停其余工程。

启动1275全WIP保，新增测试后1276；三入口1024058/194804/186184原bytes不改，混CRLF/LF保持，禁prepend/全篇重编码。48历史suffix和完整24行保持，25保护/330正式文件零差；92前任证据除本轮identity_client.rs意图修复及旧featureReviewCatalog两个历史意图快照外保持。唯一旧g10-reinvestment-v2-adjacent.log当前SHA890DD3A3不等原119cefea，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true只是原事故，不冒恢复、不重采原manifest、不阻工程。

Rust仅scripts/cargo.ps1固定D:/CodexBuildCache/nanfeng-zhitou-target，jobs1/RUST_MIN_STACK8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally。所有shell显式真实checkout或apps/desktop-mobile，手工apply_patch；禁subagent/并行coder/worktree/reset/clean/缓存复制。主线只读协调、任务消息不授权回信。G03新KeyWindows8P0仍禁旧A/B循环/清910/明文Sessionfallback，922/910和873未归属不冒满或可删。G23V10独立后置，房产/私募/保险首版不做，connectedAndroidTest永久禁。

实际context59.99后停止产品操作，之后仅静态审计/证据/检查点/唯一接续，不因累计rawTokens派发。后继先等.runtime/g18-matured-handoff-ready-01.json ready=true，再真实env双ID模型门禁exit0/targetVerified、完整本doc/G17/G20/G12检查点、三入口byte0约5KB分call/原24/串行图/MC00/06/09/12/13；context_gate当日真实自己rollout位置参数，60仅静态收口、70前同actual模型唯一后继。完整目标继续，不以本Native绿或prompt结束。
