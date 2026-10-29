# G10 一般混合组合恢复：共享读取事务修复

2026-10-04，唯一串行编码者01a1055f-31fa-72c1-ab80-cfd53e1f029b；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后接管，真实env双ID门禁启动/阶段均exit0且targetVerified，双方实时gpt-6.1-sol/medium。MC-00/04/05/12/13，承接G10_GENERAL_MIXED_STORAGE_CHECKPOINT_20261004.md及ADR_G10_GENERAL_MIXED_FACTORS_20261004.md。起始1223完整WIP保留，无父Git、子代理、并行coder、worktree/reset/clean或复制缓存。完整G01–G24与G10尚未完成。

## 已确认根因与最小修复

没有修改engineering_trade_sources或trade.id。ledger_workflow确认本来就按trade.id在同一事务保存来源，normal摘要也已读取成功。diagnostic01 Rust1m15s、0/1零ignored/.99s将prepare错误定位summary；diagnostic02 Rust1m16s、0/1/.97s定位summary_returns；diagnostic03 Rust1m19s、0/1/.97s定位return_replay_source/return_opening。失败尚未进入financial_recovery的账户来源查询，前任token疑点没有证据。

financial_summary::audit持有一致读取事务，冻结收益重放调用证券、公司行动与行情读取；这些读取助手不检查事务所有权，又调用unchecked_transaction。独立公开financial_prefix_reads_share_the_callers_transaction_without_committing_it有效red04 0/1/.12s，底层SQLite明确cannot start a transaction within a transaction。action_application助手最小改为autocommit时才自行开启/结束事务，否则复用调用方事务；prefix-green05完整5/5零ignored/.48s，但storage-green06仍0/1/.99s，不能冒完整恢复已修。

继续核同一调用链，securities::read_book和market_intake::read_snapshot同样无条件开启事务。两项公开合同red07各0/1，底层同一SQLite错误；没有放宽来源校验。三个助手统一仅结束自己拥有的事务，调用方事务的提交/回滚与一致快照仍由调用方拥有。临时诊断在financial_recovery.rs、financial_summary.rs、scoped.rs全部手工移除；既有manifest验证scoped无新增差异，未保留产品stderr或底层私人SQL输出。

## 最终证据

storage-final08固定D缓存Rust1m19s、1/1零ignored/1.53s：一般USD1023→1047/PNL24及price20/NAV2/grossInterest3/tax−1/FX0；EUR818.4→945/PNL126.6，account121.7/fund4.9及FX101.9+2.2=104.1，actual-day net1.7只为独立收据。旧无general版本冻结原bytes/报告、普通重开、同Keys readonly prepare/confirm、readonly重开全部通过，恢复工作区写入仍拒。不是异机、本人资料、真实机构来源或可信锚验收。

adjacent-final09固定缓存Rust3.75s，financial_action_prefix_contract5/5/.47s、market_intake_contract8/8/.69s、securities_contract9/9/.62s，均零ignored。新公开合同观察已有事务在成功及拒绝后仍由调用方持有，调用方可rollback，读取不发布记录；既有冻结拆股、分红、市场来源及证券身份合同全保。

legacy-final10 Rust33.76s、1/1零ignored/.38s。修复旧lib夹具遗漏新可省略general_factor_version，填None不增加序列化字段；旧完整freeze bytes/audit/后来现金/重开维持。新纯读取未知general版本拒且无total/accounts/funds金额，旧无字段报告不静默选择新算法。不是旧Pair或真实旧库的额外验收。

## 下一唯一主要闭环

直接一般mixed实际Native JSON sources→prepare→false finish→reprepare显式finish→contribution→lock拒/Offline重开；独立USD/EUR及定存gross/tax来源，唯一原日志marker提取实际DTO。随后原contributionRead/FrozenContribution绑定general版本、来源fingerprint/冻结前缀，中文可读金额和source审阅、未知/错配版本拒、功能审阅，不新增常驻键；必要相邻、tsc、当前scripts/app.ps1 -Mode release/inputs零差/隔离响应窗finally清理。当前前端没有general类型/校验/展示，Native专项尚未新增，没有本轮UI/tsc/新App。前任A1733514/resourcesFD476B41不能冒当前源码。

继续完整原24行；一般基金期间资本双腿仍被明确拒，须贯通既有fund_contribution_legs/allocate及settlement双腿；证券期内交易完整来源合同也需继续。不以本存储绿灯或永久Unknown结束完整mixed/G10/G01–G24。

## 保护及执行边界

新audit .runtime/g10-general-recovery-audit.py。入口首prepend前1012116/181854/176033及前任1011227/180651/175287、更早1010431/179544/174666和全部历史suffix保持；新startup使20组suffix可核，完整24行保。前任22只允许scoped_legacy_contract.rs夹具/旧版本断言差异，其余21零差；前任Native/UI/App30零差，转移22既有scoped/legacy/identity_workspace三意差，旧33仍只有FrozenContribution/featureReviewCatalog两意差。25保护330正式零差；原manifest/log不改不重采。旧唯一g10-reinvestment-v2-adjacent.log原SHA119cefea未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true只限既有事故，不冒恢复也不阻工程。

阶段由存储恢复转实际Native/UI/App时重新context_gate及原主线模型；不因累计rawTokens接续。后继须等待.runtime/g10-general-recovery-handoff-ready-01.json，未ready不改文件/产品操作，本任务停止产品后唯一交接；不回复只读协调主线。

静态收口：存储阶段结束时context58.4 OK后显式创建唯一后继01a10574-b53a-7773-bf8b-de929a49b9f8，创建后真实双ID门禁exit0/targetVerified，双方gpt-6.1-sol/medium；wait_threads确认active/inProgress且先等ready。当前context60.54 WARN，无新产品操作；全部测试会话已结束/无本任务GUI进程，WIP最终1225。只完成证据绑定、全suffix/保护核验与ready释放；本轮Native/UI/App确实未验，后继直接继续完整主线。

所有源码、测试、临时脚本、文档均手工apply_patch；Rust固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/taskArgs/LASTEXITCODE/finally，Node2048单进程concurrency1内存/timeout停，所有环境禁connectedAndroidTest。G03新KeyWindows8P0禁旧A-B/旧B/清910/明文Sessionfallback；922/910及873未归属不作容量满或可删；房产私募保险Bible首版不做。真实许可准确率、独立可信锚、本人GUI/newKey、安装签名发布只跳具体缺层，其余已授权工程持续推进。
