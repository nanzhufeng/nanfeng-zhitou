# M3 月档历史草稿竞态修复与当前 x86 QA 包

> 最新收口：月档竞态56/56与TS0；同原HANDLE正常退出误判独立red→最小修正，原必要pure47/47。精准重绑两个monitor，修正原因后的App实际构建 **complete=true／exit0／33.03秒**，kernel Job无unknown／excluded／residual／Win32／cleanup；APK d6ef8009／SO187a3031／实际Android Debug验签通过。旧80.48秒PARTIAL永久保留，旧PID根因仍未知，不将后验修正推定为旧PID解释。两轮独立收据，第二轮已获ROOT具体机制与修正后验证授权。完整MASTER仍Active，无设备／真实IBKR／正式交付。

2026-10-12；ROOT01a08ba0只读协调，唯一writer01a12f86-e2b5-7043-910a-f025e4333171。当前项目摘要见[PROJECT_STATUS](PROJECT_STATUS.md)。完整MASTER MC00–18／11模块／G01–24／M0–M5仍Active，不能以当前局部通过结清。开始前按项目fullguard回核ROOT与writer均gpt-6.1-sol／medium／never／disabled；原JS预算门禁以官方父terminal、真实clock和全流归档哈希刷新证明，未改账或权限。旧父G03仅路由历史，不恢复旧目标。

## 本轮生产结果

Ledger唯一fundDrafts登记仍是草稿权威，JournalDraftSnapshotContext仅作读投影。BrokerMonthSettings现在在历史和返回最近回包采纳前查看最新登记；等待期间新编辑成交来源或勾选解析确认时保留原Raw、原表单、Query和账户，不误切页。初次status没有旧Raw页可卸载，因此仍允许读取状态和Token引用；已有页遇真实source变化仍清页，scope／owner变化及晚到回包保留原隔离规则。

readActive与既有active及新的cancelActive同步守护函数入口，读先发和mutable先发的同事件批次均不能越过互斥；resume过程中仍可明确独立cancel，不把取消一律禁用。按钮状态与同一机制同步，没有第二套金融草稿真相或广泛guard重写。

MonthTradeSource的prepared来源仍是未确认候选，沿原登记阻挡替换Raw；本人清空解释输入可释放翻页，不自动确认入账。功能审阅沿原ibkr_token_private_store更新实际行为与理由，没有新常驻按钮／弹窗／导航。

## 红绿与当前源码绑定

- 原真实行为red：deferred history回包卸载刚编辑表单；同批history后仍发送resume/cancel；prepared后被解除草稿登记。ROOT复核再捕获反向mutable先发仍能启动history，以及无旧页首次status被无关草稿拦截。均通过公开组件与mock外部bridge复现，不注入SQL或金融journal。
- 正常LedgerHistory从6增至15个用例；同轮必要单月20、解析14、共享Ledger7，共 **56不同用例／0skip，TypeScript exit0**，最终 **23.6754711秒**。实际绑定 `.runtime/android-identity-qa/m3-history-race-final-complete-ui-01a12f86-binding.json`，SHA **437758e44456485d2df74d223da4df94170bdb91945e6b8d34e82ca78420cc8e**；17项声明直接输入before/after一致。更早53轮保留为对应版本结果，不能替代最终56轮。
- 真正History Native DTO沿前轮公开205任务／100-100-5／冷重开收据复用；Native Rust未改，不重跑已绿Native。原26声明输入与349项实际depfile观测哈希当前一致；不是跨crate App完整编译图，Android IPC没有实测。
- 最初DTO相对frontendcwd设错引发ENOENT，之后中断留0字节日志，均不是行为red。断言原DOM对象可能展开过大，改为布尔身份断言后得到明确red；没有加堆或分页文件。所有Node子进程2048MiB、串行。

## 必要映射与第一次实际 App 构建（原PARTIAL）

新可追踪 `scripts/build-broker-month-history-qa.py` 精确复用旧mapper断言与原构建main／底层guard。旧23输入19当前逐字一致，4个实际差异为broker_months、broker_flex_http、QA entry及runtime manifest；前两项旧／新哈希显式固定并绑定当前History Native，QA entry原mixed主体保持逐字、manifest仅剥离明确3个已登记QA target。NAV／generic既有证据对应这两源码与manifest差异同样明确，不假称旧cases全部current。保留原exe／entry／DTO／归档／监控断言，只将旧UI schema后缀换为实际56轮绑定；不伪造旧schema或宽whitelist。

metadata经固定D缓存cargo.ps1 offline核正常App target存在；History两处target均显式foundation-probe保护。Android正常编译源码注册identity_broker_month，History分支经local_ai前后授权走只读Runtime，位于mutable dispatch之前。代码与编译注册证明不等于设备IPC调用。

第一次实际x86 QA构建80.48秒，root exit0，原3.5GiB停止／6.5GiB三采样启动／600秒／jobs1／8MiB／Node2048／Hidden Job门禁不变；最低free commit **15489912832字节**，不是资源不足。固定D:/CodexBuildCache/nanfeng-zhitou-target，C/D空间已核，不创建第二缓存。Rust dev实际45.57秒；Tauri symlink报错后原脚本已有校验复制回退及Gradle打包，没有修改开发者模式／系统权限。813生产／598测试／11监控输入保持稳定。

**整轮App验收 PARTIAL**：原 `.runtime/android-identity-qa/m3-bound-history-race-job-app-01a12f86-x86-64.json` complete=false、ownershipUncertain=true，唯一excluded实例 **PID196172 / creationTicks134362737776694749 / job-instance-not-proved**；residual、Win32失败、cleanup为空。不能用exit0、实际APK或后续只读包核验将该收据改成PASS。原53/56 UI及前轮Native层分别保持其对应PASS。

## 实际包只读复核与 Job 限定诊断

另存 `.runtime/android-identity-qa/m3-history-race-readonly-artifact-01a12f86.json`：当前APK **d6ef8009153927528111b1491552a61609517a065cb85a55f6143a60b1e4f473**，572821606字节；内嵌app SO与固定缓存实际SO完全一致，SHA **187a3031eb201c89a40c6f04da6273e87b657cef89604585e0f3cbd110bedcbc**；仅x86_64 ABI，原Google OCR库与previous包一致；ZIP最大未引用间隙4096。manifest SHA149094eb…，实际包名com.nanzhufeng.zhitou.poc.debug；实际Android Debug证书 **0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3**。只能称QA产物核对，不是正式签名交付或设备运行。

旧35cfcdf0…包在 `.runtime/android-identity-qa/history-race-job-app-01a12f86-x86-64-previous.apk` 完整保留，不覆盖已发布资产。首次补充包复核错误地假定只有app SO，随后核实原APK也有Google OCR库；第二次错误地假定无.debug后缀，随后核实源码identifier、当前与previous manifest Debug后缀一致。修正夹具预期后只读核对成功，不是App重建或产品修复。

`.runtime/android-identity-qa/m3-history-race-job-diagnosis-01a12f86.json` 只读限定实际一个实例：149次资源样本中该PID／birth命中0，从未采纳为资源实例。_job_proved聚合拒绝可能由创建身份不等、存活不确定／已退出或Job成员不成立触发；收据没有逐条件快照，不能确定哪一项，进程镜像／用途亦未证明。当前PID不在现场，不能回溯补原HANDLE证明，不按时间窗口推断、不控制未知PID、不改stickyUnknown、不盲重跑build。源码读取指向这三个判据，尚无证据支持改掉任一安全判据；未来若选择修诊断，仅补原调用点逐条件观测后再由新真实实例证明，旧PARTIAL永久保留。

## 同原 HANDLE 正常终止修正与当前 App 放行

ROOT给出的机制经独立public backend seam真实red：新candidate第一次birth+aliveTrue+specificJobTrue已证明，同原HANDLE在第二次准入核验前自然终止；known循环前置存活检查与_job_proved之间亦有同窗。另有已准入实例在资源采样时正常退出的red。这里仅证明该机制，不证明原PID196172实际发生其中哪一项。

Ownership._job_proved只对已知同Instance/HANDLE、同birth，或本次新candidate紧邻第一次完整证明后，同原HANDLE明确False终态，返回非live并跳过采纳／采样／动作；新candidate第二证明未通过仍不admit。首次未证明即退出仍sticky unknown。normally_exited只识别已准入原HANDLE、同birth、确切终态，避免AppBuildMonitor把自然终止误当资源计数失败。先前已denied实例、WAIT_FAILED、错误birth、活着时membershipFalse及真实counter失效继续sticky拒绝；不按时间窗或PID重开，不清未知标志。

原必要5模块pure最终 **47/47，0.053秒**，.runtime/android-identity-qa/m3-history-job-natural-exit-complete-01a12f86.log；绑定 .runtime/android-identity-qa/m3-history-job-natural-exit-complete-proof-01a12f86.json SHA **5bd4fe8769e467ccb297609753f744e2fd7631e1535d5ad80dbc27ea592f7ac9**。仅两个实际monitor旧→新精确哈希进入当前mapper，所有green／red日志和5测试源逐项绑定；旧History Native是其原monitor版本下的证据，业务26输入与349观测项仍同当前，未重跑金融Native。

原builder增加明确--proved-natural-exit阶段tag。先严格precheck，再ROOT授权的一次修正后App验证 .runtime/android-identity-qa/m3-bound-history-natural-exit-job-app-01a12f86-x86-64.json：**complete=true／exit0／33.03秒**，sourceStable和monitorSourcesStable，actual Vite/Cargo、原复制回退／正常Gradle从absent APK打包均已观察。三启动commit为18250137600／18224754688／18257195008，最低16042586112B；原资源门槛不改。813生产／598测试／11监控稳定；kernel Job归属完整，无unknown／excluded／residual／Win32／cleanup。只对本人已证明vctip原HANDLE终止并等待terminal；不动作旧未知PID。

当前APK/SO字节仍为 **d6ef8009…／187a3031…**，普通QA签名与包布局原检查实际通过；业务源相同、缓存复用下相同字节不是旧包冒用，第二轮从已保护并移除generated APK后重新正常打包。第一轮d6ef包在history-natural-exit-job-app-01a12f86-x86-64-previous.apk保留，原35cf仍在第一轮previous保留。原80.48秒PARTIAL与诊断JSON未改，仍无法解释其真实未知判据。当前App产物／新monitor层限定PASS，不等于Android设备IPC、正式发行或完整M3。

## 现场、后续与回滚

前1810all口径（原1809加builder；normal1673只是目录合并口径）全部保留，没有reset/clean/stash/worktree/子代理／真实凭据／外发。动态修改前快照 `.runtime/android-identity-qa/m3-history-race-before-doc-01a12f86`。全局规则／记忆不改；本轮workflow审计HARD_ERRORS none，AGENTS长度软警告保留。

预算阶段门禁实际OK47.05%／effective363972，无用户审批缺失或权限／资源阻断。当前生产竞态、当前App构建与新monitor验收已限定完成；旧原Job仅为历史PARTIAL。ROOT继续完整目标，优先M0手机用户闭环及M2连续性真实缺口；设备不足仅跳该设备层，不重复金融微案例／当前App或再追原PID。无AVD/ADB／所有connected*AndroidTest／设备部署／真实IBKR／ARM新包／正式发行。没有实测手机外屏、内屏、连续性、全部11模块完整用例，M0–M5与G01–24未完成。

回滚只逐块撤本轮BrokerMonthSettings草稿／互斥增量、catalog说明、相应新回归与两个runner变动，保留所有原WIP和收据；动态入口可从快照恢复。不要从HEAD覆盖原改动，不清根、凭据或改guard。当前writer收口停止源码／测试／构建，官方terminal交ROOT独立回核和串行继续；不自派线程或复活父goal。
