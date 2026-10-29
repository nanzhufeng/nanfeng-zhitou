# G10 一般混合组合独立权益、再投与申赎费用：存储及实际 Native

2026-10-04；唯一串行编码者01a105df-26a3-7201-9206-881a3e0f5c42，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后接管，真实env双ID启动/阶段模型核验exit0、targetVerified，实时gpt-6.1-sol/medium。MC-00/04/05/12/13，ADR_G10_GENERAL_ENTITLEMENT_COMPONENTS_20261004.md。起始1240 WIP全保；无父Git、子代理、并行coder、worktree/reset/clean或复制缓存。完整G01–G24未完成。

## 独立红灯与版本化实现

资本夹具保旧七合同，新增证券、基金申购确认50/实付52费2、赎回确认28/实收27费1，与独立毛权益28@320、实际fee1@330/tax2@332、net25@335再投10份NAV2.5。初始v1毛额原件→v3带父原件/两个实际费用事件的修订→确认消费；原件独立于再投确认。

red01为夹具v3遗漏父原件，非生产红灯；补完整发布链后red02通过USD1219→1374/PNL155、EUR975.2→1236.6/PNL261.4及账户118.11/基金143.29，随后mixed_decimal_or_endpoint_mismatch。Core已有fee=split.fee覆盖资本费用；前端component明确拒独立权益，不能冒已通过前端门禁的生产漏算。新版本最小累加后green03基金内部恒等先过，一般汇总仍拒general_mixed_factor_sum_mismatch；原因是新组件版本尚未输出报告dividend/fee/tax，补新版本分项白名单，不改金额或塞残差。

新FundEntitlementsV4且有账户资产及完整coverage的冻结general版本frozen-general-mixed-factors-v4-independent-entitlements，基金component版本frozen-general-fund-component-factors-v4-independent-entitlements。新版本复用原independent_refs、发布链/原件SHA/消费前缀、Pa/Pb、实际事件日FX与双端申赎本金；现金项只作为证明，账户收益归原账户适配。仅新组件v4将资本费用和独立权益费用相加，保旧版本与wholev1–v7行为、旧冻结bytes。

## 最终存储与相邻证据

final04 Rust2m26s、8/8零ignored22.39s，绑定最终源码。USD price20/NAV113/dividend28/fee−4/tax−2/FX0/total155，账户20/基金135。EUR price18/NAV101.7/dividend24.64/fee−3.46/tax−1.79/FX122.31/total261.4，账户118.11/基金143.29；accountFX100.11/fundFX22.2互不重叠。NAV360−200−(50−28)−25=113；EUR费用−(2×.85+1×.87+1×.89)，税−2×.895。Pa/Pb0、消费25、再投10份及独立权益fee−.89/tax−1.79另行断言；两端净现金边界不变。

六类拒绝：未知组件版本、旧费用v3套新组合、漏资本fee、权益实际费用日期错、净消费误写毛额、现金双腿遗漏；拒后所有金额为空。normal重开、sameKeys readonly prepare/confirm、readonly重开两币Frozen/Contribution/history相同，旧无coverage冻结原bytes保持，恢复写入拒。Core相邻05 1/1零ignored/0s（Rust1m14s）；旧一般证券/基金/非零定存相邻06 1/1零ignored1.48s。不是异机、真实机构格式或独立可信锚。

## 实际 Native

原identity_general_mixed_tests.rs保四分支，增加独立权益分支。实际Runtime JSON sources→prepare→false finish拒→重新prepare显式independent完整refs/coverage finish→contribution→lock拒/Offline重开Frozen/Contribution逐份相同。Native另含真实定存gross3/tax1/net2，因此USD1219→1376/PNL157、EUR975.2→1238.4/PNL263.2；账户22/119.91、基金135/143.29。USD price20/NAV113/dividend28/interest3/fee−4/tax−3/FX0；EUR18/101.7/24.64/2.7/−3.46/−2.69/122.31。不混用Storage155/261.4。

native01 Rust2m15s、1/1零ignored2.31s，唯一G10_GENERAL_ENTITLEMENT_NATIVE从原log提取actual01/binding01，SHA982894632E143F63C31CAB7CDB5141D0F2D6E551DFC0F107B82FCA47C0E3F770，不手造Storage DTO。必要原五Native相邻02 Rust.75s、5/5零ignored6.67s。全部测试结束，无本轮App/helper运行。

## 下一直接继续同一主要闭环

原generalFactorsRead.ts只识别v1/v2/v3，mixedFactorsRead.ts component明确拒hasReinvestment/hasCosts/hasCrossDate，fee=split.fee覆盖资本费用；本轮未改前端/功能审阅、未tsc、未新普通App。后继直接消费actual01，显式新general/component v4，复用旧independent原件/发布链/parent/consumption/prefix/PaPb/事件FX验证，只在新组件版费用相加；现金proofOnly不得算权益或收益，两端capital与actualfee校验保持，账户/基金净cash本金与小计独立绑定。原FrozenContribution中文展示毛权益、再投净额、实际日申赎费用与权益费税并说明不重复相加；功能审阅改原mixed行，无新常驻键。实际原DTO原UI/错配拒→必要相邻/tsc→scripts/app.ps1 release/inputs零差/真实响应窗/隐藏helper finally→完整原24。不重修wholev3–v7，不以存储或Native局部绿结束。

当前旧EXE48072388/resources6B3DDD7B只绑定前任，不能冒本轮当前App。未证明本人GUI、新Key、机构许可/真实准确率、独立可信锚、异机或安装签名发布；只跳具体缺层，其他授权工程持续。G03新KeyWindows8P0禁旧A/B、清910或明文Sessionfallback；922/910及873未归属不作满或可删。房产私募保险首版不做，所有connectedAndroidTest永久禁。

## 保护与串行交接

新audit.runtime/g10-general-entitlement-audit.py startup1017861/188544/180564及全部更早suffix/原24行保；历史38组已核，25保护330正式零差。前任28仅identity_general_mixed_tests.rs本轮新增分支为意差，原manifest/log不重采。旧唯一g10-reinvestment-v2-adjacent.log SHA119cefea未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true仅事故，不冒恢复不阻工程。

Native阶段完成context59.17后只静态交接，后继必须先等.runtime/g10-general-entitlement-handoff-ready-01.json ready及真实env双ID模型门禁，唯一接管。本聊天不回复只读协调主线。全部源码/测试/文档/脚本手工apply_patch，入口真首行prepend且suffix原字节保持。Rust固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/taskArgs/LASTEXITCODE/finally；Node2048单进程concurrency1，内存/timeout停排查。完整G01–G24持续，不以检查点或prompt结束。

静态派发：context60.11 WARN，显式model/thinking创建唯一后继01a105f3-7602-73a3-bec0-ca0769ebeba8，创建后真实双IDexit0/targetVerified，双方实时gpt-6.1-sol/medium；wait_threads确认active/inProgress且等ready。最终1242 WIP，38组suffix/原24行、25保护330正式及前任28允许意差核通过；workflow hardErrors0。无正在运行测试、本轮App/helper，后继直接原UI与当前App，不结束总目标。
