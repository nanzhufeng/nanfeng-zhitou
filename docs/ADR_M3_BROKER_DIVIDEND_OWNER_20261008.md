# M3 券商证券分红来源与原权益／现金所有权

本增量属于完整总控 MC-14/15/16 的 M3 来源和证券分红闭环。完整 MASTER、MC00–18、M0–M5、11模块、G01–24及 MC-17 范围保持；本增量不构成 M3 或项目完成。

已确认缺口：通用 `broker_economic_preview(Kind::Dividend)` 在没有已审阅证券权益时也能准备新现金，不能充当完整分红。公开 SDK 红灯保存为 `m3-dividend-sdk-red-01a11904.json/log`，现源码对此入口及其未提交确认拒绝；已提交旧回执仍可读，不改旧事实。

证券权益仍由原 `corporate_return_sources` → `corporate_application_workflow` → proposal/review/apply owner 生成；现金仍由原 Journal/Cash writer 持有。新增 `broker_dividend_receipts` 只协调来源与现有权益、现有现金关联，不创建公司行为、不写新现金、不猜税款或金额。完整 Broker CashRecord、RawID/SHA/parser version/stableID/符号/Conid/精确 decimal 和人工映射保留。当前仅接受明确审阅的净额源记录与原 `Dividends`，Payment In Lieu 仍拒绝，不能等同处理。

明确 gross/tax/net、ex-entitlement、原币和证券上市线逐项匹配原已应用权益；付款时点与所选已记净现金匹配。原 `FinancialPrefix`、原收据 token 和临时 5 分钟候选维持确认边界。源回执绑定与原分红收入绑定在原数据库同一事务追加；事务内外遇原绑定都拒绝源半边成功。来源稳定身份跨版本不能重复关联，同额不是身份；原手工回执已经关联的权益不能再从券商入口重复认领。旧通用券商来源若已写到其它现金则拒绝新映射；同一已有现金只读核对原来源记录。回读源回执须精确读回并比较原分红回执，不能仅有来源绑定就宣称完整。

定向 Storage 公共 SDK 合同证明：旁路封闭；原位2股、每股5、明确税1.25、净现金8.75；取消不关联、确认幂等、现金事件不增加、旧原收据拒重复、无确认或金额／除权日／现金不符拒绝、重开精确。原范围收益消费者先在无行情时冻结未知综合值并读出净收入8.75；再用明确合成报价和原行情确认得到外部净额0、净分红8.75、成交费-1、综合盈亏7.75，贡献及现金事件重开保持。3项 SDK 与原费用退款邻接1项通过。wrapper 的 `stage=native` 标签仅是历史运行器分类，实际命令为 `nanfeng-storage` integration tests，不能扩大成 App Native Runtime。

未完成边界：只有 Flex Raw、尚未入账现金的完整路径，仍需受已审阅权益保护的源现金唯一入账，再关联原权益；不得为了验收用手工 Input::Cash 凑现有现金。Gross Dividend 与独立 Withholding Tax 源行、拆分或多现金腿、跨 CSV／Raw／旧源收据的全面来源唯一性仍需正常原 SDK 合同与来源审阅，不能推断零税／abs或合成应用。当前代码只完成既有净现金关联，不据此宣称全场景。

专用 source-bound Native 请求、Android 原公司行为／分红白名单、月档既有表单与源交接、正常手机及正式签名交付尚未完成。当前133手机包保持，未新编译安装；正常 AVD 已关闭。无新增常驻导航；设置原功能审阅条目更新分层状态。全部既有 WIP、私人资料、恢复材料、旧包和固定缓存保持，不提交、推送或发布。

## 2026-10-08 首次来源现金月档UI／合并QA（01a119e1）

沿原MonthParsedSource→DividendSource低频表单新增显式现金模式，默认ExistingCash仍省略wire cash_mode以保旧协议，FirstSourceCash明确传空draft cash_root；预览核Native生成的非空32hex root，不能与空draft比较。原应用权益及gross/tax/net/ex日期、账户/上市线/原币/UTCoffset/人工依据仍逐项审阅，不前端生成Application或现金事实。标准Flex时间仅用于提前显示已有匹配现金提示，未识别时间格式仍由原Native解析和拒绝决定，不另建财务计算。来源指纹变更清两轮同意及迟包，模式切换清现金选择和同意；未知保同token/settings并阻取消与重提，完整receipt后才原账户读回。

有效UI红灯是旧页面无模式选择且要求已有cash root；最终15组件、6整页及6费用邻接与types通过。Ledger已有身份/解锁/可写WorkspacePanel保留表单继续使用，不改其隔离条件；首次丢响应真离market及关窗返回原settings、错root/mode/来源/权益回执均拒提前account read，确认response.snapshot不接纳。旧SDK/Native消费输入当前复用，ARM offline通过；一次QA包62743fbf…实际Vite/Cargo/NativeZIP/v2/原Debug QA证书绑定，非正式交付。原AVD已无快照正常启动及系统PIN/Launcher、旧PM133实核，新包尚未安装，本轮尚未重新采全owner或验真实Raw首次确认。SQLite故障注入与其余M3/M4/fullMASTER缺口保持。权威m3-firstcash-handoff-01a119e1.json，不将宽源码库存冒执行依赖图。

## 2026-10-08 首次来源现金 SDK／Native（01a119bd）

原 Draft 新增可选 cash_mode，旧字段缺省 None、序列化省略，保旧协议和已有现金模式。明确 FirstSourceCash 才允许不选择已有现金；生成原 Journal cash root，原已应用权益、gross/tax/net、除权、证券上市线／币种和付款时点保持原核验。有可匹配现金必须使用已有模式；不能通过空 cash_root 绕过原模式。原 dividend_cash_receipts 增加同事务 posting 协调，events::append_tx 与原权益绑定、券商来源绑定在同一 SQLite write_domain 中完成，不建立第二账本或推导税款。取消和 false confirm 不写，同 token 回执／重开保留。

首次现金证据使用 broker_dividend_receipts 专属来源及完整 Receipt，不伪装手工现金，不用通用 economic Dividend 旁路。原收益来源 router 识别其精确 Receipt token；分类、declared dividend 与归因消费者复用同一现金记录核验，绑定 root／owner／账户／币种／金额／业务及记录时点。旧来源行为与旧冻结报告不覆盖。公开 SDK 首次模式及已有现金、旧权益 Receipt、无权益旁路4合同通过，包含净收入8.75、external0、P&L7.75、dividend8.75／fee−1及重开；7项错绑定负例保持拒绝。真实 mobile-broker-source-contract --dividend-first-source 通过取消、独立确认、回执、cold、只读与返回。数据库写故障注入回滚尚未另测，不据同事务代码扩大成全部故障分支已验。

权威 .runtime/android-identity-qa/m3-dividend-firstcash-handoff-01a119bd.json。早期红灯／误用 generic SOURCE 及消费者拒绝的失败日志全部保留；不删除独立 consumer 金标或换引用凑绿。月档 UI 模式选择仍未实现，ARM／新包／手机未验；旧8e7仅绑定此前源码，新8e7未安装、安装133保持。下一沿原 MonthParsedSource→DividendSource 低频入口完成两模式、预览取消、独立确认、精确同 token／未知 settings，功能审阅同步，随后必要 types／ARM／一次合并构建和原 AVD资源门禁。完整M3／MASTER及其它来源缺口不缩范围。

## 2026-10-08 Ledger整页与合并QA包（01a1198e）

正常 InvestmentWorkspace→Ledger→设置原月档入口的整页红灯实际证明：丢响应后切到market，按page条件挂载的BrokerTokenSettings被卸载，未核实的源回执状态消失，关闭保护不再阻止退出。改为复用原WorkspacePanel延迟挂载并在已访问后保留隐藏表单；身份、解锁、只读条件仍控制清除，不新增持久存储或第二账本。整页三场景证明正常确认／丢响应真实离页关闭返回settings同原表单／错来源和错权益回执不能提前读取账户；确认仅一次，正确回执后才原账户read，确认响应snapshot不得代替。实际范围收益来源及预览资格在确认开始时撤下，旧跨币估算标过期，核实后仍须重读，不自动冻结旧报告。

原费用整页相邻2项、types、ARM offline通过；已有Native真Runtime消费Rust/Cargo哈希仍一致，不重跑既有矩阵当新进展，额外3个TS捕获漂移保留。一次合并QA构建129.27秒、Native与APK内库SHA一致，原Android Debug QA发行身份保持、原133包保护；新APK SHA8e7c7083b8b4b39df1dbb9442f987d3b04bbee82ba7368e07a17625ee2e9f5e7，非正式签名交付。构建后只扩展同一测试的范围收益来源断言，生产源码未再改，旧测试捕获已漂移明确列出，不重建包补元数据。

权威.runtime/android-identity-qa/m3-dividend-ledger-build-handoff-01a1198e.json。实际AVD启动余量9028227072B小于11274289152B，AVD保持关闭，新包未安装、手机未验；不降门槛、不关闭用户App或扩分页。完整首次源现金入账、独立税／多现金腿及完整M3仍未实现，本轮只收口原既有现金关联整页和编译层。

## 2026-10-08 Native／月档UI增量（历史01a11941）

唯一owner01a11941补齐来源绑定Prepare/Confirm/Cancel/Receipt及原CorporateSource/Application/DividendReceipt Android白名单。CorporateSource原身份临时预览由InvestmentSession协调并沿原Ledger冻结，未创建新权益或现金owner。公开开发bin实际Runtime已通过原来源取消/发布、应用、已有现金关联取消/独立确认/幂等、完整回执冷重开、旧source拒绝、只读实际writer拒绝与返回原库保真；身份/OS边界是明确fixtures，不代表ARM或实际手机。

原月档低频表单已贯通Ledger→TokenSettings→MonthSettings→ParsedSource，复用原DivReceiptView，显式选择来源、证券、账户、币种、截止、除权、gross/tax/net和现金。UI不造Application/hash/净额；Decimal仅字符串协议格式化。未知结果保同token核对，草稿标注settings，回包整draft/provenance/原association精确核对；Ledger撤旧snapshot并使原收益读模型重读，已知回执后才读取账户。5个分红组件合同、4个原费用邻接及tsc通过，不能替代整个Ledger报告失效／真实导航返回或手机验收。

权威checkpoint为 `.runtime/android-identity-qa/m3-dividend-native-ui-handoff-01a11941.json`；Native宽捕获3个未消费TS后续漂移精确记入，不回填hash，Rust/Cargo消费输入仍当前、UI最新捕获当前。本轮尚未ARM／新package／安装；上述旧“Native/表单尚未实现”仅保留为前阶段历史，手机、签名、Flex-only、多税现金腿和完整M3欠项仍未完成。
