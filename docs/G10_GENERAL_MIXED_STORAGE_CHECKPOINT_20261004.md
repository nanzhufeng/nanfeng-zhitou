# G10 一般混合证券、基金与定存因子：有效红灯及恢复审计缺口

2026-10-04，唯一串行编码者01a10548-3547-7501-a577-272367db3c67；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后接管，真实env双ID门禁启动/派发均exit0，双方实时gpt-6.1-sol/medium。MC-00/04/05/12/13，ADR_G10_GENERAL_MIXED_FACTORS_20261004.md。起始1219 WIP，当前1222；不跑父Git、子代理、并行coder、worktree/reset/clean或复制缓存。完整G01–G24未完成，本轮合同全程红，不冒局部或总体完成。

已确认旧实际本金/净息和账户贡献正确，缺口是证券/非零定存与基金共同范围的完整因子。新公开合同general_mixed_security_fund_and_active_deposit_independent_pnl_and_factors通过正常公开API形成隔离身份、账户、买入、定存资金/结清、基金原件/期初确认/范围、证券报价与FX来源。期初1000现金−买入201−出资100=699；加证券220、未收回定存100、基金4得1023。期末801+240+定存0+基金6=1047，PNL24。独立因素price20/NAV2/grossInterest3/tax−1/FX0；已到账net2单独源收据，不再相加。不是本人银行/证券/基金来源或外部认证。

red01夹具无id函数编译失败；red02夹具基金期初声明NAV2与确认1.8冲突；修为完整20/10/2后red03有效业务红灯0/1零ignored/.58s：端点、PNL24、贡献24、net2先成立，然后general_mixed_factors.total null≠24。旧失败日志全保。

新Frozen可省略general_factor_version=frozen-general-mixed-factors-v1，只对有coverage和证券/非零存款的新freeze启用；旧缺字段保原bytes旧读取，未知版本返回未知issue。新ContributionReport.general_mixed_factors可省略。一般适配分离账户与基金来源；account_fx_split_components accounts_only只审计账本组件，additive原证券现金v1门禁保持，calculate_accounts才允许完整来源已核term flow。mixed_factors原v1–v7全范围路径保，calculate_funds复用同核但只认证基金小计。没有从残差造price/FX；gross息/tax/penalty来自冻结view_at/原现金根，原本金仍内部。一般fund-only当前拒期间fund capital legs，后继须继续贯通既有fund_contribution_legs/allocate双腿，不能永久Unknown冒完整mixed或总体G10。

storage01、02先复现general_mixed_deposit_endpoint_mismatch。financial_summary.rs596仅outstanding_principal positive时赋字段，closed0合法省略。新一般适配先冻结view_at完整证明principal0、row.issues为空、对应conversion空，才接受省略；不unwrap_or0吞Unknown。opening100精确匹配。本轮最终diag05绑定此严格代码，编译通过，不冒全合同绿。

storage03及最终diag05在恢复prepare之前均通过USD全因素、旧freeze无新版本/原bytes、EUR全因素及正常重开。EUR独立原件USD/EUR200=.8/400=.9、CNY/EUR200=.16/400=.27、USD/EUR310=.85：opening818.4/closing945/PNL126.6。accountprice18/grossInterest2.7/tax−.9/FX101.9/total121.7；fundNAV2.7/FX2.2/total4.9；generalFX104.1。actual-day net2*.85=1.7独立收据不加到closing-rate2.7−.9或FX。完整来源报告及旧freeze普通重开deepEqual通过；不是readonly恢复通过。

真实缺口：storage03 0/1零ignored/1.01s，诊断04 0/1/.99s/Rust13.00s，最终g10-general-mixed-recovery-final-diagnostic-05.log Rust1m16s、0/1零ignored/1.10s；失败在financial_recovery::prepare领域审计，未进入confirm。04曾加不可达confirm诊断，已手工移除。最终唯一阶段marker：GENERAL_MIXED_RECOVERY_STAGE prepare_error=数据操作失败 synthetic_trade_bindings=[("48c878fdfb9bd0ab8785aa635a89c8fa", "human-identity-finance-v1")]；正常l.read先成立。financial_recovery.rs prepare先verify，再validate_domain audit；audit268..306对非file trade直接SELECT engineering_trade_sources WHERE token=t.id。additive只检查期间trade来源，本夹具初始trade在期前，是否存在正确token/id绑定仍未确认，不能直接改生产/放宽审计或冒根因已定位。下一查真实来源绑定、只读schema/查询阶段，或换成完整公开金融文件成交来源；不绕过readonly、不用Storage DTO冒Native。

当前没有本轮Native、原UI/功能审阅、tsc或普通App证据。前任EXEA1733514/resourcesFD476B41与794inputs只绑定前任源码，不能冒当前App。下一恢复有效绿与旧bytes/version拒/必要相邻，再实际Native sources→prepare→false finish→reprepare显式finish→contribution→lock/Offline重开，唯一日志marker取DTO→原FrozenContribution版本拒/中文金额与来源/功能审阅→必要相邻、tsc、当前scripts/app.ps1 -Mode release、inputs零差和隔离响应窗finally清理，然后完整24主线继续。

静态收口：context60.79 WARN停止新增产品操作，仅等待已启动diag05结束后记录。唯一后继01a1055f-31fa-72c1-ab80-cfd53e1f029b已显式model/thinking创建，创建后真实双ID门禁exit0/targetVerified，双方实时gpt-6.1-sol/medium；wait_threads确认active/inProgress且先等ready。当前聊天不回复主线。新audit .runtime/g10-general-mixed-audit.py；入口baseline1011227/180651/175287、前任1010431/179544/174666及所有更早suffix/原24行保。前任30零差，前任22三意差仅scoped.rs/scoped_legacy_contract.rs/identity_workspace_contract.rs；前任33原FrozenContribution/featureReviewCatalog两意差保；25保护330正式零差。旧唯一g10-reinvestment-v2-adjacent.log SHA119cefea未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true仅事故，不能冒恢复或阻工程。

固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally；Node2048单进程concurrency1内存/timeout停；所有环境禁connectedAndroidTest。G03新KeyWindows8P0禁旧A-B/旧B/清910/明文Sessionfallback；922/910及873未归属不作容量满/可删。真实许可准确率、独立可信锚、本人GUI/newKey、安装签名发布仅跳具体缺层，其余授权工程继续；房产私募保险Bible首版不做。后继ready后唯一接管，总目标未完。
