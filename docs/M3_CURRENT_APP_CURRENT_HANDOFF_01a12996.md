# M0–M3 当前 ARM／手机 App 集成构建交接

2026-10-11；ROOT01a08ba0移交唯一writer01a12996，完整MASTER MC00–18、11模块、G01–24、M0–M5及MC17保持，完整M3前不跳M4。前SO事实见M3_SO_CURRENT_HANDOFF_01a1296a.md；摘要见PROJECT_STATUS。

## 当前结果

当前生产源码已沿原App入口串行生成ARM与x86手机QA APK，包含当前利息/现金流/持仓/NAV/FS/RS/SD/SO代码及前端。不是Windows源码共享合同EXE，不是复用旧Market APK；仅构建及产物绑定层通过，普通手机GUI/实际IPC链、折叠、原8owner连续性仍未验。

实际入口scripts/android-build.ps1，aarch64及x86_64、Debug APK、foundation-probe、Offline；固定D:/CodexBuildCache/nanfeng-zhitou-target、jobs1、Node每子2048。Java保持原2GB Gradle配置，无扩堆/分页或安全配置改变。原Native成功后的符号链接限制均走原脚本限定复制回退，readelf/库SHA核对后Gradle成功；不是忽略编译失败。

## 证据

均位于.runtime/android-identity-qa：

| 架构 | 原App构建收据 | 时间 | APK SHA前缀 | Native SHA前缀 |
|---|---|---|---|---|
| ARM64 | m3-bound-current-app-01a12996-aarch64.json | 341.73秒 | 7227acab917b | e84040703664 |
| x86_64 | m3-bound-current-app-01a12996-x86-64.json | 160.54秒 | e80ede87a087 | bde5fb9160a5 |

ARM562121812字节、x86569931326字节。两轮exit0/complete/sourceStable/apkNativeExact=true；生产及测试输入集合一致。实际Vite/Cargo已执行；APK内各ABI库与实际产物全SHA精确相等。完整hash与源码列表在原收据，不把根目录清单当执行依赖完整图。

APK无独立JS/CSS资源条目：原wrapper的空apkAssetHashes不能作为前端证明。m3-current-app-binding-01a12996.json另核实际编译depfile包含dist/index.html、index-7HHzG1jj.css、index-DLNbQH8C.js，各文件全SHA绑定，两架构一致；depfile轻量副本分别aarch64-current-app-01a12996-native.d、x86-64-current-app-01a12996-native.d。这证明实际编译前端输入，不冒称已独立抽取库内压缩字节或实际GUI展示。

两轮apksigner verify实际通过，CN=Android Debug，QA signer均0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，与各自原包一致；仅允许既有隔离AVD保数据QA覆盖。没有正式发行身份验签/用户交付/新密钥/主设备操作。

## 资源、红灯与边界

复用m3-bound-qa-build.py门禁6.5GiB开始/3.5GiB停止/600秒。ARM最低提交余量7072305152字节，自有树私有峰值2.69GiB；x86最低8473616384字节，峰值3.03GiB。两轮*-memory.json保存GlobalMemoryStatusEx/全局commit及本人子树采样，未控制外树。

x86首次只在inventory预检被含下划线的收据tag拒绝，未开始该轮编译。改为x86-64后才构建；失败日志current-app-01a12996-x86_64-driver.log与修改前小脚本保留。ARM绿轮生成脚本SHA对应m3-current-app-build-01a12996-before-tag-fix.py；新命名修复不改变App生产输入，未重跑ARM。

AVD预检m3-current-app-avd-preflight-01a12996.json：12,384,407,552字节，低于严格12.5GiB（13,421,772,800）；随后绑定时仅10.39GiB。AVD未启动/安装/解锁，未读8owner业务或WebView；不能称连续性已验。没有因AVD不足放弃独立构建，也没有降门槛、杀外树或改系统。

14:37最终重测可用提交10,776,653,824字节（10.04GiB），仍不足。按ROOT要求核两轮监控全部180个PID与当前CIM创建时间/父PID：数字PID候选1，但159224当前codex.exe不匹配原build-script-build.exe，身份不符拒绝认领；全局Java0、可证明独占残留0。退出PID无当前创建/父关系可读，不能补造证明；未认领或停止任何进程。m3-current-app-residual-01a12996.json保留元信息。仅手机运行层待资源，完整MASTER仍Active，ROOT可推进独立主要结果；不无限等或重跑构建。

## 下一安全业务

ROOT安排串行后续：先回核当前源码/三项dist/Native/APK/signature收据；输入不变复用产物，不重建或重跑旧core理由/Native绿矩阵。重新采样满足12.5GiB后，才按ANDROID_QA_RUNTIME_POLICY启动原NanfengZhitou_Fold_API35/emulator-5580、原D盘userdata-qemu.img、4GB/576heap/no-snapshot/no-wipe。

先旧包正常入口采集原8owner金融/普通资料/身份偏好/AI/待决broker与WebView基线，再单次同QA signer覆盖、firstInstall不变；正常身份和资产解锁、月档来源及上述各业务链、失败/结果未知、外412/内842与草稿保持、冷读及全8owner回核另立实际GUI证据。不能以happy-dom、旧Market或当前编译替代。真实IBKRProvider/正式签名缺材料只跳对应层。多后继/跨币/零碎股、全账户持仓/NAV及恢复负例等完整M3余项不删。

当前HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY、codex/v00-foundation；1731原WIP全保，收口1732项（加本交接）。ROOT/self guard模型/权限一致，实际业务turn01a1299b-598f-7410-875f-1016b2d645c7 sol/medium；原JS/forkAdapter收口OK47.00%、有效249386，父终态证明已官方刷新，非审批。workflow前后HARD_ERRORS none，既有长度软警告保留。机器收据m3-current-app-01a12996-closure.json。停止业务、idle交ROOT，不自建任务。回滚仅撤本次本地驱动与状态文档增量；保留原WIP、旧包、当前收据，不reset/clean/stash/清数据/发布。
