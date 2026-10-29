# M3 现金流来源卡与共享加密待核对恢复

2026-10-10；当前唯一writer01a12402-3420-7fc1-bad9-f94378a3d60a，ROOT01a08ba0只读协调。旧G03业务与派发指令作废；完整MASTER MC00–18、11模块、G01–24、M0–M5与MC17保持，完整M3前不转M4。

## 本轮用户结果

原CapitalFlow/Transfer已有来源解析、Mapping、Review、Preview/Confirm/Receipt，当前parsed来源卡与typed pending却没有入口。新增资金流/转账行为合同首先8/8因入口缺失失败。现在在原月档来源卡分别呈现Deposits/Withdrawals与Internal Transfers；资金边界初始为空，须本人明确选择本账户External或Internal，选择原币账户、明确UTC偏移和依据，再沿原预览、独立勾选与本人确认。

保留原正负、原件/稳定记录/哈希、时间、映射和现金事实；预览呈现原来源Hash、账户及本人边界。没有根据正负猜存取款，没有自动选择Internal，没有生成对手账户、配对腿或FX。原Transfer只是单条来源现金事实；完整配对账户间转账及组合scope属于后续能力，不将本入口冒称完整转账或收益边界放行。现有经济事件ADR追加这条现有边界说明，不改金融冻结契约。

Security拥有原授权与加密pending，Import拥有来源，Ledger拥有现金事实；没有新增账本或常驻导航。设置现有ibkr_month_parsed_source功能审阅同步入口、保留低频建议和未验层。

## 共享读取器修复

只读核对发现EconomicPendingCheckpoint原reader仍仅允许Fee/PIL，虽然前任Native typed pending已支持Interest。新增原hook公开消费合同先证明Fee/PIL2通过、Interest/CapitalFlow/Transfer3失败。现在reader/producer/typed pending同步三kind，严格核对来源类型、原件/稳定ID哈希、明确映射、原币结构、UTC字段结构与边界；不因扩枚举放行无关来源。Interest仍限定四种原利息类型和Internal；CapitalFlow仅Deposits/Withdrawals，Transfer仅Internal Transfers，两kind恢复只接受已明确的Internal/External。

新读器合同还覆盖假冒Fee、错owner、非法source、无关字段、空账户/币种及Uncertain拒绝，原pending保留；五类别的未知结果不可覆盖为另一token/kind。原回执/来源Hash/owner精确核对仍由Native及原消费者共同完成；reader不在前端重算正式UTC或金融结果。

## 当前证据

- 最终Native `.runtime/android-identity-qa/m3-cashflow-01a12402-current-native.json`：exit0、complete/sourceStable，**10.01秒**，9项声明输入当前0差；声明不是完整依赖图。只编译开发Native合同bin，不是当前App/ARM包。
- 原公开Runtime wire经过真实加密Ledger/typed pending：USD原现金1000，CapitalFlow +250/-100→1250/1150，Transfer +50/-20→1200/1180，独立常数断言；每次确认只增加一个原现金事件，同token重复不增加，完整冷回执/冷pending精确。另建隔离EUR账户证明USD来源不能映射EUR，不生成FX。
- wrong owner/access拒绝；只读恢复库中的broker preview/confirm先由原broker_month_view拒绝，精确返回BROKER_MONTH_SOURCE_UNAVAILABLE:CancelledOrStale。每个拒绝会锁定授权，合同在下一次拒绝前独立正常重授权并重新打开只读库。private pending读取精确PRIVATE_DRAFT_READONLY_WORKSPACE；恢复回本人库，原现金事件保持。
- 当前实际Native DTO只在service私有，`m3-cashflow-01a12402-current-dto.json`。对应最终前台 **26/26、0skip，13.0767272秒**，`service/m3-cashflow-01a12402-current-ui.log`；四个实际Native正负DTO消费使用原useEconomicPendingCheckpoint，没有替代其验证函数。Finance/private bridge和账户刷新仍是模拟边界，不冒实际App IPC或手机生命周期。
- Interest历史实际Native的两份正负pending DTO由当前原reader只读消费通过；这是当前reader兼容旧实际DTO，不是重新运行Interest Native或证明当前ARM/App。没有重复Interest14、旧Market设备或月钟114秒。
- Fee入口与Fee/PIL未知pending竞态为受影响相邻合同；未改原正负语义。TypeScript noEmit最后exit0。Node每子2048，全部test-concurrency=1。
- 原起停提交内存6979321856/3758096384、600秒、固定D缓存/jobs1不降；最终Native最小可用提交内存12937256960。AVD一直closed，原D userdata和参数未操作；没有用户主手机、真实身份/IBKR或Raw样本注入。

## 失败保留

首轮Native编译失败为新合同误用了RecoveryPrepare.path/BackupInfo.path，核原公开raw/recovery_code/package_path接口后修正；不是产品金融Bug。第二轮18.52秒已证明原四资金链。追加只读验证第一轮错误期待更深账本readonly文本，实际先被broker上下文拒绝；再一轮连用旧授权导致第二个请求IDENTITY_MISMATCH。读原authorize/dispatch证实错误会lock，按正常重授权分别验证后当前轮通过。所有错误收据/私有日志保留，未改产品锁定规则。

首次UI实现漏改prepare中旧Internal常量，13中1失败于CapitalFlow应发送External；修正为本人选择后通过。TS首次occurrence为unknown，显式typeof number收窄后通过。一轮错误在Native失败后启动不存在DTO的依赖消费，保留失败，不作业务red；最终只在当前成功收据和DTO存在且声明来源版本绑定后运行。没有扩大内存或无理由重跑旧链。

## 完整M3准确余项与下一步

成交/分红/费用/PIL/利息已知入口和证据继续见M3_INTEREST_CURRENT_HANDOFF_01a123be，不泛称整个后端缺失。此次现金流补齐了原单条资金来源入口与恢复；完整转账配对、多币种/组合scope、真实源及手机完整旅程仍缺。

持仓来源卡尚未绑定本地持仓首次对账入口/回执；NAV卡尚未绑定对应本地组合范围、估值时点与币种覆盖的首次NAV对账；公司行为源尚未绑定原公司行为预览/本人确认链。已经初核当前公开ReconcileFile/reconcile_file与原Import对账模块，下一先读该原seam及真实DTO，确定positions/NAV是否可直接复用，不能用现金余额替代NAV或把来源数量自动校准正式仓位。

新Interest/现金流源码未ARM/App/QA包/正常手机验证；旧Market包只对应原Market阶段，不能冒当前源码。正式用户交付须实际发行签名与验签，本轮未进行交付。官方Token缺失只跳真实来源层；完整M3/MASTER均未完成，不转M4。

原模型/权限guard再次exit0、targetVerified/permissionsMatched；实际sol/medium/never/danger-full-access，完整父归档/官方终态/streamSHA与逐字段继承账按原编排核，当前上下文包含继承内容，阈值不降。同步前最近SELF39.9% OK/有效188985，后续门禁另存收据，不将此数冒终态。ROOT已正式授唯一业务写权，不自建线程或消息ROOT。

收口复核：当前9声明输入0差；最终串行26/26与当前成功Native DTO绑定，完整依赖图仍未宣称。阶段门禁46.1% OK/有效237096，原平台权限与预算不降。workflow前后HARD_ERRORS none，AGENTS长度软警告保留，不改全局规则。

下一真实主能力选持仓来源首次本地对账：已确认ReconcileFile→financial_files::reconcile_file返回CashCheck，必须已有确认文件及账户映射，比较声明现金；core::import_reconciliation::report也是已确认synthetic CSV/TradeLedger现金报告。它们不是OpenPositions/NAV对账接口，不能换个标题就称复用完成。原broker_flex_positions已有稳定来源数量/成本/乘数，原position_projection已有settled/unsettled数量、移动均价成本及输入指纹；下一先核现有Ledger/Native投影公开消费者与公司行为/交收口径，在原负责人内添加来源与本地投影的只读比较回执，要求本人证券/账户/币种与时点映射、Raw/parser/hash绑定。不自动校准、不把券商税务成本当本地成本算法一致，不猜NAV/报价或配对腿。本轮仅核此实际断点与下一目标，未写下一业务源码；单一现金流阶段已完成，等待ROOT协调下一阶段，完整范围不缩小。

动态入口修改前快照`service/m3-cashflow-01a12402-handoff-before.md`；全WIP保留。回滚只撤此次两个来源卡类型/显式边界及typed pending分支、当前新增合同；共享Interest reader修复独立保留评估，不能删前任Interest或Fee/PIL实现。无reset/clean/stash/commit/push/release、安全/记忆修改或connected*AndroidTest。
