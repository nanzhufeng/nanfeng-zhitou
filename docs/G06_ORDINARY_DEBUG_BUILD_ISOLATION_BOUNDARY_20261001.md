# G06 最新普通非probe Debug构建与运行隔离边界

2026-10-01，聊天01a0f4c8-763f-7653-967b-d46e621a4aee，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac；双方SQLite实际gpt-6.1-sol/medium。实际checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou、HEAD53fa319/codex/v00-foundation，全部WIP保留。

G10同一基金组正常合并冻结重登已完成限定闭环，见G10_FUND_MERGED_COMPONENT_CONTRIBUTION_REOPEN_RECEIPT_20261001.md；不继续该绿链。原差距审计第164–183行G06为P0，G10为P1。本阶段转回最新源码正常Windows交付，MC-00/12/13；不改产品需求、不发布、不覆盖或关闭受保护Release。

## 已完成：普通构建

通过现有`scripts/app.ps1 -Mode build`，明确不传FoundationProbe；同固定D:/CodexBuildCache/nanfeng-zhitou-target与nanfeng-zhitou-tmp，先核空间/无Debug运行，临时Rust8388608、Node2048、环境finally恢复。脚本beforeBuild正常完成身份/PDF资源staging、TS/Vite，然后Rust。`.runtime/g06-ordinary-debug-current-build.log`明确Finished/Built application、exit0，Rust26.97秒；已有编译警告保留，未自动cargo fix。

普通Debug `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，66955264字节，SHA6C51A3F6FED0277C3D4451E2F5EF67BC7E9AED53073CAA9DA38A57704905BD72，PE GUI subsystem2。当前Cargo fingerprint `debug/.fingerprint/nanfeng-zhitou-80c999212f5fa2fd/bin-nanfeng-zhitou.json`实际features只有default、windows-app，declared_features包括foundation-probe但未启用。

当前Debug已替换为普通非probe产物，未启动。G10原生绿链运行的是此前完整probe60C051FE，不能将它归给新6C51A3F6，后续金融probe验收必须按脚本明确重建并重新回核指纹。

## 已确认的运行隔离限制

1. `identity_workspace_root.rs`普通编译configured_probe_root返回None且忽略传入probeRoot；`identity_client.rs`service_base固定127.0.0.1:17365，端口覆盖只在probe开关及隔离根存在时启用。
2. 正常client默认`app.path().app_local_data_dir()/identity-client-v1`；host同一Tauri数据目录/identity-service-v1。实际Tauri2.11.5/src/path/desktop.rs:256使用`dirs::data_local_dir()/config.identifier`；dirs6.0.0/src/win.rs:11路由KnownFolder；dirs-sys0.5.0/src/lib.rs:153调用SHGetKnownFolderPath，未从APPDATA/LOCALAPPDATA环境取该目录。配置identifier为com.nanzhufeng.zhitou.poc，Windows当前LocalApplicationData为C:/Users/Administrator/AppData/Local。只核路径解析，未读取真实身份/财务库内容。
3. 当前17365监听PID2244，父PID129372，EXE为受保护release/identity-service/node.exe。普通candidate会探测并复用固定端口现有服务；改变两个AppData环境变量不足以证明隔离，不能使用旧native-window-service测试的假设作安全证明。
4. `scripts/app.ps1 -Mode release -PlanOnly`输出固定release/nanfeng-zhitou.exe；真正release分支先检查当前运行同路径并拒绝，未尝试执行构建或触发写入。脚本无独立candidate参数；package-windows.ps1只从已有Release收据复制成品/资源并打包，不构建最新源码。
5. 开始菜单“南枫智投本机提醒 Debug.lnk”目标为固定debug/nanfeng-zhitou.exe、无参数、工作目录debug。本轮只读快捷方式，不执行；当前它指向新普通Debug，不能当新Release/安装升级证据。
6. 不能仅从Runtime::execute的Request::Boot空分支推定访客启动只读。`Identity.tsx`挂载自动请求boot；`identity_client.rs:3791–3811`在执行请求前首次初始化Runtime，无条件create_dir_all默认base、finance_root、private并IdentityCache::open(sessions)。`identity_workspace.rs:72–79`会open或create ManagedVault并调用database.migrate；存在或缺失默认库两种情况都没有只读启动合同。即使host复用已有service且stop仅管理自己的Child，客户端初始化仍有写入可能。因此不启动访客候选碰真实默认目录，也不以拦截IPC或关闭identity能力伪造正常验收。

## 未完成与下一安全动作

新普通Debug的真实窗口/版本/身份启动、无黑窗运行、最新普通Release、安装与升级均未验，G06未放行。GUI subsystem2是静态产物证据，不能冒称实际启动无黑窗。G10/G01–G24也未整体放行。

普通构建收据`.runtime/g06-ordinary-debug-current-receipt.json`包含EXE/日志SHA、features、build exit0与launched=false。该结论只限定安全验收入口，不把目前设计的启动缓存初始化自行认定为已获授权更改的产品缺陷。

下一主目标仍为G06交付：先确定项目支持且不读取默认真实库、不复用受保护服务的普通候选运行条件。可审阅候选方案需同时覆盖资料目录、服务端口、资源路径及现有缓存复用；不能只加一个probe变量、绕开真实身份门禁、临时改用户系统目录、建立第二整套cache/profile或擅自结束受保护Release。没有支持路径时，明确运行边界阻断，并按当前源码与现有收据选择实际P0产品缺口；原20260919审计中的历史缺陷须重新核当前代码后才能实施，不能重复已完成G01/G02/G03/G04/G05/G07绿链。

结束受保护Release129372标题南枫智投、响应，SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA及子服务保留，无Debug进程。本阶段无源码修改、浏览器/编辑器/黑窗/设备或外部发布；普通构建复用原缓存，没有复制整套构建树。
