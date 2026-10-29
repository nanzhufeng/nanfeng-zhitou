# G10 非零申赎费用：独立本金及实际净现金边界存储检查点

2026-10-04；唯一串行编码者01a105bf-0580-7e30-bf2d-fe2f64c5f972；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后接管、真实env双ID门禁启动/阶段exit0/targetVerified，实时gpt-6.1-sol/medium。MC-00/04/05/12/13，ADR_G10_CAPITAL_SETTLEMENT_FEES_20261004.md；1236起始WIP全保。无父Git、子代理、并行coder、worktree/reset/clean或缓存复制。完整G01–G24未完成。

## 有效红灯与口径

公开general_capital_nonzero_subscription_redemption_fees_independent_factors：期初USD1219，申购20份×2.5=50、实付52/费2；赎回10份×2.8=28、实收27/费1；期末现金774+证券240+基金330=1344，PNL125。EUR975.2→1209.6/PNL234.4。red01 Rust13.22s/0-1/.52s先通过两币端点及原贡献总额，随后明确拒mixed_capital_source_invalid。初稿费用−2.7/FX121.9是另一期末费用归属假设，未执行该断言；修独立金标且补实际净现金组件断言后red02 Rust13.22s/0-1/.53s仍同有效拒。两个原log保留，不冒第一log绑定最终测试。

保原已核net-cash组件分配：基金承担实际结算日费用EUR−(2×.85+1×.87)=−2.57；基金NAV97.2/FX21.66/total116.29；账户price18/FX100.11/total118.11；generalFX121.77/total234.4。USD账户20、基金105=108−3，总125。把账户115.54/基金118.86套当前net-cash边界会混口径；独立公式与现有公开组件金额先过再验新因素，不靠残差。

## 实现与最终证据

新有正申赎费用的general冻结使用frozen-general-mixed-factors-v3-settlement-fees；按同冻结receipt前缀/flow关联选择，仅零费仍v2。基金component新v3-settlement-fees，旧v2门禁不放宽。CapitalLeg新增可省略settlement_fee；旧None不序列化。基金边界=有符号确认本金+fee，现金为相反数；两端字段/source/FX严格核验。NAV剔除份额×确认NAV本金，基金FX用确认本金carry，费用按实际日FX独立为负；endpoint恒等式仍减实际净现金边界。原contribution分配、正式金额与账务写入不改变。general/additive/account_fx显式接受新版本并复用原来源审计，unknown拒。

green01 Rust2m27s，1/1零ignored2.77s；编译期间补齐恢复断言，因此另跑最终源码。final02 Rust.40s，完整fund_capital_factor_tests7/7零ignored17.27s：新两币完整因素/五错配拒/旧零费与缺来源拒/期间成交/文件来源、normal重开、sameKeys readonly prepare/confirm及readonly重开两币Frozen/Contribution/history相同、旧无coverage冻结bytes、恢复写拒全部通过。五错配包括两端fee不匹配、漏fee、旧v2套新fee、净本金误替确认本金和FX时间错。不证明真实机构格式、跨机或独立可信锚。

## 下一唯一主要闭环

直接实际Native原identity_general_mixed_tests.rs资本路径增加nonzero fee分支，保旧三分支。额外真实定存gross3/tax1/net2使USDPNL127，EUR236.2：price18/NAV97.2/gross2.7/tax−.9/fee−2.57/FX121.77；账户120.81，基金116.29。USD账户22/基金105。先独立核这些额外term金标；不能套Storage125/234.4。真实JSON来源→prepare→false finish→重prepare显式coverage finish→贡献→lock拒/Offline重开；唯一原log marker提取DTO。

原generalFactorsRead.ts及mixedFactorsRead.ts尚不认识新v3/settlement_fee，会拒未知版本；没有本轮Native/UI/功能审阅/tsc/新普通App。下一明确版本、receipt actual/fee与确认本金/两端净cash/actual FX/份额及公式校验原DTO，再原FrozenContribution中文费用与净现金/功能审阅原行、不加新键；必要相邻/tsc/当前app.ps1 release固定D缓存/inputs零差/真实响应窗/finally清理。旧AppD9F4B8E1只绑定前任，不能冒当前源码。其后完整G01–G24继续，不用局部绿结束。

新audit.runtime/g10-capital-fee-audit.py；三入口startup1016322/186947/179376及前任1015719/186217/178837等全部suffix/原24行保护。前任32文件零差（该manifest不包含本轮六个源码路径，不能冒全源码零差）；新manifest将六路径及新ADR/log/检查点绑定。25保护330正式仍核。旧唯一g10-reinvestment-v2-adjacent.log原SHA119cefea未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true仅事故，不阻工程不冒恢复。所有本轮测试已结束，无本轮App/helper。

静态收口：阶段57.45%后停产品，入口/保护/工作流静态核验后context60.5%WARN，原模型重核并显式创建唯一后继01a105d0-a1bf-7242-8661-274f889e62e0；创建后真实双IDexit0/targetVerified，双方实时gpt-6.1-sol/medium，wait确认active/inProgress等ready。36组suffix/原24行、前任32原manifest零差、25保护330正式零差、workflow hardErrors0。本轮无新Native/UI/App或运行测试/helper，完整G01–G24未完，不因累计rawTokens派发。

后继必须等.runtime/g10-capital-fee-handoff-ready-01.json ready与真实env双ID模型门禁；唯一接管，无回信主线授权。阶段切换后停止新增产品，只静态交接。手工apply_patch、显式checkout workdir、Rust固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/taskArgs/LASTEXITCODE/finally、Node2048单进程concurrency1内存/timeout停；全部connectedAndroidTest禁。G03新KeyWindows8P0禁旧A/B、旧B、清910、明文Sessionfallback，922/910及873未归属不作满/可删；房产私募保险首版不做。真实许可/准确率/可信锚/本人GUI/newKey/安装签名发布只跳具体缺层，其余授权工程持续。
