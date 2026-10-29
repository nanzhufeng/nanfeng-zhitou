# G10 非零申赎费用：实际 Native、原贡献界面与普通 App

2026-10-04；唯一串行编码者01a105d0-a1bf-7242-8661-274f889e62e0，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后接管，真实env双ID模型门禁启动/阶段均exit0、targetVerified，双方实时gpt-6.1-sol/medium。MC-00/04/05/12/13；沿用ADR_G10_CAPITAL_SETTLEMENT_FEES_20261004.md。起始1238 WIP全保，无父Git、子代理、并行coder、worktree/reset/clean或复制缓存。完整G01–G24及全部G10未完成。

## 实际 Native 与独立金标

保留原三个general/static/capital/period-file入口，新增实际nonzero-fee分支，同一Runtime实际JSON sources→prepare→false finish拒→重新prepare→显式coverage finish→贡献→lock拒→Offline重开逐份Frozen/Contribution相同。基金申购确认本金50/实际52/费2，赎回确认本金28/实际27/费1；另有定存gross3/tax1/net2。独立USD期初1219、期末现金776+证券240+基金330=1346，PNL127=price20+NAV108+gross3-tax1-fee3；账户22、基金105。

EUR端点975.2→1211.4，PNL236.2=18+97.2+2.7-.9-2.57+121.77。账户119.91=118.11+2.7-.9，基金116.29；accountFX100.11/fundFX21.66。前任交接120.81为算术错误，首native01在端点与全部因素成立后准确失败119.91≠120.81；只修测试金标，不改生产金额，原失败日志保留。Storage125/234.4不含此定存，不冒Native金标。前任错误正文保历史，不继续沿用。

native-final02 Rust29.92s、1/1零ignored1.67s，原log唯一G10_CAPITAL_FEE_NATIVE提取actual01/binding01，SHA4031D398099C16432AD3B78AAE04DE9AB955D4620B68E951CCDBB2E656C4A0C4；不是Storage DTO或手造金额。必要原四Native相邻03 Rust增量编译、4/4零ignored4.45s，原三个分支保持。

## 原读取、界面与当前应用

generalFactorsRead显式接受general费用v3及基金component费用v3，旧v1/v2保持。mixedFactorsRead新增可省略settlement_fee，严格核两端同fee、原receipt/wire/raw cash fact/source、actual/confirmed/cash/fee/unexplained0与difference方向。确认份额×NAV为经济本金，净现金双腿为有符号本金+fee及相反数；NAV只剔除本金，基金FX本金carry沿用，fee按实际结算日FX独立为负。不生产替换金融数额，不改变原贡献分配。旧版本带fee、未知版本、漏fee、负/零伪fee拒。

原FrozenContribution显示中文确认本金、实际净现金边界、费用原币/实际日期/换算金额及FX来源，现金项只作双端证明；功能审阅更新原mixed行、无新增常驻键。ui01在cash证明项无fee字段时失败，修为保持无收益的空项并核其fee/tax零累积；ui02原两币DTO→原读函数/ContributionResult 1/1零skip1647.529ms（合同139.6262ms），25类版本/fee/双端/原件/确认份额NAV/netcash/actualFX/request/小计错配拒。旧资本/general/period-file UI相邻01 3/3零skip5842.01ms；tsc01exit0。

普通scripts/app.ps1 -Mode release固定D缓存/jobs1/stack8388608/finally，Rust31.10s、exit0；801inputs前后零差。EXE4807238874EF3997AD268652F69DB3639CBBCF8214EC9B984727A0635C5C9579，resources6B3DDD7B9CD8C5F1C113F600FEDC466B28C08F4372D359E7AB75B1FC38476C74。6104实际PID37620、标题南枫智投·普通候选、window85860280、Respondingtrue；直属helper162636/window0；finally helperStoppedtrue/listeners0。仅当前源码隔离启动，不是本人金融GUI、平台newKey、安装升级或签名发布。

## 下一较大主能力与完整范围

不要继续非零费用微枚举。回完整原24，优先定位一般mixed证券/定存与已有基金再投/独立权益跨日期、费用事件的组合：whole v3–v7已实现，不重修whole；general component路径及coverage refs尚须独立核其组合能力。mixed_factors.rs calculate_parts/general_factors.rs version_for、fund_contribution_legs/allocate、原independent publications与v4 summary已在源码，不能凭旧摘要说全部没有；先按实际源码形成独立双币本金、权益/费税、NAV/FX、账户/基金不重叠金标与公开红灯，再最小版本ADR保旧freeze bytes/normal/readonly恢复→实际Native→原UI/功能审阅→当前App。也可依完整原24与实时事实选更大客户端缺口，记录依据；禁止永久Unknown或复跑旧细枚举代替主能力。

主线只读审核指出下一合同应同时覆盖证券/定存、基金独立权益/再投和申赎费用：前端component当前明确拒hasReinvestment/hasCosts/hasCrossDate，Core fund_only固定component版。既有core independent分支fee=split.fee及前端fee=split.fee会覆盖先前资本费累积；在当前被拒组合中不冒已发生生产漏算，但新版本不能只放宽guard，须独立证明费用相加、不重叠NAV/FX。逐项核真实源码行号后公开红灯，不退回whole v7或残差。

真实格式许可/准确率、异机或独立可信锚、本人GUI/newKey/安装签名发布只跳具体缺层，其他工程继续；G03新KeyWindows8P0禁旧A/B、清910和明文Sessionfallback，922/910及873未归属不作容量满或可删；房产私募保险首版不做。所有环境禁connectedAndroidTest。

## 保护与串行交接

新audit.runtime/g10-capital-fee-native-ui-audit.py；三入口startup1017063/187779/179999及前任1016322/186947/179376和全部更早suffix/原24行保。前任18初始零差（含六本轮存储源码）；原manifest/log不重采。37组suffix、25保护330正式均核全保；旧manifest已知源码/UI意差逐项保留，无异常差。旧唯一g10-reinvestment-v2-adjacent.log原SHA119cefea未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true仅事故，不冒恢复不阻工程。

本轮主要阶段结束context58.8后停止新增产品操作，只静态收口；全部测试/App/helper均结束。后继必须先等.runtime/g10-capital-fee-native-ui-handoff-ready-01.json ready及真实env双ID模型门禁，唯一接管。本线程不回信只读协调主线。源码/测试/文档/临时脚本手工apply_patch，显式checkout workdir；Rust固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally；Node2048单进程concurrency1，内存/timeout停止排查，不增堆掩盖。完整G01–G24继续，不以本检查点或prompt结束总目标。

静态派发：context60.45 WARN后显式model/thinking创建唯一后继01a105df-26a3-7201-9206-881a3e0f5c42；创建后真实双ID门禁exit0/targetVerified，双方实时gpt-6.1-sol/medium，wait_threads已确认active/inProgress且等ready。WIP最终1240，原37组suffix/24行及25保护330正式核通过，workflow hardErrors0。原App/helper两PID已不存在。本轮新manifest绑定源码/DTO/log/UI/当前App及入口，不重采旧manifest。未宣称本人GUI、真实机构材料/可信锚、newKey或安装签名发布已完成。
