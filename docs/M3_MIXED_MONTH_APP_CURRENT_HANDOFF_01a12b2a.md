# 当前混合月档：两ABI App构建与产物绑定

2026-10-11 22:19 +08:00；ROOT01a08ba0只读，唯一writer01a12b2a按新派发完成一个必要App里程碑。业务源码/旧hash/UI绿链不重演，来源语义仍归M3_MIXED_MONTH_CURRENT_HANDOFF_01a12b2a.md与版本ADR；项目摘要归PROJECT_STATUS。开始1768WIP保留，HEAD53fa319892676a462533cde44be0b2b1c0b68fde + DIRTY。

## 本轮结果与包

复用原m3-current-app-build-01a12996.py/m3-bound-qa-build.py与canonical实例监控，只以新小wrapper指向audited-native当前绿收据，不改原门禁。两ABI各串行一次，走原scripts/android-build.ps1、正常Vite/Cargo及校验SO复制回退/Gradle入口；没有为Win32 87刷构建。固定D缓存/offline/jobs1、Node子2048/栈8MiB、原6.5GiB三采样/3.5停止/600秒不变；C60.09GiB/D259.78GiB开始空间通过，无第二缓存。

| ABI | 构建 | APK / SO SHA256 |
|---|---|---|
| ARM64 | exit0/complete=true，131.39秒 | APK ac67706a595ccf7cbf39456bf9f3d8597d700f3559d463e509b6594ecfede046；SO d1bd017a0dea7464b0d2f0b15d75dccb780417603a94e0afcde3aebc693481f1 |
| x86_64 | exit0/complete=true，122.37秒 | APK 50f55c92f189b43864468458a16422b61738c2a3da63ad3148542b7226a85547；SO 8cc4202fe4869ba369f10f2cf6611d7f990b86f10b013ab0d1d040b658ff5819 |

实际APK为apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/arm64/debug/app-arm64-debug.apk（563766916B）及x86_64/debug/app-x86_64-debug.apk（571649414B）。两次原监控instance-bound/无unknown/残留空，10份实际监控依赖稳定；ARM开始commit9.67/9.67/9.61GiB、最低6.91；x86开始10.49/10.52/10.52、最低7.60，未触停止线。这些仅为构建资源证据，不是AVD资格。

## 独立绑定证据

- 原binder的新路径适配m3-mixed-app-bind-01a12b2a.py；结果.runtime/android-identity-qa/m3-mixed-app-binding-01a12b2a.json。两build收据为m3-bound-mixed-app-01a12b2a-aarch64.json及-x86-64.json，同名.log；前后声明生产795/测试592稳定，两ABI生产完全相同、当前仍0diff。声明源不等于完整执行依赖图。
- 实际APK内lib按ABI流式读SHA精确等于固定D新SO；实际CompilerDepfile各保存一份、绑定JS/CSS/index.html三份dist输入且两ABI完全相同。未独立解压重构SO内压缩前台字节；ZIP assets没有前台不代表缺失。
- apksigner实际验签同原Android Debug QA身份0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3。aapt2实际com.nanzhufeng.zhitou.poc.debug、0.1.0/1000、debuggable，ABI分别arm64-v8a/x86_64；ZIP名称唯一/局部头范围不重叠，最大未引用间隔4096B。不是发行签名、普通non-probe Release或用户交付。
- 原ARM28ddbc21…及x862753bb47…包按同tag-previous.apk保留，原hash精确；旧源码/失败与PARTIAL收据未改，不能借本轮complete追认旧87/旧候选来源。

绑定器首轮新小脚本输出路径仍指旧收据，保护断言在写入前拒绝；只改新路径后独立绑定通过，未重编APK、未覆盖旧收据，失败见本任务输出。Tauri原symlink权限提示经既有校验复制回退完成正常Gradle打包，未改OS权限/安全配置。部分wrapper日志原码页乱码保留，不影响原UTF-8 Native日志及实际工具核验。

## 收口与ROOT下一步

PROJECT_STATUS快照m3-mixed-app-01a12b2a-project-status-before.md。本回合actual turn_context与fullguard均ROOT/self sol/medium/never/全权限一致，完整fingerprint d12700b52885ce0aa254aa4a6878ffde0ed64de8349a4afbabb3bb2f7e865906；原JS起始OK53.41%，ABI间OK56.86%，绑定后OK58.31%。计数/阈值/安全/继承账不改，原父证明官方状态+真UTC刷新。

没有AVD资格采样、AVD/ADB/安装/connected测试、主设备、8owner/私密material或真实凭据读写、外发、全局修改；没有重跑金融Native/ARM或x86旧绿链。当前QA包已包含混合月档source-v2/position-review-v3源码，但正常手机/两屏/8owner/折叠、真实Query/发行身份与完整M3仍未放行。下一仅ROOT独立派发，按原build.complete和即时12.5GiB门禁安排手机阶段；不拿本轮构建commit采样当资格。writer此后停止源码/测试/构建和目标运行，官方terminal交ROOT，不自fork/消息/另开任务。

最终原JS **OK59.88% / effective432957**；workflow HARD_ERRORS none，AGENTS长度软警告保留。WIP收口1769（1768原有加本App交接1），收口证明m3-mixed-app-closure-01a12b2a.json再次核当前APK/795声明生产输入/dist输入/前包精确，App绑定收据SHA1695dd747d413715c59e2893ac417a82184d81148a1d6a0d3aa0ac70e3619192；不扩下一设备scope。
