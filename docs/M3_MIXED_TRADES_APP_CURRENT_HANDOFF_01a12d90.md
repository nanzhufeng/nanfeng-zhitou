# 当前混合交易两 ABI QA App：ARM64通过，x86监控PARTIAL

2026-10-12；ROOT01a08ba0只读协调，唯一writer01a12d90。项目总范围与摘要归[PROJECT_STATUS](PROJECT_STATUS.md)，原交易Runtime/cold/UI归[M3混合交易交接](M3_MIXED_TRADES_CURRENT_HANDOFF_01a12b5f.md)。开始1778项WIP保留，HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY。未改生产代码或测试合同，未重跑Core/Native/UI，不启动AVD/ADB/安装/connected或真实资料。

## 当前结果

仅新增本地小wrapper/binder，复用原m3-bound-qa-build.py、原android-build.ps1与canonical实例监控。正常Vite/Cargo/校验SO复制回退/Gradle，App仍nanfeng-zhitou-app；没有重编无关综合Native bin，没有改profile/features/权限/阈值。固定D缓存/offline/jobs1/子栈8MiB/Node每子2048；原三采样6.5GiB开始、3.5GiB停止、600秒保持。开始C66.28GiB/D260.76GiB；两ABI串行各一次，无构建重试。

| ABI | 本轮层级 | APK SHA256 | SO SHA256 |
|---|---|---|---|
| ARM64 | PASS：exit0/165.17秒，monitor complete=true | d250b1a14c5a0b5733f793590fba1d0b3cfdae8acdb2d57106c6f739847e64c4 | d27d98fd3056c949f55504ced1df1a81f65a07f9c0a4caecc42a697c900b5aee |
| x86_64 | PARTIAL：exit0/178.35秒，monitor complete=false | c66aa98c6c88a0ffec161ada5b7c029e8532bd14a3c1dc08227e8fb5d4aa48b0 | 6230c8126ac026c39268854575ba485987d16077e7699e1b5d9f1162c822a4aa |

APK分别563637900B、571908742B；实际manifest均com.nanzhufeng.zhitou.poc.debug/debuggable，ABI分别arm64-v8a/x86_64。两包apksigner实际验签均原Android Debug证书0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3；不是正式发行签名或用户交付。原旧QA包ac677/50f55在各tag-previous.apk保留，旧failed/partial/Raw/material不改。

## 绑定与阻断

权威小产物绑定：`.runtime/android-identity-qa/m3-mixed-trade-app-binding-01a12d90.json`。APK内对应SO逐流hash精确；两ABI实际CompilerDepfile均3个dist输入且hash完全一致；ZIP各条local范围非重叠、最大未引用间隙4096B；声明801生产/593测试输入前后及两ABI同源、监控依赖稳定。source inventory与depfile都不等于完整deps图；未独立解压重构SO内前端字节。

新窄Native 23输入/7监控依赖、final-binding、EXE2a6e0200…与DTO4adfcaa5…在每ABI前后完全绑定且稳定。没有借旧持仓v2包证明交易；协议仍source-v3/partial-trades-v2，原Native真实cold及前台14/14仅其原工程证据。

x86原收据 `m3-bound-mixed-trade-app-01a12d90-x86-64.json` 保持complete=false/ownershipUncertain=true，excluded PID172396、creationTicks134362400117464398、reason=unproved-child-or-orphan；win32Failures=[]、cleanupErrors=[]、ownResidualPids=[]。这是已证归属残留空，不能推定排除实例的归属/状态，未对其追加控制。最低可用提交量ARM8580694016B、x867878914048B；没有资源停止。不能用命令exit0或独立字节绑定补成monitor complete，整体两ABI App里程碑仍PARTIAL。

只读binder复用原证书/manifest/SO/depfile/ZIP断言；允许字节审计独立记录PARTIAL，没有回写原build complete。首轮binder因相对/绝对元数据路径混比红灯；改为同一绝对qa根后只读审计通过，原red与fixed日志都保留，无APK重建或重签。

## 门禁与后续

权限已分别同层核验：SQLite双方gpt-6.1-sol/medium/never/disabled及d127…一致；ROOT实际turn01a12d85与本turn01a12d94均gpt-6.1-sol/medium/never/danger-full-access。上一preflight跨层误判已纠正，未改权限或fullguard。原JS最终阶段门禁OK/context37.60%/effective178432，官方父证明真UTC刷新、继承计数与阈值不改。workflow前后HARD_ERRORS none；AGENTS长度软警告保留，未改全局。最终1779项WIP（1778原有加本交接1项）；两原build收据hash回读与binder记录精确一致，ARM原complete=true/x86原complete=false均未改。

本阶段停止源码/测试/构建，官方terminal交ROOT再派。下一先由ROOT独立分析此x86实例归属缺口；本writer不反复APK刷绿、不启动手机资格采样。若ROOT后续独立派发设备阶段，仍需其当前完整build.complete与即时12.5GiB资格，不用本PARTIAL替代。手机/两屏/8owner/折叠/真实Query/发行签名/完整M3/MASTER仍未放行，总范围保持Active。

回滚仅撤本轮两份.runtime小适配与该动态文档增量；PROJECT_STATUS改前快照在`.runtime/android-identity-qa/m3-mixed-trade-app-01a12d90-project-status-before.md`。保留1778原WIP、原包、两次构建及所有失败证据；不清缓存/凭据/资料或修改SQLite/全局规则/记忆。
