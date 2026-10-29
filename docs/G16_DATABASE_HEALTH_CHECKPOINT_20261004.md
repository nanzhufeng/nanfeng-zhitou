# G24当前能力索引与G16身份资料库完整性检查

2026-10-04；唯一串行编码者01a1075c-ca04-79d2-950b-b02a41738979，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready=true后接管，真实env启动/App阶段模型门禁均gpt-6.1-sol/medium、exit0/targetVerified。MC-00/05/06/09/10/12/13；Storage负责完整性、Identity负责访问门禁、正常Ledger设置只呈现。完整G01–G24未完成。

## 当前索引与原完整目标

新增[G01–G24当前能力索引](G01_G24_CURRENT_CAPABILITY_INDEX_20261004.md)，逐项路由原24与最新主要检查点，区分领域存储/Native/正常UI/普通App/真实来源本人GUI/发布。全部相对链接只读核验零缺失；历史收据未复跑、不冒当前全层完成。原20261003图的无HTTP、缺多日期/费用/来源链等历史判断不能覆盖最新代码；不重复已绿G01账户现金/G08/G10/G11/G12/G13/G18/G19/G15HTTP/G20/G21。原完整24和三个历史入口全bytes保留，索引独立文件。

从已读G16_LOCAL_HEALTH_SAFE_EXPORT_20260930.md确认：现有本进程白名单诊断仅核本机服务/资源/目录，私人数据库明确not_checked。选择当前已打开身份资料库只读完整性检查作为新纵向工程能力，不重写已有诊断导出或金融算法。

## 行为与代码

Storage原Ledger新增DatabaseHealth固定5字段schema/checked_ms/database/attachments/financial_truth；调用现有EncryptedDatabase::verify_integrity（SQLCipher加密页与SQLite结构校验）。database仅verified/failed，不回原异常、路径、账户或金额；附件和金融真相固定not_checked。无迁移、修复、金融写入、恢复设计、权限或正式凭据变动。

Native原Request新增database_health，走既有narrow身份分派与逐次owner/access/session/revocation/active-control门禁；加入已有readonly与settlement-context纯读分类。不隐式打开/创建库，finance=None拒；当前同Keys只读恢复库允许检查，默认Response只填health/unlocked/readonly，其余账户/文件/路径为空。通用engineering dispatcher亦能检查其独立已打开工程库，不与身份资料混用。

正常Ledger设置“本地资料库与安全”内新增低频details→本人点击检查，不新增常驻按键。DatabaseHealthPanel只采用固定枚举和安全有效UTC时间，剔除多余私密字段；失败不显示原异常。每次检查清旧结果，锁/切scope清结果并丢迟到回包，重复点击禁用。失败库显示保留资料/审阅恢复建议；该建议不是后台自动锁库或修复。结果只留当前页面，不进入原诊断导出。featureReviewCatalog新增database_health去留、入口、小字理由与具体未验层。现有橙色/纯白UI合同沿用，无新样式。

## 实际验收

identity_database_health_tests.rs原Runtime/纯内存Keys/公开send_finance/原JSON Deserialize。native-red01真实1 failed于unknown database_health，完整原log保；不是环境红灯。native01首轮1/1、零ignored、0.33s（release lib1m09s）。最终native02增加错owner、stale lease、锁/未打开拒绝、同device/Keys公开Backup/RevealRecovery→RecoveryPrepare/Confirm后的readonly健康，1/1零ignored0.58s（release lib1m12s），全部日志保。

g16-database-actual-01/02及binding提自原log，不手造健康回执。最终actual02含原JSON input、实际normal/readonly完整Response，健康字段5个、账户文件为空、location为空；不输出Keys、备份材料/包或秘密。未证明真实腐坏库检测/附件/金融对账/异机/newKey或本人GUI。

DatabaseHealth.interaction.mjs直接消费actual02原完整回包，所有outgoing请求deepEqual原input；原正常健康/readonly显示与UTC原时点、失败错误脱敏、坏枚举、迟到锁回包与换owner清结果。UI01新链+InvestmentWorkspace/terminalRead/LocalDiagnostics共107/107、0failed/skip、16363.8958ms。补界面Date合法上界与模拟failed状态后最终专属UI02为1/1、0skip、1219.9393ms；前107不冒最终微调后重跑，其他代码未变。模拟failed用于界面分支，不冒实际腐坏库Native证据。tsc01/02均exit0。

原账户现金同token确认/重开Native相邻1/1、零ignored0.42s，原金融行为保。Rust固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/LASTEXITCODE/finally；Node2048单进程concurrency1，无内存/timeout告警。一次读正在构建log计行遭文件占用，仅只读命令失败，无产品故障；其后不读在写log。

## 普通App与保护

全部源码测试稳定后新before-g16-database-01，共829source_inputs，目标EXE零运行进程/C36.97GiB/D386.01GiB固定缓存。scripts/app.ps1 -Mode release exit0/Rust32.98s；binding逐项零差。EXE5D0FE8CAA21635A3DD8E95E138CFC07B542656FB44790EEB0437B0E906C654C5，resources934AECD4B7F7090E526CD736F1204D6925399E0FE619E96BA22AA3BB6E0C9BF0。6121/PID166656/window104670732真实“南枫智投 · 普通候选”Respondingtrue；helper159156/window0，finallyhelperStoppedtrue/listenersAfter0。仅普通隔离启动，非本人金融GUI、新Key、安装升级、签名或生产服务。

前任34证据启动零差；后续旧链仅identity_client include、Ledger健康入口、catalog及更早声明的holding/term/InvestmentWorkspace历史源码有意差，其他零差。protect01原三入口1024058/194804/186184混CRLF/LF全bytes保持、25保护SHA和330正式metadata零差、接管1290WIP路径全保，新增后1294（本doc后最终manifest另核）。旧唯一g10-reinvestment-v2-adjacent.log原119cefea失损/current890DD3A3仍historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，仅事故，不改旧manifest/log、不阻工程。

## 下一完整目标及阶段切换

本轮普通App验证后停止产品操作，阶段切换仅静态检查点/保护/唯一同actual模型后继；不是因累计rawTokens接续。完整G01–G24持续，先本doc/新24索引、前任G01_NORMAL_WRITE/G08/原完整24/MC/三入口byte0约5KB分call，verify g16-database-evidence-01.json。先等g16-database-handoff-ready-01.json ready=true，真实env双ID模型exit0/targetVerified后才能改文件/运行产品。

下一优先按新索引核G16剩余全部运行日志采集/错误反馈隐私边界：现白名单诊断明确不代表所有既有日志已脱敏。先现代码限定计数审计普通运行emitters/错误传播及实际来源，测试wire（NF_*显式工程开关）与普通运行分开，不把测试合成log当生产泄漏。若发现实际普通路径私密内容可外露，先行为red，再由原责任模块最小修复和验收；若已有完整最新证据，继续完整24选择真正较大未闭合正常客户端能力，不堆健康字段/重复旧工程。全部真实Endpoint/授权金融资料/准确率/本人GUI/可信锚/newKey异机/生产服务/签名只阻具体层。

G03新KeyWindows8P0仍未解，禁旧A/B四探针循环/清910/明文fallback，922/910与873归属未证；不冒满或可删。G23V10独立后置、房产私募保险首版不做、connected*AndroidTest永久禁。每shell显式真实checkout或apps/desktop-mobile，禁父Git/subagent/并行coder/worktree/reset/clean/缓存复制；源码/测试/文档/临时脚本手工apply_patch。原主线只读协调，不回信。context_gate按当日真实自己rollout位置参数，60仅静态收口、70前唯一同actual模型后继，不因rawTokens派发。
