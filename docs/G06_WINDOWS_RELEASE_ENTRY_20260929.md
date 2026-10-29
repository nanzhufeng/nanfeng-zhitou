# G06 普通 Windows Release 入口收据（2026-09-29）

对应 MC-00/10/12/13。前半记录入口修复时的限定证据；文末记录同日新版普通原生启动与本地打包续验。

## 原始故障与原因

- 本轮交接记录的实际复现：从项目根执行 `scripts/cargo.ps1 build --release -p nanfeng-zhitou` 生成的 EXE 启动后请求 `127.0.0.1:1420`，显示 `ERR_CONNECTION_REFUSED`；从 `apps/desktop-mobile` 用 Tauri CLI 的 `build --no-bundle --no-sign` 则正确嵌入前端。本轮没有重复启动坏 EXE。
- 配置事实：`tauri.conf.json` 的 `devUrl` 指向本机开发服务；`tauri.windows.conf.json` 的 `beforeBuildCommand` 负责身份服务 staging、TypeScript 与 Vite 构建，资源映射指向身份服务包。直接 Cargo build 不执行这条 Tauri 前置链。

## 本轮变更

- `scripts/app.ps1 -Mode release` 是普通 Windows Release 入口：从桌面项目目录调用本地 Tauri CLI，目标固定为 `.runtime/build-cache.json` 的 D 盘缓存；外部 `CARGO_TARGET_DIR` 不符即拒绝，目标盘不足 10 GiB 即拒绝。
- 构建前按精确 EXE 路径检查运行中进程，路径不可判定时保守停止；构建后核对 EXE、身份服务 `node.exe` 与 `server.mjs`、staging 标记以及 PE GUI Subsystem=2，成功才写 `.runtime/windows-release-build.json`（路径、SHA-256、字节数、修改时间和缓存位置）。`-PlanOnly` 只读输出预期命令和路径。
- `scripts/cargo.ps1 build` 拒绝 App、整个工作区或未指定包的构建，提示使用官方入口；明确指定纯库包仍可用固定缓存构建。

## 验证与限制

- `pwsh -NoProfile -File scripts/test-app-release.ps1`：先红灯 `MOCK_CARGO_INVOKED`，改后通过；覆盖误用拒绝、纯库例外、Tauri cwd/命令、固定缓存、身份/前端前置配置及第二缓存拒绝。该测试用模拟 Cargo，不运行真实构建。
- `scripts/app.ps1 -Mode release -PlanOnly` 指向 `D:\CodexBuildCache\nanfeng-zhitou-target\release\nanfeng-zhitou.exe`，工作目录为 `apps/desktop-mobile`。实跑入口的占用门禁先于 Tauri 调用拒绝 PID 150188；拒绝前后 EXE SHA-256 均为 `C4E8696B738BBCB588BA772525AA3A8CE126D09C47EB3016D4AF02A08D52E20B`。
- 旧运行产物只读核对：PID 150188、标题“南枫智投”、响应；PE Subsystem=2；固定 D 盘目标下有 `release/identity-service/node.exe` 和 `src/server.mjs`，项目 staging 标记存在。这不证明本轮源码已经进入 EXE。
- 源码静态核对：Windows 主程序声明 GUI 子系统，身份服务子进程使用 `CREATE_NO_WINDOW`；本轮没有新版原生窗口来验证无黑窗。
- 为保留运行中的普通 GUI，本轮没有重新链接或启动新版 Release，也没有生成新的构建收据。隔离原生启动、实际 staging 执行、签名安装和真实业务仍待后续验证；旧 WebView2 探针启动曾被策略阻断，本轮没有绕过。所有 WIP 保留。

## 后续 G06 打包来源闭环（2026-09-29）

- 原脚本从项目根 `target/release/nanfeng-zhitou.exe` 取包，与普通 Release 的固定 D 盘缓存分离；旧文件存在，不能凭脚本成功把它当作新源码产物。
- 现 `scripts/package-windows.ps1` 只读取固定缓存下的 EXE，要求 `.runtime/windows-release-build.json` 的种类、路径、缓存与当前 EXE SHA-256 精确一致；`CARGO_TARGET_DIR` 指向其他缓存时拒绝。打包配置仍从同一桌面项目运行 Tauri，另核身份暂存与已构建身份资源的 Node、服务入口和清单哈希，避免主要资源错版。
- 打包暂存位于固定 D 盘缓存，`-PlanOnly` 不建目录。实际打包成功且只找到一个 NSIS Setup EXE 后，才写 `.runtime/windows-package-build.json`（来源 EXE 指纹、安装包路径、大小和 SHA-256），再回收旧的 D 盘打包暂存；旧 C 盘历史暂存未触碰。安装包仅为本地未签名产物。
- `scripts/test-package-windows.ps1` 用隔离夹具先在原脚本上得到缺少项目根 EXE 的红灯，再通过计划路径、无副作用、错版身份资源、错哈希及缺收据门禁；本次也复跑普通 Release 入口合同。在该脚本修复阶段，真实 checkout 尚无新 Release 收据，`-PlanOnly` 按预期拒绝；当时没有执行 Tauri bundle、安装或原生启动，旧 PID 150188 哈希保持 `C4E8696B738BBCB588BA772525AA3A8CE126D09C47EB3016D4AF02A08D52E20B`。后续续验结果如下。
- 本次仅改开发者构建流程；设置“功能审阅”明确工程工具保持折叠，不新增用户侧常驻打包按钮。G06 及 G01–G24 未放行。

## 新版普通原生启动与本地包续验（2026-09-29）

- 协同验收先确认旧普通窗口为访客首页、无未保存输入，再精确关闭旧 PID 150188。`scripts/app.ps1 -Mode release` 成功经 Tauri Windows 前置命令完成身份服务 staging、TypeScript/Vite 和固定 D 盘 Release；`.runtime/windows-release-build.json` 的路径、52,344,832 字节、修改 UTC 时间及 SHA-256 与磁盘一致，哈希为 `BBE13D8D930BF7B9B01A874DB3CAB4872159C9F843AE882904E1722D29F120AC`。
- Windows Computer Use 真实启动并最大化新版 EXE：当前 PID 148016、窗口“南枫智投”、响应；访客首页 11 导航与“未读取”可见，未见 `127.0.0.1` 错误页或黑窗。本轮独立复核 PID 的实际路径、窗口标题、响应及 EXE 哈希与收据一致。
- `scripts/package-windows.ps1 -PlanOnly` 成功指向同一收据 EXE 与固定 D 盘暂存；实际 Tauri NSIS bundle 成功，输出 `D:\CodexBuildCache\nanfeng-zhitou-target\package-staging-20260929-043944-97056\release\bundle\nsis\南枫智投_0.1.0_x64-setup.exe`，35,116,014 字节、SHA-256 `17EE1C740A5A2E8880DE1BC7A8EB72881AC19B80F4F3FC8FB349B4550B814C16`。`.runtime/windows-package-build.json` 与安装包实物一致，记录来源 EXE 哈希；暂存 EXE 也与普通 Release 相同。旧 C 盘暂存未清理，固定 D 盘当前仅一个打包暂存，运行中的 PID 148016 哈希未改变。
- 证据到普通 EXE 原生访客启动与本地未签名包生成；没有安装、卸载或升级本次包，也未逐文件检验包内全部身份资源。正式签名发布、真实身份、真实资料和长期运行仍待验。G06 与 G01–G24 整体未放行。
