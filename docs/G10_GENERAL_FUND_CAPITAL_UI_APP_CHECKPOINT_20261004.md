# G10 一般基金资本 UI/App 与期间证券文件来源恢复红灯

2026-10-04；唯一串行编码者01a10598-3327-76f1-a62d-416cef749be5，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后接管，真实env双ID模型门禁启动/App阶段exit0/targetVerified，双方实时gpt-6.1-sol/medium。MC-00/04/05/12/13，资本边界ADR沿用。起始1231 WIP全保，无父Git、子代理、并行coder、worktree/reset/clean或复制缓存。G10及完整G01–G24未完成。

## 已通过的资本 UI 与普通程序证据

generalFactorsRead显式接受新general v2资本版本与fund component v2，旧general v1路径保留。mixedFactorsRead抽内部范围核验，共用原申赎原件/wire/cash fact/owner/account/order/confirmation份额NAV金额/actual-day FX及两端CapitalLeg校验；旧whole v1–v7入口拒新component版本。现金证明项NAV/FX/total必须null，仅基金项目计算小计；基金NAV剔除本金并核份额变化，FX保留实际日本金carry。账户与基金两个request组件分别精确绑定原flow_id、已核现金腿、时间/币种/金额；新cash后缀不是忽略来源的理由，遗漏/重复腿拒。

实际前任Native原DTO两币消费原contributionRead与ContributionResult。UI01有效失败在原DOM缺少资本回执；UI02通过；最终ui-final03新资本与旧general2/2零skip3349.8095ms，新合同55.8832ms，21类版本/原件/双端/金额/FX/request错配拒。USD130=price20+NAV108+gross3-tax1；EUR238.9=18+97.2+2.7-.9+121.9，accountFX100.24/fundFX21.66不重叠。原UI中文展示确认份额、NAV、实际本金、相反现金腿与FX来源，现金只作双端证明；功能审阅同步原入口，无新常驻键。

adjacent-ui01旧whole资本/旧v7实际原UI/贡献视图3/3零skip7712.6375ms；tsc01exit0。本轮普通scripts/app.ps1 -Mode release固定D缓存/jobs1/stack8388608/finally，Rust31.02s/exit0，799inputs前后零差，EXEC05A549F0AA53C9B1BD387FEE6C816A6EEC6F2EBA69DD18DBAD2A85620DF586A，resourcesF3FE650D13B69CA753D76717426AD4289188F8BB77BEAFFE9DB70043F6197B89。6102实际PID151044，标题南枫智投·普通候选，window63520120，Respondingtrue；直属helper141744/window0，finally stoppedtrue/listeners0。此App证据绑定资本UI完成时源码；后续只新增期间交易测试，完整inputs已有测试源码差异，不冒最终全输入零差。没有本人金融GUI、安装升级、新Key或签名发布。

## 已推进的期间证券交易及精确红灯

新增公开资本夹具期间买1@115/fee2/tax1、卖1@118/fee1/tax1，期初现金799/证券220/基金200共1219；期末现金775/证券240/基金330共1345，USDPNL126=price23+NAV108-fee3-tax2。EUR975.2→1210.5/PNL235.3=price20.7+NAV97.2-fee2.7-tax1.8+FX121.9，account116.44/fund118.86。三个完整trade前缀、两份期间cost。人工工程来源首次period-trades01/02为测试方法名/mut编译错误，非有效业务红灯；03 1/1零ignored/.70s。最终period-trades-final04全旧资本+新期间5/5零ignored10.35s/Rust13.02s，包含两币正常重开、sameKeys readonly prepare/confirm及readonly重开Frozen/Contribution/history相同、旧缺coverage冻结bytes和恢复写拒。不是文件来源恢复证据。

继续改为真实archive_file→prepare_file→明确confirm_file_review的两份合成Flex原件，逐trade绑定file_id、来源行/原件SHA、保存解析器和映射/导入提交；保留人工来源原测试。period-file01为错用ImportSourceLocation.raw_sha256字段编译失败，修为file_summary原件SHA。period-file02 Rust编译后0/1零ignored1.42s：USD/EUR独立全部因素及正常重开/旧冻结先成立，然后financial_recovery::prepare失败（fund_capital_factor_contract.rs原146）。无本轮文件来源readonly成功证据，无期间成交Native/原UI证据。

源码调用边界：financial_summary::audit持有一致读取事务；FileReader::validated_import_source→file_receipt→import_batches::load_commit→read_snapshot。import_batches.rs read_snapshot仍无条件unchecked_transaction/commit。新增公开confirmed_import_source_reads_share_the_callers_transaction_without_committing_it，g10-period-source-transaction-red01 0/1零ignored/.07s明确SQLite cannot start a transaction within a transaction；没有修改生产代码或放宽来源。下一直接按事务所有权修复此窄读取：autocommit时才自开/结束，否则复用调用方，保成功/拒绝后调用方rollback与一致快照；先公开红绿/必要导入相邻，再文件期间两币完整恢复。不得改trade.id、金融金额或重新修旧term/action/securities/market。

## 后续与保护

文件期间恢复绿后实际Native完整原件导入sources→prepare→取消→重prepare显式coverage finish→contribution→lock拒/Offline重开，唯一原log取DTO，再原UI绑定真实trade原件、费用/税/前缀/两币独立因素。必要相邻/tsc/当前普通App新的inputs绑定；随后非零申赎费用等G10主能力和完整原24，不以局部绿或永久Unknown结束。

新audit .runtime/g10-general-capital-ui-audit.py；三入口修改前真实baseline1014653/184910/177964，前任1013679/183726/177187及全部更早suffix/完整24行保留。前任资本20在新增期间test前零差；本轮允许fund_capital_factor_contract.rs测试增量，旧manifest不重采。25保护330正式应最终核零差。旧唯一g10-reinvestment-v2-adjacent.log原SHA119cefea未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true仅既有事故，不冒恢复也不阻其余工程。

本轮context59.83后不再新增产品操作，只静态保护/交接；无运行测试/App/helper。后继必须等.runtime/g10-general-capital-ui-handoff-ready-01.json ready及真实env双ID模型门禁，唯一接管。Rust固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/taskArgs/LASTEXITCODE/finally；Node2048单进程concurrency1内存/timeout停；全部connectedAndroidTest禁用。G03新KeyWindows8P0禁旧A-B/旧B/清910/明文Sessionfallback；922/910及873未归属不作容量满/可删；房产私募保险首版不做。真实许可/准确率/可信锚/本人GUI/newKey/安装签名发布只跳具体缺层，其他授权工程继续。

静态收口：context60.09 WARN后显式model/thinking创建唯一后继01a105ac-29c6-7222-9164-ab6c9d7bb525，创建后真实双ID门禁exit0/targetVerified，双方gpt-6.1-sol/medium，wait_threads确认active/inProgress等ready。新audit适配历史entries字典/数组与sha/sha256两schema，34组全部suffix及原24行通过；先前审计脚本错误不冒字节破坏。三入口真正首行prepend后的baseline1014653/184910/177964均原字节保持。前任资本20仅新增期间test意差，恢复20零差，其他旧允许差逐项记录；25保护330正式零差。后继从独立nested transaction红灯直接修复，不需要复跑已绿资本UI/启动证明替代主要缺陷。
