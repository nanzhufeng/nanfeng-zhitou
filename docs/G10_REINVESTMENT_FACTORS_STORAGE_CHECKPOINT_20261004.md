# G10 独立权益内部再投：公开核心与存储检查点

2026-10-04；唯一串行编码者01a102d2-406f-72c1-b8b8-28c44ebcc70a；MC-00/04/12/13。来源合同见[再投ADR](ADR_G10_REINVESTMENT_FACTORS_20261004.md)，前置实际申赎见[G10资本Native/UI/App检查点](G10_FUND_CAPITAL_NATIVE_UI_APP_CHECKPOINT_20261004.md)，完整范围见[G01–G24串行图](G01_G24_SERIAL_CONTINUATION_MAP_20261003.md)。完整G01–G24未完成；本检查点只闭合来源/核心/公开Ledger，实际Native JSON、原界面v3消费及新普通App尚待。功能审阅同步此层状态，原前端明确拒v3，未放开版本冒消费。

启动等待前任ready后，真实env线程ID模型门禁exit0/targetVerified=true，主线与自身实际gpt-6.1-sol/medium；新22SHA零差、prior21仅功能审阅状态有意差、全部交接suffix保留、25protected/330正式零差。全WIP/旧算法/schema/历史原bytes保留；不重capture历史收据。固定D缓存、jobs1/stack8388608/testthreads1，启动核C58785148928/D426241241088可用。无产品进程启动、无本轮App构建、未重跑31配置长测。

来源领域identity_fund_orders::Wire新增可选skip-none DistributionRights，原raw独立明确稳定分配编号、币种、税费前毛权益amount、实际生效时点、fee、tax与独立source；缺值不补。解析核编号/币种/正金额/非负明确费税/日期与来源、gross−fee−tax=原确认value=实际shares×NAV；不把申请金额或股份乘积当权益来源。原缺权益再投仍按旧语义重放并保持Unknown。来源域原File parse/raw SHA与完整Candidate/Confirmed/投影重放审计继续拥有验证；不新增现金事实、schema、依赖或金融写入口。独立原件只是本人合法使用声明下的本地资料，不冒第三方权益认证。

归因从同冻结closing publication prefix经audited_sequence读取完整候选/File/Confirmed；实际DTO confirmation_source保存候选及完整已确认事实（含File原raw/wire/SHA），不拿当前数据补旧冻结。限定零费税、权益/实际再投确认/原订单同一业务时点，实际正份额/NAV/value与原权益交叉核对、owner/account/catalog/fund/currency/ref一致及真实FX时点。拒缺权益、非零费用、跨业务点、期间未确认/终止、错误来源和缺直接FX；声明不能绕过。v3新增reinvestment_legs与dividend，空/None省略；旧v1/v2原字段及输出语义保留。份额滚动合并原申赎实际份额与再投份额，内部再投没有现金本金腿。

精确三分项：NAV=(末值−初值−外部申赎本金−内部毛权益)×末FX；dividend=权益×实际权益FX；FX=初值×FX端点差+申赎本金×(末FX−本金FX)+权益×(末FX−权益FX)。合计只减外部本金，内部权益不从最终收益扣掉，不叠旧基金分红/贡献小计。公开独立USD现金1000不变，基金100份NAV2/权益25/再投10份NAV2.5/末110份NAV3；EUR .8/.85/.9：opening960/closing1197/原收益237先通过且flows为空；基金NAV94.5/dividend21.25/FX21.25/total137，现金FX100，总FX121.25/total237。同币NAV105/dividend25/FX0/total130，使用真实NativeCurrency恒等，不捏造观察。

control-red先用旧缺权益原件，原PNL237通过但NAV Null；此时Unknown正确，不能称合格来源因子缺口。qualified-source-red原raw明确独立权益25/USD/250/fee0/tax0/source，cf.issues空及返回rights25先通过，原960/1197/237与空flows通过后NAV Null处失败，实际0/1/.62秒，才有效目标red。green-initial因误写FundOrderConfirmation.owner字段编译失败，已按来源Candidate/File实际owner修正，不改金融算法。green正向1/1/1.00秒；final Release13.73秒，2/2零ignored、3.49秒。7类来源边界：旧缺权益、缺明确fee、权益金额错、ref错、currency错、权益与确认不同点、毛26/费1/实际净25（来源有效，但本归因零费合同拒）。12类public core篡改：权益/份额/组件/时间/fee/FX所有者/换算额/重复腿/移到现金/末份额/空来源/版本错，全部清item及报告金额与dividend。

公开Ledger正常重开和同TestKeys认证readonly恢复/readonly重开核完整portfolio history bytes、跨币及同币贡献、两个新冻结与旧无声明冻结完整bytes；readonly拒覆盖确认。增加正常重开同币贡献/完整冻结及旧无声明具体Unknown断言后，verified最终2/2零ignored、3.02秒，作为最终公开证据。相邻v1静态公开Ledger1/1/1.02秒、v2申赎公开Ledger1/1/1.52秒，legacy旧v1/v2冻结完整bytes2/2/.58秒。Native cargo check --release --tests exit0/34.99秒只编译，不能冒finance JSON或真实DTO验收；core最终1/1/0秒核旧新增字段省略兼容，见g10-reinvestment-core-final.log。所有red/编译失败/green/相邻日志保留为g10-reinvestment-*.log。

下一真实Native lib沿原finance JSON再投确认→无声明旧Unknown→本人coverage冻结→actual v3→lock拒读→Offline正常重开完整history/frozen bytes。原贡献前端BigInt核实际NativeDTO NAV/dividend/FX、逐leg原Candidate/File/Confirmed/raw/wire/权益/份额与组件绑定和原冻结prefix；不能只信source非空或总sum自洽。原界面展示独立权益、实际新增份额/NAV、日期、来源和明确费税，兼容旧v1/v2；actual DTO DOM篡改/必要相邻/tsc，再唯一app.ps1 release当前源码inputs绑定、新普通隔离窗口/隐藏helper/finally清理。不得重复已绿公开存储全套或旧App启动。

继续非零实际费税、跨日期权益/净再投、双端转移、定存本金与实际到账利息、既有证券price/dividend/interest/fee/tax/FX一般混合及全部G01–G24；房产私募保险第一版不做。独立可信锚、未到账实际金额、真实格式许可准确率、本人金融GUI、旧发行receipt、新KeyP0与签名发布需具体授权输入。禁循环旧A/B/清910/明文fallback/同库第三hash/放宽floor，无provider外发/正式数据凭据设备干预，所有环境禁止connectedAndroidTest。唯一串行接续、原24行与全历史字节保留，不以局部绿或prompt结束总目标。
