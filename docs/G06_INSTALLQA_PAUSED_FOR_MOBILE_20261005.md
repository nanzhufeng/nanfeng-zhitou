# G06 隔离安装 QA 静态暂停现场

2026-10-05，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`，串行执行者 `01a10933-8120-7d23-93f5-62fa572b117a`。原主线转达南烛枫最新决定：接下来以手机端开发为主，先读取三份新方案并全部纳入主控。立即暂停 G06 安装、升级、构建和产品操作，不创建后继。本文仅保存暂停事实，不替代即将整合的新主控方向，也不授权继续 Windows 主线。

## 已完成的范围

接管 ready=true 后真实环境模型门禁 exit0/targetVerified=true；原主线与本任务 actual 均 gpt-6.1-sol/medium。G03 前任 6 新证据零差、当前普通 Release 的 863 源码输入零差；25 保护文件、330 正式金融文件元数据与接管全部 WIP 原路径保持。原三个大入口和当前能力索引未改字节。历史单 log 事故保持 false/true，未改旧 manifest/log，未声称恢复。

沿当前普通 Release 收据生成两版独立 QA NSIS 包：`D:/CodexBuildCache/nanfeng-zhitou-target/g06-installqa-01a10933/v1/release/bundle/nsis/NanfengZhitou-QA-01a10933_0.1.1_x64-setup.exe`（38256181 bytes）及对应 v2 `NanfengZhitou-QA-01a10933_0.1.2_x64-setup.exe`（38277100 bytes）。没有编译新生产代码，仅复制当前普通 EXE 与交付资源；没有复制 target/deps/build/incremental，没有回收旧正式包或未知缓存。普通 Release/package 收据未覆盖，当前源和两份暂存 EXE SHA 均为 C9572D2AEF5754F4227679D3C4E1B5238A0F4F99D81801C80609E4D6FAD979CD，资源指纹仍 A8F7479F48F23E7FE05588FBF0E13A5FEB9BA2A5AB38ED6DAECCE0DD81799B84。Tauri 实际报告 patch bundle 信息，但本次暂存最终哈希恰与源相等；不能预设其他打包永远相等。

QA product `NanfengZhitou-QA-01a10933`、publisher `Nanzhufeng-QA-01a10933`、identifier `com.nanzhufeng.zhitou.installqa01a10933`、main binary `nanfeng-zhitou-installqa-01a10933.exe` 全独立。旧 utils 按文件名匹配/结束进程，此 QA 文件名避免匹配正式 `nanfeng-zhitou-app.exe`。起始 QA 目录/登记/数据/快捷方式命名空间不存在；安装前仍须重新核验全部目标。

两版实际生成 NSIS 分别保存完整副作用清单：各 3538 条匹配命令，24 条登记变更、3487 条 Delete/RMDir、两个独立 QA 文件名的进程检查。登记范围为 QA 的 UNINSTKEY/MANUPRODUCTKEY/MANUKEY 和 HKCU Run 的 QA 产品值；资源删除限定安装目录，快捷方式限定 QA 名称，AppData 删除限定 QA bundle。文件关联与 deep-link 区块为空。配置 `webviewInstallMode=skip` 在实际模板映射为 `INSTALLWEBVIEW2MODE=""`，不是字面 `skip`：download/embed/offline 三个编译分支均不成立，控制流直接 Goto webview2_done，外部安装器标签不可达；MINIMUMWEBVIEW2VERSION 空令 updater 分支不编译。运行 App 的静默路径要求 `/R`，拟用 `/S /NS /D=<精确QA目录>`，不传 `/R`。最初 audit 误将模板定义期望成字面 skip 而失败，核对实际分支后修正审计；没有产品红灯或生产修复。

## 未执行与暂停点

没有实际安装、升级、卸载或启动 QA/普通 App；没有测试金融登录、系统凭据 API 探针、读取 credential blob、改正式数据、WebView 安装/升级、外部发布或 Android 设备操作。暂停时 QA installed 目录、QA manufacturer 登记和 QA candidate 根均不存在，没有本任务 QA App 进程。两版打包 shell 已正常结束，无正在执行的本任务产品操作，无需卸载或进程回收。

`.runtime/g06-installqa-run.ps1` 与 `.runtime/g06-installqa-window.mjs` 是未执行的验收脚本草案：拟执行真正安装→安装后普通窗口/11模块来宾壳→同 payload QA 版本机制升级→同候选封印重开→精确卸载/finally 保护。PowerShell 语法解析无错误，但脚本尚无行为验收，不宣称执行门禁完整或安装可用。恢复旧工作前须继续静态审核剩余边界，包括失败 finally、实际卸载残留、所有 QA 空间前后确认与普通窗口数据路径；按新主控决定重新选择任务，不直接运行草案。

QA 包只证明包生成，安装器不同 QA 版本携带相同业务源码，不能证明正式原样安装器升级、业务版本变化、Schema 迁移或加密金融数据恢复。G06 安装/升级/安装后窗口/卸载仍未验收；完整 G01–G24 未完成。G03 新 Key 错误8未恢复，生产 panic/普通已登录金融 IPC 等原缺层保持；缺用户来源仅影响对应来源层，当前暂停缘于用户改方向。

## 保留入口

- `.runtime/g06-installqa-before-01.json`：接管源码、前任证据、原入口、WIP、正式元数据绑定。
- `.runtime/g06-installqa-package-v1.json` / `v2.json` 与同名日志：真实源/暂存/安装包哈希和路径。
- `.runtime/g06-installqa-nsis-audit-v1.json` / `v2.json`：模板/依赖指纹、完整副作用命令清单。
- `.runtime/g06-installqa-protection-paused-01.json`：863源码/原入口/25保护/330正式/原WIP保持。
- `.runtime/g06-installqa-paused-01.json` 与 `.runtime/g06-installqa-paused-evidence-01.json`：暂停状态与本轮文件指纹。

不改三大入口或当前能力索引，避免与原主线整合手机端方案的静态文档工作冲突。新方向主控整合完成前不创建后继、不继续 Windows 产品操作，永久禁止 connected*AndroidTest。
