# G06 普通候选运行上下文：实现与原生收据

2026-10-01，MC-00/03/09/12/13，实际 checkout `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 与执行聊天 `01a0f4e5-14f5-76e1-b91c-93a942a3f3af` 经 SQLite 只读核验，均为 `gpt-6.1-sol / medium`。HEAD `53fa319892676a462533cde44be0b2b1c0b68fde`，分支 `codex/v00-foundation`，808 项原 WIP 保留；计数统一使用 `--untracked-files=all`，普通目录合并口径的744不是丢失改动。

已达到：普通非 probe Debug 的隔离启动、正常本地邀请 CLI、GUI 激活/登录与同根关窗重登。G06 最新 Release、安装/升级和正式发布未验；G01–G24 未整体放行。

## 唯一所有者与范围

Native `candidate_runtime` 在 Tauri 窗口、host 和 scheduler 之前解析一次显式 `--candidate-root <绝对目录> --candidate-port <独立端口>`。候选根父目录必须已经存在，首次根必须不存在；已有根只能复用通过 schema/profile/root/port 与 Windows 用户 DPAPI 封印核验的候选资料。候选与工程 probe 互斥，17365 禁用，不把 APPDATA/LOCALAPPDATA 覆盖当隔离。

同一根贯通 identity-client-v1（sessions/private）、identity-finance-v1（及既有恢复/备份派生路径）、identity-service-v1、diagnostics-v1、webview 和低频工程账本 isolated-ledger-v1。身份客户端 resolver、服务 host、诊断与工程账本消费同一 owner；金融、身份认证和限流算法未改。无常驻新按键，设置功能审阅同步候选去留和入口说明。

启动严格拒绝正式路径父子重叠、已有非候选目录、错误归属封印、端口占用和重复拥有者。祖先目录核实非 reparse 并持有无 DELETE sharing 的目录句柄；同根 owner.lock 独占。归属核验完成才打开已有锁，不在未知根创建锁文件。DPAPI 为 Windows 用户绑定完整性保护，不能宣称应用独占签发或抵御同 SID 恶意进程；同用户恶意持续修改资料不属于本收据安全证明。

候选 Node 配置在 mkdir/ACL/数据库之前校验；候选先 bind，再 preparePrivateRoot/createIdentityService。Native 启动仅接受自己的 Child 实际持有唯一 loopback listener，并核对 health 的非敏感 instance 与 PID；失败不复用其它服务、不退回正式端口。正常模式 health 保持原协议。host 只停止自己 Child，stdin 结束和精确 Child 终止保留原机制；120 POST/60 秒认证限流未改。

候选禁用自动窗口创建；setup 验证服务归属后由 `WebviewWindowBuilder::from_config(...).data_directory(root/webview)` 创建窗口，标题为“南枫智投 · 普通候选”。实际 WebView2 进程参数已核验，未设置 WEBVIEW2_USER_DATA_FOLDER。

## 定向合同与构建

- Native candidate_launch_contract：1 passed / 0 ignored，最终合同编译49.39秒、执行0.05秒；覆盖默认解析、相对/缺失/重复参数、正式端口、未知目录、伪造 seal、占用端口、重叠路径、重复 owner、同根重开/不同端口拒绝，以及 Windows 实际监听 PID。普通忽略 probe-root 相邻合同1/1通过。
- Node launch-context：2 passed / 0 skipped；默认17365保真、非法候选零 fallback/零目录创建，真实子进程 lost-bind race 在库创建前退出。Node 的简易 marker fixture 是 Native 已验证上下文后的委托配置合同，不声称 Node 独立验证 DPAPI。
- 构建溯源前台红绿：新增 About dirty 输入合同先因缺少提示失败；About/DiagnosticPreview 最终13/13，LocalDiagnostics 2/2。Native 真实 rev-parse HEAD 与 sourceState clean/dirty/unknown 分别注入；含未提交改动明确提示不能仅凭该提交重建本构建，未手填 SHA、未提交/清理 WIP。
- 第一次普通构建46.48秒、exit0，EXE SHA C130E25B8C7C2C4FE1456D3B41DA5B4413ED537FB809E7E1F887562F05259ED6。其普通 GUI 1/1、16.9801939秒证明候选链，gitCommit 仍 unavailable，不归给修正后的构建。
- 构建溯源修正后第二次普通构建21.16秒、exit0。仅因新的溯源改动重建；两次均 `scripts/app.ps1 -Mode build`，不带 FoundationProbe，固定 D 缓存和既有 tmp，无第二 profile/target。Rust stack8388608、Node2048临时设置并 finally 恢复，GUI 均在明确构建结束后串行执行。

最终 EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，SHA **8C08708E5B310ECF4A8F9B5187BE8B0B379DD91E6AE3A2951B116937C72B34FA**。当前 `debug/.fingerprint/nanfeng-zhitou-80c999212f5fa2fd/bin-nanfeng-zhitou.json` features 仅 default/windows-app；运行 build_capabilities 全部 probe 项 false、identity/ledger true、gitCommit 实际 HEAD、sourceState dirty。

## 最终普通原生验收

`.runtime/g06-ordinary-candidate-native-final.log`：1 passed / 0 skipped，**18.359815秒**，总18.4453479秒；结构化收据 `.runtime/g06-ordinary-candidate-native-receipt.json`。

本次受控运行资料 `.runtime/g06-candidate-native-az3tog/data`，identity端口14483，CDP验收端口14484。CDP仅控制真实原生 WebView，不启动额外浏览器，不使用 probe bridge、SQL 或内部身份预置。

实际采集并逐项核对11标签：`首页、投资终端、基金中心、组合、市场观察台、公司研究、估值、机会观察、投资日志与会议、提醒中心、设置`，没有硬填数量代替标签证据。真实EXE的相对根、正式端口、已有未知根、正式目录重叠、重复拥有者均退出2；未知根保持空目录、正式重叠路径未创建。

两轮窗口标题/响应和 Node 窗口句柄0、端口实际拥有 PID 均通过；第一轮 Node 父进程是候选EXE。实际 WebView2 browser 子进程 `--user-data-dir` 指候选根/webview。sessions、private、finance 与 diagnostic实际目录均在同根，诊断公开自检返回路径精确一致。

既有随包 invite.mjs 仅指向候选 identity-service-v1，生成本地合成一次性邀请；正常界面激活后返回登录，登录得到合成身份。正常 CloseMainWindow，候选 Child 服务停止；同根重开，经正常登录核 user_id/username/email 精确同一身份。第二轮实例标识更新、专属端口归属仍正确，正常关窗再次停止服务。邀请码、密码、令牌和资料正文未进入收据。

默认真实资料只核330项文件大小/mtime的汇总 SHA，不查询数据库内容。前后摘要均 `5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96`。受保护 Release PID129372，标题“南枫智投”、Responding true、SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA，17365仍PID2244；前后完全一致。无普通Debug残留。

驱动早期失败分别是旧 powershell.exe 模块路径、WebView初始化就绪等待，以及把脏源码的未嵌入错误期望为HEAD。未以这些驱动失败修改认证/金融算法；溯源另按主线明确要求实现真实HEAD+dirty提示。失败候选资料保留用于证据，不当第二编译树，也未做未知目录删除。

## 未验证与下一步

最新普通 Release 的固定输出被受保护运行EXE占用，现有脚本在构建前拒绝覆盖；本轮未关闭旧Release、未另建Cargo缓存/profile、未把Debug称安装升级证明。现有 package-windows 仅打已有Release，不编译当前源码，不能用旧包偷换最新交付。

下一真正主能力是 G06 最新 Release 候选/打包和可交付启动入口，需要先形成既有固定缓存内、保留运行保护且可核验的产物策略；不能重复本已绿登录/重开或G10边角。junction/reparse启动检查已实现，但未独立动态造junction；同SID恶意篡改、正式用户资料升级/异机恢复/长期使用不在此次证明范围。G10旧60C051FE probe收据继续独立，基金边界和其它G01–G24余项不由本收据放行。

文档更新前快照 `.runtime/g06-ordinary-candidate-before-doc-sync`；源码回滚只移除本轮候选适配及溯源增量，保留此前WIP和候选资料，不做reset/clean。

最终收口：收据 SHA 与当前 EXE 相同、实际 fingerprint default/windows-app、六项运行目录均存在、三个动态文档真正首段已对齐。workflow audit HARD_ERRORS none（既有全局 AGENTS 软体积预警不在此轮改规则）。context_gate 61.74% WARN，阶段变化，本聊天停止新增源码/测试/构建，只收口交接；未创建重复任务或代理。
