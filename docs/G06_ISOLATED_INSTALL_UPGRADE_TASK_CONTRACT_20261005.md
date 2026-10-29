# G06 隔离本地安装升级：下一主要执行合同

2026-10-05；原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。当前串行执行者 `01a108c3-9b79-71b2-9b24-666db4efb4d8` 已完成 G03 源码/保留证据只读核对；未做 G06 新构建、安装或产品操作。这里是具体下一主能力的任务合同，不是安装升级已通过的收据。完整 G01–G24 持续；缺用户来源只跳对应真实来源层，不结束编码链等待数据。

## 当前缺口与责任

MC-00/09/10/12/13。Windows 交付模块拥有打包、安装登记、升级和卸载；Identity 拥有候选资料路径与认证；不改金融领域、凭据后端或正式资料。原 G06_LATEST_RELEASE_DELIVERY_RECEIPT_20261001.md 明确仅打包暂存 EXE 启动，没有实际安装升级。当前原生生成 NSIS 使用 `MANUFACTURER=nanzhufeng`、`PRODUCTNAME=南枫智投`、`BUNDLEID=com.nanzhufeng.zhitou.poc`，currentUser 会触及现存正式 HKCU 登记。`/NS` 只控制快捷方式，`/S /D=专用目录` 不隔离登记/卸载/关联。因此不能直接运行原安装器。

目标：沿既有真实 Tauri NSIS 工具，在唯一固定 D 盘缓存内只暂存普通 EXE 和交付资源，生成明确标为 QA 的独立身份安装包；先静态核生成的 NSIS 全部副作用，然后实际隔离安装 → 核文件/登记 → 显式 candidate-root 启动安装后普通 App → 同 QA 身份升级 → 再核文件/登记/候选资料 → 安装后普通窗口 → 精确卸载本次 QA 产品并 finally 核保护。必须有 actual installer、installed executable 和实际窗口收据；不再以暂存路径启动代替安装。

## 允许范围与硬门禁

- 单一串行编码者、真实 checkout 每 shell 显式 workdir；源码/脚本/测试/文档手工 apply_patch。禁 subagent/worktree/reset/clean/缓存复制/父目录 Git。
- 用独立 QA productName、publisher/manufacturer、identifier、卸载键、Start Menu 名称及安装目录。建议任务专属 ASCII 后缀 `01a108c3`，确切名称由实施者写入计划并验证不存在。不改正式 package/Release 收据、不重命名正式产品，不冒 QA 标识包等于正式安装器原样升级。
- 首先从本地 config.schema.json/生成 NSIS 核有效配置和登记范围。现有字段包含 productName/identifier/version、bundle.publisher、bundle.windows.webviewInstallMode、bundle.windows.nsis.installMode/startMenuFolder。WebView 安装模式使用本地已支持的 skip，禁止安装/升级系统 WebView 或联网下载组件。
- 生成脚本须明确验证独立 MANUFACTURER/PRODUCTNAME/BUNDLEID/UNINSTKEY/MANUPRODUCTKEY、协议关联、AppData 清理、shortcut 和 auto-run 范围。任何正式键、旧产品卸载命令、外部安装器或未限定删除目标进入执行路径时拒绝安装；不能只扫前三个 defines。
- `/S /NS` 且不加 `/R`；不得默认启动装入 EXE。安装后只能显式候选 root/port 启动，复用现有候选封印/资源门禁；没有普通候选数据路径确认前不启动。不得写正式 `%LOCALAPPDATA%/com.nanzhufeng.zhitou.poc` 数据。
- 执行前后快照正式登记/卸载项及快捷方式元数据和既有 330 文件正式资料元数据；不读正式金融库或凭据 blob。只可变更事先不存在的任务专属 QA 命名空间；cleanup 仅精确本次 QA 项，绝不能删除正式项。
- 新测试 install/package staging 在固定 `D:/CodexBuildCache/nanfeng-zhitou-target` 下，先空间核验，只有 EXE/资源交付树；不复制 target/deps/build/incremental。不自动回收旧正式安装包或未知暂存目录，现有保护的旧产物保持。
- 使用实际原 Release 收据/863 inputs 绑定源 EXE 和完整资源树；Tauri bundle 可能 patch 暂存 EXE，分别记录 source/staged/installed hashes，不假定永远等值。生产源码/产品测试改后重新 before 和原 app.ps1 Release，不能复用旧源码绑定。
- Node 单进程2048、各子进程同限；Rust 固定缓存/jobs1/stack8388608/testthreads1/数组args/LASTEXITCODE/finally。超时/内存告警停止，不循环重试。
- 安装器版本差可以用于 QA 升级机制，但若两版载荷同一源码，明确只是安装器机制升级，不能冒新业务版本、Schema 迁移或正式金融数据升级。候选 synthetic marker/initialization record 保留不能冒真实 encrypted finance 回读；新 Key P0 只阻其实际金融层。
- helper 窗口0，无可见 console/browser/editor；实际 App 标题/响应/11模块来宾橙色白卡按原合同。真实原生鼠键/DPI如未执行，不冒 DOM/CDP为系统输入或系统DPI。
- 成功/失败/异常均 finally 回收本次 App/helper/端口并检查保护。卸载/递归删除前核绝对路径在本次 QA 明确目录内；不停止他人进程，按实际 PID/path/parent验证。

## 接管现场

真实源 `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`。当前普通 Release EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，65808384bytes，SHA C9572D2AEF5754F4227679D3C4E1B5238A0F4F99D81801C80609E4D6FAD979CD；resources A8F7479F48F23E7FE05588FBF0E13A5FEB9BA2A5AB38ED6DAECCE0DD81799B84。2026-10-05客户端日期；host receipt 2026-10-04T21:09:17Z。C35178090496/D414050430976bytes 是本轮一次旧空间读值，启动大动作必须重核。

前任32新证据 `.runtime/g16-bounded-worker-evidence-01.json`；当前只读审计6新证据 `.runtime/g03-readonly-source-evidence-01.json`，verify模式已零差，863源码输入保持，接管1351 WIP，新增因果审计doc后1352。最新 `.runtime/g16-bounded-worker-protection-04.json` 三入口/25保护/330正式元数据/原路径保持。当前 index 仅追加 G03 因果审计路由，原bytes保持。历史单 log 事故仍 false/true，不改旧 manifest/log，不冒恢复。

## 放行与后续

最小充分证据为一次真正 QA 安装/升级/安装后窗口/卸载组合、所有正式范围前后保持、完整实际收据和精确分层说明。遇实际产品 red，在所属最小模块修复并重跑原公开链；无 red 不批改生产。完成本组合后继续完整24选择较大仍缺主能力，不以 QA 合同/局部 green/提示词结束。G23 V10按总控独立后置；所有环境永久禁止 connected*AndroidTest。原主线只读协调，任务消息不授权回信。
