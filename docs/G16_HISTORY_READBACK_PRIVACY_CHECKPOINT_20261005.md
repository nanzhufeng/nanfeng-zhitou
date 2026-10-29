# G16坏历史读回反馈隐私检查点

2026-10-05；唯一串行编码者01a10797-7305-70d3-b13f-43a0f4b36305，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready=true后接管；真实env双ID模型门禁均gpt-6.1-sol/medium、exit0/targetVerified。完整G01–G24仍未完成。当前路由为[G01–G24索引](G01_G24_CURRENT_CAPABILITY_INDEX_20261004.md)，前轮为[G16订单解析和旧历史](G16_ORDER_PARSE_HISTORY_PRIVACY_CHECKPOINT_20261004.md)。MC-00/05/06/09/10/12/13；Storage拥有历史反序列化，Identity保持门禁，正常页面呈现真实错误。

## 实际公开红灯与原责任模块修复

启动verify前任43新证据零差，接管1302 WIP。完整读AGENTS、模型规则、两份G16检查点和最新24索引；MC条款、原24第7节及三入口byte0约5KB窄读。原三入口1024058/194804/186184混CRLF/LF全bytes保持。原大型历史/完整24、25保护文件和330正式资料不改。

新identity_readback_privacy_tests.rs复用原Runtime/内存Keys/公开send_finance和parser_order_fixture：原基金声明确认→原订单预览及本人确认→关闭该隔离Ledger→ManagedVault原Keys打开，仅INSERT全新合成坏格式历史→关闭重开原身份Ledger→公开FundFileById/FundOrdersView/FundSettlementView。未替换原有记录、未关闭trigger、未修改schema或真实资料。

red01因PowerShell裸`--`未透传导致Cargo参数错误，零验收。red02使用不存在的Response字段，属于夹具编译错误，零验收。red03真实订单kind未知枚举和结算received_ms类型错回显合成private字符串；基金夹具碰到原raw_hash去重约束，属于夹具问题。改为独立合成原件后red04基金公开精确历史读取也真实回显输入。所有失败日志保留，不称环境阻断或已通过。

仅修改原Storage的五个typed serde读回分支：identity_funds的File/Receipt、identity_fund_orders的Fact、fund_settlements的SourceFile/Receipt。复用原私有parser_feedback增加typed readback错误函数，返回固定“历史记录格式无效”+真实行列+完整性提示；不使用serde Display。不删除、不覆盖、不迁移历史，不放宽owner/body/hash/raw/时间/wire审计；坏格式仍拒读，不生成成功回执。三类坏来源路径具公开红绿证据；两个Receipt分支同类型反馈策略，未另声称坏Receipt公开路径已独立复现。

## 分层验收与普通App

最终native01为3/3零ignored1.10s，原公开错误不含合成private/token/path，保真实行列。每例关闭重开后直接SQL核INSERT的原body和sha256完整bytes不变。NF_G16_READBACK_WIRE=1只在显式合成工程测试输出实际安全错误；actual01/binding从原日志提取，非手造错误或DTO。

FundHistoryReadbackPrivacy.interaction.mjs将actual01实际订单/结算错误直接抛给原正常组件，第一步只读回包复用前任actual02完整Response；逐请求deepEqual，原status显示实际固定说明和行列、不含private、可本人重读，不自动写入/重试。首轮UI01证据提取命令误在apps/desktop-mobile使用项目根相对路径，导致新测试缺actual而未启动；纠正目录后UI02与原订单解析/DatabaseHealth/LocalDiagnostics共8/8零skip6361.0705ms，tsc01 exit0。此组件证据不冒本人GUI或基金精确历史错误的完整UI恢复流程。

由于修改了原历史读取模块，相邻旧四类解析历史historical_为4/4零ignored0.93s，含原正文/指纹不改、原旧错误精确匹配及拒坏资料；不是扩张为全坏schema兼容。featureReviewCatalog复用原fund_parse_feedback_privacy，更新坏历史反馈与未验范围，无新常驻按钮。

源码稳定后的新before-g16-readback-01为836inputs；目标EXE零运行，C39,294,128,128/D413,749,018,624bytes余量。scripts/app.ps1 -Mode release成功/Rust34.64s/exit0，binding836逐项零差。EXE58EF65E8100FCF532E50B199F0D780C46DE6D658342E6629002D1653E1ED5D0E，resources566EDE30553F3B5035DDC4D8CD1F21023603AE82A90F6A4C1C5ABE66BA29CD21。6124/PID163672/window67118210真实“南枫智投 · 普通候选”Responding=true；helper32876/window0/finallyStopped=true/listenersAfter0。仅普通隔离启动，不是本人金融GUI/newKey/异机/安装升级/签名/生产。

Rust固定D缓存/scripts/cargo.ps1/jobs1/stack8388608/testthreads1、数组透传实际args/LASTEXITCODE/finally；Node2048单进程concurrency1，无内存/timeout。首次红灯使用原固定D缓存debug，并未复制或新增C盘缓存。workflow01 hard_errors=[]，无规则/记忆变更。

## 有限源码清单与下一完整目标

source-inventory脚本只收窄路由，不是Rust语法/cfg解析器。02扫描crates421、src-tauri78、identity-service5源文件；01的`.expect/.unwrap`正则边界漏计，02纠正并保原01。02的ordinary hint仍会误把目录tests及cfg作用域外普通函数归类；禁止将662/63/9之类候选计数当真实普通路径数，禁止整块读取大JSON。后继先按path/kind提取窄字段，并追真实public来源。

九个emit候选分布lib/main/research_pdf_scan_poc/invite/server：main详细打印由foundation-probe工程CLI门禁，lib候选拒绝先前固定说明，scan_poc是显式工程程序，invite是独立本地CLI目标，server是loopback readiness。此分类不证明全部crate/panic/worker或既有日志无泄漏。`std::io::stdout().write_all`不在emit正则内：research_orientation.rs/research_pdf_scan.rs的worker是正常跨进程协议，不把成功正文作为日志删除；其错误为Err(_)=>2，调用方stderr默认呈现边界仍须进一步核验。Tauri初始化build(context).expect存在候选；须有实际public red才能修，不能靠静态字符串断言已泄漏。

其他typed serde Display候选聚集financial_files、dividend_cash_receipts、financial_summary、workspace_preferences、fund_account_cash、sync_notes、research/reviews、holding_checks、identity_workspace等。下一主要仍G16系统错误隐私：从较大正常能力及原存储责任边界验证坏历史读回/身份缓存或worker错误；先public red，再类型明确的最小修复。不要续本轮三坏历史/五分支的green微枚举，不重跑已绿普通解析/数据库健康。保加密原件、不可变金融历史和本人明确原始证据，不删日志或用错误脱敏覆盖业务正文。若G16已有完整最新覆盖，回最新24索引选真正较大未闭合正常客户端能力。

## 保护与串行接续

protect01原三入口全bytes零差、25保护/330正式metadata零差，1302原WIP路径全保，本doc前1304。最终protect02另核342 prior链只含前轮已声明源码/索引及本轮声明变化；其他零差。旧唯一g10-reinvestment-v2-adjacent.log事故仍historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，不改原manifest/log、不冒恢复。

本轮普通App完成后context51.27阶段变化停止全部产品操作，随后仅静态保护/文档/同actual模型唯一后继；不是累计rawTokens触发。先等.runtime/g16-readback-handoff-ready-01.json ready=true，真实env双ID模型exit0/targetVerified，再python -X utf8 .runtime/g16-readback-audit.py verify核证据才继续。源码/测试改变后必须全新before绑定，不能复用836旧绑定。保持三入口原bytes，本doc和最新24索引为当前指针。

继续完整G01–G24，不以局部green或提示词结束。真实Endpoint/金融资料/许可/准确率/本人GUI/可信独立锚/newKey异机/生产/签名只阻具体层。G03 Windows新Key错误8仍P0，禁旧A/B四探针循环/清910/明文fallback；922/910与873归属未证。G23 V10独立后置，房产私募保险首版不做；永久禁connected*AndroidTest。

每shell显式真实checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou或apps/desktop-mobile；源码/测试/文档/临时脚本手工apply_patch。禁projectless父Git/subagent/并行coder/worktree/reset/clean/缓存复制。原主线只读协调，任务消息不授权回信。context_gate先rg --files定位当日真实自己rollout，60仅静态收口、70前同actual模型唯一后继，阶段/派发重新核主线actual模型与thinking。
