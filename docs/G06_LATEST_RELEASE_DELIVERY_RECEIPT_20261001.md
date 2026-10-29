# G06 最新普通 Release 与本地交付入口收据

2026-10-01，MC-00/03/09/12/13；唯一编码聊天 `01a0f500-6bb2-78a1-97f2-da613de80eaf`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。SQLite只读重新核双方实际 `gpt-6.1-sol / medium`。开始时813项WIP全部保留；前轮808为其历史快照，没有reset/clean/worktree/代理。

达到：最新普通 Release 完整构建、隔离原生正常认证与重开、NSIS本地打包及其暂存程序启动、可直接双击的候选快捷方式。实际安装/升级、正式发布、整体G06及G01–G24未放行。

## 产物与保护策略

权威设计 [同缓存产物ADR](ADR_G06_RELEASE_ARTIFACT_PROTECTION_20261001.md)。唯一Cargo bin改为 `nanfeng-zhitou-app`，package名称不变；Windows资源与三个Native消费者统一 `runtime-resources/identity-service`、`runtime-resources/pdf-parser`。旧 `release/nanfeng-zhitou.exe` 与 `release/identity-service` 完全避开。固定 `D:/CodexBuildCache/nanfeng-zhitou-target` 和同一 release profile，未复制target/deps/build或源码。新EXE或新资源中的进程正在运行时，构建在前端暂存前拒绝；已有旧Release继续运行不再阻断新产物。

`scripts/app.ps1 -Mode release` 实际 optimized构建50.64秒、exit0。EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，57,255,424字节，SHA **4E85F30A6CF01E1B07141A18208ACBEB69CD3DE26C52E682735F98696D6620A7**。PE GUI subsystem2；实际 `release/.fingerprint/nanfeng-zhitou-80c999212f5fa2fd/bin-nanfeng-zhitou-app.json` features只有 default/windows-app。

构建收据 `.runtime/windows-release-build.json` schema2绑定全资源树SHA **76802C4C0C8AF2AF8C354DBE37EA19E18A150DE68B2BCD83AB329DFA818E46B4**。树指纹包含每个文件相对名/长度/SHA，拒绝根及子级reparse、空资源。打包核对完整身份/PDF资源树，拒绝缺收据、EXE错SHA、资源损坏或错版。脚本路径合同与身份/PDF错版/已构建资源损坏合同通过，日志为任务输出；未另重跑历史金融绿链。

## 最新普通原生与打包暂存程序

普通Release驱动1 passed / 0 skipped，19.2705071秒，总19.3533529秒；`.runtime/g06-latest-release-native.log` 和 `.runtime/g06-latest-release-native-receipt.json`。驱动明确绑定新Release路径及收据SHA，不沿用Debug/旧EXE。实际11标签全部相符；全部probe false，实际Git HEAD `53fa319892676a462533cde44be0b2b1c0b68fde` 与sourceState dirty分别注入，关于明确未提交改动不能仅凭提交重建。

正常候选参数→独立资料/端口/WebView→现成invite CLI合成邀请→GUI激活/登录→正常关窗服务停止→同根同身份重登→正常关闭通过。非法启动五类严格拒绝。默认330项资料size/mtime摘要仍 `5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96`；未查询正式数据库。

`scripts/package-windows.ps1` 正常NSIS打包成功，36,833,095字节；安装器 `D:/CodexBuildCache/nanfeng-zhitou-target/package-staging-20261001-091457-162676/release/bundle/nsis/南枫智投_0.1.0_x64-setup.exe` SHA **DAD0B4BEDF537BCD8F309280B42A246434D70657E8F3C0A0DDCD8F7A48A1EE92**。只复制EXE和交付资源；成功回收1个旧打包暂存目录，未回收运行版本或业务资料。

Tauri日志报告bundle类型patch；本轮实际暂存EXE SHA仍等于源4E85F30A，不能据此假设后续永远相同。当前实测另见 `.runtime/g06-release-delivery-inspection.json`；打包脚本后续收据同时记录源SHA与bundle后暂存SHA。

暂存EXE从包暂存路径启动，驱动校验安装器SHA、source/resources溯源、实际Node新路径、诊断资源present；正常认证/重开完整1/1零skip19.0361465秒，总19.1249196秒。`.runtime/g06-package-stage-native-receipt.json` 明确 scope `nsis-build-staged-executable-not-installed`。它不是从安装后文件或安装器解包运行的证据。

## 双击入口与首轮失败

`scripts/prepare-windows-candidate-shortcut.ps1` 在 `.runtime/g06-release-delivery/南枫智投-普通候选.lnk` 生成直接指向新EXE的快捷方式，自带独立root/data及14585端口，无PowerShell控制台中介，不新增常驻功能按钮。`start-windows-candidate.ps1`提供带收据校验的显式CLI入口。

最终 `.runtime/g06-shortcut-native-receipt.json`：ShellExecute真实lnk→PID89632新Release、Node149664/窗口句柄0/正确新资源路径→真实原生WebView的访客主壳与11标签、actual HEAD/dirty/probe false→运行构建提前拒绝→正常关窗/子服务停止通过。DOM计算样式为灰245背景、首页浅橙255/241/229与橙169/71/11。没有截图，不称完整视觉QA。

首轮驱动错误：只凭首个响应窗口句柄就结束等待，标题尚未就绪，任务输出真实报 `Shortcut did not open the new candidate GUI.`；后续观察候选161820实际标题响应正确，Node141936为其子，关闭后仍残留无主窗口进程。不能将该首轮称正常关闭已验。只读核其新EXE/候选参数后精确终止161820，Node随之退出；没有终止旧Release/17365。首轮失败日志文件实际0字节，错误依据是任务输出与进程观察，不冒称保存了完整日志。

驱动改为等待准确标题和实际WebView主壳/11标签后正常关闭通过。后续仅因JSON深度及Windows stdout中文码页损坏收据，修正Depth6和ASCII转义JSON再验证同一入口，未重建EXE或修改认证/金融行为；最终中文标签完整保真。

## 安装升级边界与下一步

NSIS生成脚本1,368,191字节，只定向读取defines及注册表/shortcut条款：currentUser安装会写 `HKCU/Software/nanzhufeng/南枫智投` 及同产品卸载键。前者本机实际已存在。`/NS`只控制shortcut，不取消产品登记；仅 `/S /D=<新目录>`不能证明安装隔离。没有覆盖该键、执行真实安装/升级、改正式快捷方式、安装WebView或外部发布。安全实际安装升级环境仍待，不能由当前暂存启动冒充通过。

旧Release PID129372/标题南枫智投/响应true、SHA4F78184B及Node2244/17365持续保持；其身份资源整树摘要 **8BEC7F58A63E977E3C553BBE26E5BB0A472D5DF79A45FB88945065FC06E650B4** 前后相同。旧release/pdf-parser原本不存在，仍未创建。原始baseline `.runtime/g06-release-protected-baseline.json`，最后检查未留新Release候选/测试服务残留。

动态文档快照 `.runtime/g06-release-before-doc-sync`。回滚只撤本ADR的bin/新资源映射及脚本增量，保留此前WIP和候选资料。Node子进程2048，Rust临时8388608并finally恢复；构建明确结束后串行GUI，无浏览器/编辑器/设备/真实数据凭据/外发。

此主能力限定闭环，下一真正P0为G01/G03正常身份到本人只读模型、会话失效/撤销/离线与恢复的主要旅程。先核当前源码/已绿收据与最小正常公开路径，不继续扩G06边角或重复G10特例。真实账户、生产身份/服务及授权原件样本缺失暂跳，G01–G24持续。
