# 当前 ETF-v3 / 恢复 NAV App 两 ABI 交接

2026-10-11；唯一 writer 01a12ad9，ROOT01a08ba0只读。当前短摘要为 [PROJECT_STATUS](PROJECT_STATUS.md)，产品及全部范围归完整 MASTER；MC00–18、11模块、G01–24、M0–M5均未整体完成，M3保持Active。开始1757WIP全保，无新线程/子代理、设备、发布或真实资料操作。

## 本轮边界与代码

不改金融/产品源码。原 App wrapper 的 ParentPID 递归和基础构建器 taskkill/PID/T 停止路径已替换；新增 scripts/monitor_app_build_runtime.py 复用原 canonical monitor_process_ownership.py 的 Ownership / WindowsBackend / stop_created_root，不复制追踪算法。canonical源码本轮未改。

同Popen原根句柄、pid+FILETIME ticks、父实例关系、query候选与已证明action handle、同handle核验采样/终止；unknown不操作。根创建时间不可读时，只沿原Popen terminate/finally wait，子树未知保持complete=false。正常完成仍仅处理已证明vctip helper，其他残留/不确定性不放行。App不再以PID查询计入金额或使用树杀。资源声明按明确名称/属性AST节点加载，去掉行号切片及隐含导入；不执行Native monitor目标入口。

原入口 .runtime/android-identity-qa/m3-current-app-build-01a12996.py 现接受 arch 与唯一tag，直接调用原基础build模块的run_build，不做字符串替换拼装。App追踪原Popen build pipeline；前置/后置审计子命令不冒称完整全系统追踪。10份实际监控/构建/库存源 before/after 哈希统一，canonical/helper/resource source包含在内；不声称完整依赖图。

## 红绿与真实构建

- 原App sample_owned AST seam真实red：90172新根，原156104/126104创建时间早于根；原结果30，应仅10。red.log保留。
- App pure **7/7**，canonical相邻 **16/16**、零skip；旧实例反例、合法多级采样、PID复用、清理action句柄竞态、创建失败原Popen清理、命名资源加载和无树杀合同。全部mock进程动作，不操作实际外树。四份新/改Python AST检查通过。
- App wrapper红灯保留原三个PID及原先后关系，以100/110/200归一化时间fixture检验；不是原FILETIME数值。canonical16例另保留原FILETIME134361892980085190/134361890014754340/134361890015097250的真实旧元数据反例，二者分别报告。
- 原fresh启动3采样门槛6979321856B、停止3758096384B、600秒、C>5GiB/D>20GiB、固定D缓存、offline/jobs1、每Node子2048、子env栈8388608保持。无heap/pagefile/安全配置变更。
- ARM64普通原scripts/android-build.ps1构建exit0，**132.19秒**，complete=true/sourceStable/monitorSourcesStable/ownershipInstanceBound，uncertain=false、残留空。启动三采样10566803456/10556579840/10536947712B；最低5633568768B。
- x86_64同源串行构建exit0，**132.90秒**，sourceStable/monitorSourcesStable、最终已证明残留空；启动9410822144/9402777600/9383428096B，最低5036445696B。但184128候选handle不可读、关联183840未证明，因此ownershipUncertain=true、complete=false。未操作这些未知实例；不推定其属于外树或已退出，不篡改收据，不原样重跑、不重编译未变Rust。

上述Native编译遇原Windows符号链接权限失败，由原android-build已定位正常复制校验后进入Gradle打包；不是跳过Rust失败。两ABI正常Vite/Cargo/Gradle、无第二缓存、原Debug APK经验签/hash保留后才移除精确生成输出，由正常Gradle从缺APK生成；没有手改ZIP。

## 两 ABI 当前产物绑定

权威 .runtime/android-identity-qa/m3-nav-app-binding-01a12ad9.json；artifactBinding PASS，allBuildMonitorsComplete=false。两构建各792生产/591测试声明输入，完全同源，含新RecoveredNavReceipts、RecoveryPanel、mobile_identity与broker_nav_comparison；声明不是完整执行依赖图。

| ABI | 当前APK SHA256 | 实际SO SHA256 | 监控 |
|---|---|---|---|
| ARM64 | 28ddbc21e0db370f29915a71de323901ca5073da01e99462bb4916c17810c4b4 | f797513ce032a7732bd7fef04853bf24cd3a00f22336fb0af686e8224fe0dd56 | PASS |
| x86_64 | 2753bb47a49cd7c251deb614d33df7b507526ccde5c23ea741fe62a3c09578bf | 145a0bae3e98eb96a96ca28fb3b3a46c01d1c34cf805dd2d80c27bcbfe515962 | PARTIAL |

实际APK路径仍在 apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/{arm64,x86_64}/debug。独立从APK stream哈希SO等于D缓存当前SO，两份真实compiler depfile各3个dist输入相同：index-7HHzG1jj.css / index-BgTIuu71.js / index.html。JS SHA6317288b864241e48db82a5f204762959d6b6317c7e1a416e00fea1b82859cf4。未独立解压/重构SO内压缩前台字节，不冒称实际Android GUI或完整动态依赖图。

APK唯一ZIP成员、原件范围最大gap两ABI均4096B，低于原1MiB门槛；正常packaging记录保持。aapt2实际manifest包com.nanzhufeng.zhitou.poc.debug、version0.1.0/1000、debuggable、各唯一正确ABI；Java/apksigner实际验签均Android Debug，cert SHA0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，与原QA身份一致。

首次只读binder误期待无.debug后缀而红灯；实际Gradle原applicationIdSuffix=.debug已核，严格修正期望，第二轮PASS；原失败日志保留，depfile已存在时只核相同SHA不覆盖。未重建App。此为foundation-probe Debug QA入口，不能称普通non-probe Release或正式签名用户交付。

## 证据与下一步

QA目录证据：m3-app-monitor-01a12ad9-{red,green}.log、m3-app-canonical-01a12ad9-green.log；m3-bound-nav-app-01a12ad9-{aarch64,x86-64}.json及对应.log；m3-app-01a12ad9-{aarch64,x86-64}-driver.log；m3-app-binding-01a12ad9.log与-second.log；两份*-nav-app-01a12ad9-native.d；m3-nav-app-binding-01a12ad9.json。旧db92cf/f72d01 APK本轮各保留于nav-app-01a12ad9-*-previous.apk，不覆盖旧收据；旧restore-bound complete=false保持。

1. ROOT接管x86监控unknown：先核不可读候选诊断与严格实例边界，不能用名称过滤/时间猜测/改complete补绿。当前产品源码及产物已绑定，不因监控/文档变动重复Rust编译。没有证据证明完整监控里程碑通过。
2. 新NAV普通Android App运行、正常手机/两屏/8owner/折叠连续性仍NOT RUN。本轮未为AVD重新采样资格；原预检11.73GiB只历史。仅ROOT后续正式授权及新即时commit>=13421772800B、预算门禁满足时，才安排独立设备阶段；本owner不启动AVD/ADB/connected测试。
3. 真实IBKR/完整Query、旧真实v1实物、旧可写升级同命令、全资产NAV/完整M3、服务端撤销、长期试用及正式发行签名仍独立未验。恢复NAV列表工程/UI9/9已成立，不能继续写“恢复发现列表未实现”或“当前无新原生绿灯”。

回滚快照 m3-app-01a12ad9-before 含旧wrapper/base/status。回滚只处理本轮工程增量和受控QA产物，不清数据库/凭据/WIP；旧监控有已确认归属风险，不能未经重核恢复执行。HEAD53fa319892676a462533cde44be0b2b1c0b68fde+dirty、codex/v00-foundation、LOCAL ONLY；稳定Git rollback UNKNOWN。

原ROOT/self实际model/permission及本次turn_context均sol/medium/never/fullaccess；原JS预算阶段OK、上下文39.84%。旧owner负Token错误原样保留，本轮不修计数或阈值。workflow HARD_ERRORS none，AGENTS长度软警告保留。无新任务、子代理、发布、设备、真实资料凭据、全局规则/记忆修改。收尾状态与最终计数见PROJECT_STATUS；本owner交ROOT后停止源码/构建/目标运行。

最终收口：1760WIP（原1757+新helper/test/交接3项），原JS OK/context42.21%/effective241695；ROOT/self模型与权限仍一致。两构建声明生产源与10份监控依赖收尾再核均无漂移，两旧APK保护哈希匹配；旧restore-bound仍complete=false/SHA518e2d0c3aabf2e8228d885ba87381bea78268e4fcb24bf2137e3eac352a8d1a。总收据m3-app-01a12ad9-closure.json明确AppMilestoneComplete=false，x86监控partial不被QA产物绑定覆盖。当前PROJECT_STATUS旧Gaps/Next/ObservedAt矛盾已修正。此后停止源码、构建与目标运行，等待ROOT接管。

最终总收据使用m3-app-01a12ad9-closure-final.json，保留初版。原监控closure只有oldPartialImmutable布尔断言而无SHA基线，初版简单字符串查找字段不能解释成真实哈希不匹配；final明确historicalHashBaselineAvailable=false、oldPartialWrittenThisStage=false及当前false/SHA，不编造本轮开始前哈希证据。原partial本轮未写，原布尔历史主张分层保留。
