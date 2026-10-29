# G10 同区间跨日期权益与实际费税 v5 检查点

2026-10-04，唯一串行编码者01a10458-9cb7-7570-9de3-e44c64a58f91；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后、自身真实env门禁exit0/targetVerified=true双方gpt-6.1-sol/medium才编码。MC-00/04/12/13；完整G01–G24继续，当前仅同区间跨日期子闭环。

## 实现与独立证据

core保权益at_ms、跨日期可选reinvestment_at_ms，storage完整原件/候选/确认/audited_sequence/closing-prefix审计不放宽；v5独立FX按权益日而非确认日。v1–v4不输出新None字段，旧算法与Schema保持。跨日非零实际费税必须原件明确fee_effective_ms/tax_effective_ms，权益<=扣除<=确认；分别fee_conversion/tax_conversion核来源、时点、owner/currency/known/value及直接FX，carry补净额与两项扣除FX差。旧同日原件无新日期字段保原合同，零扣除不造日期。公开Ledger原收益237先成立再核归因，不能从终点倒算权益。

原cross-date red不重跑；第一Release green1/1零ignored/.40秒、编译2m25s，仅零fee及正常重开。新缺成本时点red真实0passed1failed/.33秒，issue Null vs mixed_reinvestment_cost_time_missing，原收益断言先通过；日志保留。随后storage01 6/7、失败旧mutation5权益251>披露250提前被来源域拒；同步披露251保持“权益晚于确认250”的实质归因拒绝，不弱化旧断言。storage02 7/7零ignored/7.07秒；补9核心成本时点/转换篡改后最终storage03 7/7零ignored/6.38秒、Release12.64s。含旧同日v3/v4、fee-only、缺时点拒绝，EUR新五项94.5+22.96-.83-1.68+122.05=237和USD105+28-1-2=130，旧10篡改及新9篡改清所有金额，正常及readonly恢复/重开完整history与新旧冻结bytes。各轮不重复累计。

实际Native JSON1/1零ignored/.67秒，Release2m16s；真实action确认/coverage冻结/lock拒绝/Offline重开与完整history/新旧冻结bytes及contribution一致。actual DTO原界面1/1、1791.5848ms，四日期225/230/240/250、净25、实际成本转换.83/1.68与FX来源显示；19篡改拒含总额自洽改费日/费FX与reportFX却不符原件日期，raw/SHA/prefix/owner/known/缺字段均核。全部原件raw重新解析、完整candidate/confirmed身份/日期/closing prefix保留，没有第三同库hash或放宽floor。旧v1–v4 UI相邻首轮4/5：旧v3文案断言仍找合并时点；改为分别核两个同日时点后最终5/5零skip/7170.6123ms，失败日志保留。tsc01exit0。Node2048单进程concurrency1，无内存/timeout重试。

唯一普通scripts/app.ps1 -Mode release exit0、Rust18.04s，固定D缓存、构建前C约47GiB/D约394GiB且目标EXE无运行进程，782源码inputs前后零差。EXE7EE788435FFA11E3EF970D339481A8CA86E2F9EE60B590043C326570B442E3BD，resourcesD416E0E65FBE86C0999471D74DD86C1C3EAF4CCCB3F1FE8108954F363CA92AC2。6095实际候选PID164380/title南枫智投·普通候选/Respondingtrue/window34746518；直属helper133964/window0，finally停止且监听0。只源码绑定普通隔离启动，不冒本人金融GUI、Windows新Key、安装/签名发布。

## 未完成与保护

下一必须继续同能力独立未到账与跨from/to权益端点合同：权益在from前、期内权益期外确认、独立权益在期末净资产计入和再投后移出须实质来源金标防双算。当前strict区间来源拒绝只为边界，不把永久Unknown称完成。不以零费/非零费局部绿结束G10、转设置小边角或缩完整原24行；双端转移、定存本金实际到账利息、既有证券fund_contribution_legs/allocate及additive/general mixed继续，房产私募保险Bible第一版不做。

启动1187 WIP全部保留，无父Git/子代理/并行coder/worktree/reset/clean/缓存复制，全源码测试文档临时脚本手工apply_patch。起始三入口999550/168046/167021及全部更早998552/167051/166233等历史suffix保留。G04旧20仅catalog本轮新增声明有意差；crossdate-red6仅ADR/test有意差，原red日志/runner/检查点/audit不改；costs28本轮生产core/storage/来源/UI/Native/test/catalog为明确有意差，其他零差，不重capture旧manifest。25protected330正式最后继续核。历史唯一g10-reinvestment-v2-adjacent.log原SHA119cefea…仍未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，仅此已授权例外保留原件/取证/独立UI副本，不冒恢复/零差。

G03新KeyWindows8仍P0，无现边界安全可证新修法，禁旧A-B循环/旧B/清910/明文Sessionfallback；922/910及873未归属不当孤儿删除。真实来源许可准确率/独立可信锚/本人GUI/凭据/安装签名发布需具体安全输入，只暂跳相应层继续工程。固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally，所有环境禁止connectedAndroidTest。每阶段/派发重新核主线及自身真实模型，context_gate用真实rollout路径，60仅收口70前唯一同实际模型后继，不因累计rawTokens派发。
