# M3单月已知失败：正常设置原因与安全处理指引限定通过

2026-10-12；ROOT01a08ba0只读、writer01a12e64。本轮唯一生产UI增量已完成，完整MASTER/M3保持Active；不放行手机、真实IBKR或发行。开始1798WIP全保，无newthread/subagent。

## 用户结果与唯一负责面

原BrokerMonthSettings任务仅显示“本次请求失败”，未消费实际已持久化的KnownFailure；用户不知道认证/IP/Query等差异。现在仅failed任务按实际Rust序列化的10枚举严格白名单显示中文原因和原流程安全下一步；null/未知字符串/数字/对象统一未核实兜底，绝不渲染任意failure原文、Token、URL或响应body。没有新增状态/effect/请求/重试/按钮/弹窗/导航。

Owner/API沿原身份与租约→android_broker_month→Runtime.broker_month_view/回调→broker_months::Job.failure→MonthReply→正常BrokerMonthSettings。KnownFailure为Authentication/IpRestricted/InvalidQuery/InvalidReference/RateLimited/Unavailable/InvalidResponse/RedirectRefused/TooLarge/CredentialEcho，serde snake_case；绑定确认10前台key完全匹配，不改金融、认证、枚举、日志、Raw或Reference。

ROOT审查补充：failed+invalid_reference仍可能保留Reference，原无条件说明却承诺可续取。已加独立行为红灯并最小限制说明：只有generating/get_unknown陈述沿同一任务续取；其它保留Reference的状态仅说明记录保留、不保证有效或可续取。失败不新增续取按钮。request_unknown/get_unknown不展示残留failure提示，不被重新标成确定Failed；显式download/resume/cancel、原任务Reference与epoch控制保持。

同步已有ibkr_token_private_store功能审阅说明，不新增条目或常驻入口。React静态白名单置于组件外，纯render派生，不扩大请求或依赖。

## 真实红绿与验证层

- 原组件先red：19 tests/6pass/13fail/0skip，9239.6841ms；缺失正常失败指引和当前身份提示的AssertionError，原4个取消/原件/来源交接合同及Unknown控制通过，不是环境错误。
- 最小实现green：19/19/0skip，6056.7035ms；原Token设置相邻5/5/0skip，6755.59ms；TypeScript noEmit exit0。
- ROOT Reference冲突独立red：20 tests/19pass/1fail/0skip，6317.8871ms，精确失败于Failed Reference不得承诺续取；最小copy修正后最终20/20/0skip，6794.8325ms，TypeScript再次exit0。
- 所有Node进程2048MiB、test-concurrency=1、串行。本轮共25个不同通过用例：最终单月20加Token5；Token5在Reference纯说明修正前运行，Token代码/命令未改，最终单月已覆盖Reference状态，不虚称Token5为该修正后的重跑。
- 覆盖10类型/null/未知敏感值及prototype key安全兜底、刷新只有status、Unknown Send默认禁止重复请求、Get明确同任务resume、失败Reference只保留记录、身份切换后迟到旧failure不覆盖新提示。原件/取消/迟到/来源交接4例保留。

真实React组件+模拟bridge合同，不是Android/Windows GUI、视觉或真实服务证据。此阶段没有Native/Cargo/App构建或AVD/ADB/设备资格采样，没有真实IBKR调用。原76ef APK未重建，不能声称包含本轮新UI。旧genericFee Native26/9当前仍匹配；其旧UI声明输入现在catalog一项变更，旧绑定只代表原阶段，不再声称其UI当前全0diff。

## 证据与当前指纹

最终小绑定.runtime/android-identity-qa/m3-month-failure-reference-final-binding-01a12e64.json，SHA030e340903041dabe9fcb5d206ddb4a71d7cd84b84f0259f489829de11f5b8a4。初始24例绑定efed5f…及所有red/green/Reference red/green/Token/ts日志原样保留，不回写洗白；对应binder和真实Native/API seam只读hash也在绑定。是声明输入hash，不是完整compiler/Vite依赖图。

当前生产BrokerMonthSettings SHA66a6a20bb30f82c55dc3970bec1907d00853d7c430ce5a1b8a2f0384182ba6c3；featureReviewCatalog SHA282e804e4f69e4419c2d93a4979d5d045515df40c223fe11972bf8a5a7b34c3a；单月测试/Token测试完整SHA见小绑定。生产差异只有白名单纯展示、Reference说明状态限制与已有功能审阅文案；新增测试在原文件，无全QA重构。

## 收口、保留与未验

fullguard双方sol/medium/never/disabled/d127…完全匹配；实际ROOT turn01a12e86、本turn01a12e93同sol/medium/never/danger-full-access。原JS开始46.90%、中50.01%、Reference收口51.48%均OK；最近effective272837，父证明仅官方wait/真实UTC/只读归档整流hash刷新，继承计数/阈值/权限不改。workflow前置HARD_ERRORS none，AGENTS软警告保留。

状态改前快照.runtime/android-identity-qa/m3-month-failure-before-doc-01a12e64。回滚仅撤本轮白名单/helper及failed展示、Reference条件说明、catalog新增句和测试增量；保留原1798WIP、原金融与Raw、原APK/EXE、原失败和本轮收据。原ephemeral Cargo QA target仍依赖忽略.runtime，干净clone/CI/再运行债务仅记录，不展开或改变Cargo。

完整M3用户链实际App/手机、真实Query/官方原件对账、两屏/8owner/折叠、其它资产范围、长期试用和正式签名发行仍未放行。本最小阶段后停止代码/测试/构建与扩case，官方terminal交ROOT复核安排，不自派新线程。

最终收口：原JS OK/context52.67%/effective279306；workflow后HARD_ERRORS none；fullguard回核一致，生产源2/测试2/只读API seam4当前0diff。1799WIP（1798原有加本交接1项）保留。单月测试SHA7e88b0e5062f4078f7350fe476a692baf7552c1ba164e44c282b5d6a3ca471e5，Token测试SHA3ae2e27ffeab6c0b9b0f232af7e52628bad07a76976c1b69bbd10b65c2f38242。至此仅收口，不再采样或执行。
