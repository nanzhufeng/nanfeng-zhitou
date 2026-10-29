# M3 数量与成本金额对账：限定原Runtime与DTO已绿，余项未完成

2026-10-11 15:29 +08:00；ROOT01a08ba0只读，本聊天01a12996唯一writer。预算HANDOFF73.20%/有效563551/3轮，原JS已官方刷新归档父证明，非审批；此后仅收口文档/只读回核，停止业务，idle交ROOT，不自建线程。完整MASTER/11模块/G01–24/M0–M5/MC17保持，完整M3前不跳M4。

## 本轮结果与修改

参见ADR_M3_POSITION_COST_COMPARISON_20261011。source broker_position_comparison原status只比较quantity。公开Native先red：2股/来源成本200/原账面201，返回matched而期待difference。实现v2成本证明，数量/成本/总体状态独立，复用原Ledger.read_at/PositionProjection精确Decimal；数量相同成本不同只报差异，无校准。

源缺成本保持None并升级position parser组合版本；原costBasisMoney与本地成本V1/V2/V3分别保留政策，不用市价/手续费猜金额。已交收口径仍有未交收量时成本Unknown；交易日总量4/成本221正常matched。账户使用原activity_cash_mapping，不把客户端两个ID自洽当映射：已确认A且B有相同2股/201也拒绝；未确认来源只能成本Unknown。无新映射表/Schema/金融模型。

普通月档组件新增低频成本口径与原账户审阅字段，展示数量/成本/source/local与Unknown；旧无cost_proof回执标历史数量范围。功能审阅沿featureReviewCatalog原ibkr_month_parsed_source条目同步，无常驻导航。

## 已验证工程层

目录均.runtime/android-identity-qa：
- 最终m3-position-cost-01a12996-final-native.json：exit0/complete/sourceStable，22.66秒，31声明输入回核零差异；source-shared原Runtime开发包，非普通App/ARM。EXE SHA737bdfcfbfc0a409e1c5e12567818e0e4f86c7df11a4de863538762fe779c170。
- 真实DTO service/m3-position-cost-01a12996-final-dto.json，SHAa61de04b1074a01c0d5e4bff48713bc427d3dc65ae1ec0f7b2251a576d789000。9个独立样例：2/201双方matched；无投影unknown；2股成本200↔201差异；3↔2数量差异但成本201相同；缺成本unknown；乘数2不适用；已交收2仍有未交收2成本unknown；交易日4/221 matched；未确认关系来源成本unknown。
- 原Native还有owner/access、同币B自洽声明拒绝、Conid/currency、重复命令、当前Raw改版、冷读、原3个v2回执备份/恢复行精确、只读写拒绝、损坏SHA备份拒绝、旧Portfolio Frozen不变。原summary硬编码matched1/difference1只指旧基础子集，不当9例计数。
- m3-position-cost-01a12996-final-frontend.json：真实DTO消费者11/11零skip/4.08秒；TS0/0.67秒；相邻原月档入口1/1零skip/3.32秒。仅组件合同，非手机GUI。各Node2048/test-concurrency1串行。
- m3-position-cost-core-final-01a12996.log：原解析合同3/3，覆盖精度/原文、Unsupported/歧义、缺成本不补零。未重跑旧11/core reason矩阵。

## 原始失败及资源

red11.17秒是真业务matched误报；green1 22.42秒Decimal私有方法编译失败，green2 59.63秒旧Native消费者Option.to_string编译失败；green3 57.60秒只认可V1而实际原投影V3，修正为已有V1/V2/V3，非放宽未知政策；green4 21.80秒Cost已difference但夹具仍期待source.quantity3，实际新Raw只改成本到200/数量2，期待改正且另立真正数量3样例。green5 20.23秒重复Raw去重后驱动用max version误取旧乘数2；最终改本次job.raw_id并核原文SHA、parsed数量3/4及缺成本，添加独立XML注释避免旧Raw去重遮住当前样例。全部日志/收据保留，不把编译或驱动失败算业务绿。

green6首绿23.46秒；初次DTO消费者失败是相对路径受App cwd影响，改绝对路径后10/10+TS0+入口1/1。随后同步功能审阅、加入原关系缺失例并最终完整绑定11例。Core首命令PS吞--导致参数错误，后用数组原wrapper3/3。无内存触线重试。

固定D缓存/jobs1/offline，Native6.5GiB开始/3.5停止/600秒；最终最低7175262208字节，自有树采样峰值3060232192，无残留。未扩堆/分页/杀外树/安全配置。无AVD/设备/connected/真实资料凭据/外发/commit/push/release。

## 未放行与下一步

旧数量-only实物回执的原JSON/Hash/历史parser/恢复只读与正常UI演练尚未完成；目前default/skip-none兼容实现不冒称该实物证据。v2审计验证存储数学/范围，但confirmed_account历史锚定原Trade/Cash关系的重算Hash伪造包独立负例待补。新增5个扩展样例也未单独覆盖全部恢复矩阵。旧数量回执本身不是成本证明。

原两APK7227acab/e80ede87与depfile/前端绑定全部属于此次成本修改前版本，保护保留，不称当前源绑定。下一里程碑才新App/ARM/正常手机/8owner/折叠；无截图/正式发行身份验签/真实IBKR。Short/基金/乘数、全账户、完整成本/公司行为与NAV等MASTER余项仍在。

ROOT下一优先本成本主要结果的历史v1与恢复锚定缺口；回核源码/当前31输入与DTO，按阶段定向补证，不重跑已绿枚举或直接跳M4。1731原WIP保留，本轮仅改原核心/存储/Native断言/组件/功能审阅及文档。回滚只撤本成本增量，不还原业务库、旧包或旧WIP。
