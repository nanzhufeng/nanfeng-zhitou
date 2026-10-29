# G15 设置来源确认状态：缺回包保留未知

状态：2026-09-29 限定合成前台与 Windows `foundation-probe`；对应 MC-00/02/05/08/10/12/13。G15 与 G01–G24 整体均未放行。

## 用户闭环与变更

本人在“设置 → 数据源与账户”核对一份已归档来源的确认状态。若 IPC 回包缺少 `file_receipt` 字段，页面现在显示“确认状态读取失败；可重试”，不把它写成“仅归档、尚无确认回执”；本人可在原行重试。只有明确的 `file_receipt: null` 才显示仅归档，精确同文件回执才显示已确认及条数。此处只读，不修改归档、账本或基金状态；功能审阅沿原低频来源入口同步说明，不增加常驻按键。

## 本轮证据

- 公开前台交互新用例先红 **0/1**：缺字段回包被显示为“仅归档 · 尚无确认回执”。加上字段存在性门禁后，新用例与相邻目录刷新、现金历史重试 **3/3**；完整 `InvestmentWorkspace.interaction.mjs` **96/96**。Node 子进程上限 2048 MiB。
- TypeScript `--noEmit`、Vite 生产前端与固定 `D:/CodexBuildCache/nanfeng-zhitou-target` 的 Windows debug `foundation-probe` 构建通过。最终探针 EXE SHA-256 `98197BA4B920173AFEE390C48DCA889533735980B21A7ED90581837F81232420`。
- 隔离 WebView2 合成身份沿正常路径确认来源、从设置核对精确回执、关窗重登再次核对并打开同一来源，最终专项 **1/1**，见 `.runtime/g15-source-receipt-native-final.log`。该原生链证明正常回执兼容，**缺字段故障只在前台公开交互 seam 注入**，没有声称原生故障注入通过。
- 本轮未碰真实账户、券商文件、外部连接、正式发布或用户正在查看的普通 Release；普通 Release 磁盘 EXE SHA-256 仍为 `D203284F4AC50D2DD5555E307233E9C29A0113530A3258CFFE515E988853AD6A`，本轮源码未进入普通 GUI。

## 2026-09-30 原生故障链补验

上一任务已完成但未回填：缺字段仅在 `foundation-probe` IPC 序列化边界触发，需专用环境开关、绝对隔离资料根、该根一次性标记以及真实存在的文件确认回执；不修改持久事实。旧探针红 0/1。最终 `.runtime/g15-missing-receipt-native-final.log` **1/1**：同一合成来源缺字段→未知可重试→本人重试读到真实确认→正常关窗重登→精确打开。相邻 `.runtime/g15-missing-receipt-native-adjacent.log` **1/1**。原生测试重登后先等待已登录设置目录挂载，避免读取尚未挂载元素。

该轮探针构建见 `.runtime/g15-missing-receipt-probe-build.log`，本次核对所得该轮 debug EXE SHA-256 `CA248D3C5D02E70BC94F85FCE023A52764DDDEC832A22F439C3C6C7BAC81858D`（后续构建会更新同一缓存文件）。2026-09-30 普通配置 `scripts/cargo.ps1 check -p nanfeng-zhitou` exit 0，见 `.runtime/g15-missing-receipt-production-check.log`，仅既有探针条件编译导致的 unused_mut 警告。普通 Release 未覆盖，磁盘 SHA-256 仍 `D203284F4AC50D2DD5555E307233E9C29A0113530A3258CFFE515E988853AD6A`；当前进程清单无同名 GUI，历史 PID 不作为本次运行证明。以上补验取代“缺字段只有前台故障注入”的旧状态，仍不放行整项 G15。

## 待验证

真实来源覆盖、其他数据源和 AI 配置保存/生效/脱敏、实际外部能力、正式身份与发布均待后续各自验收。回滚点为 `SourceSettingsPanel` 的字段存在性门禁及对应前台测试、功能审阅文案；不涉及持久化迁移。
