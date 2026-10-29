# V00 Windows 通知激活代码与合同验证

日期：2026-09-02；最后续验：2026-09-11。对应 MC-10/12、ADR-014。本文记录 a9180d1 的代码/合同/构建阶段：COM 接收器、回执、身份升级入口和窗口回传。后续 [真实注册与启动](V00_NOTIFICATION_REGISTRATION_VALIDATION.md) 已完成；本轮实际发送及本应用历史回读完成，但系统点击、通知冷启动及点击聚焦仍待验证，V00 未通过。

## 2026-09-11：本地回执重开可见性与 Windows 提交/历史现场

本轮只补一个本地工程用户结果：Windows 已接受本应用工程通知并在本应用通知历史中保留后，若随后发生已校验的 COM 激活，主窗口下一次启动会从 `notification-receipts-v1` 读取最近一份有效 accepted receipt，并经既有 `read_notification_activation` → UI 状态展示。它不读取账户、账本、密钥、通知正文或其他应用历史；该目录不是金融恢复资料库，不能将此工程元数据当作跨设备恢复证据。

- **最小红灯：** 新增跨实例读取 accepted receipt 的合同，旧 `ReceiptStore` 缺少 `latest_accepted`，定向 `cargo test` 按 `E0599` 失败；没有修改既有 WIP。
- **最小实现：** `latest_accepted` 仅扫描本应用目录内命名为 `accepted-<32 位小写 hex>.json` 的常规文件，拒绝目录/文件符号链接、超限、损坏、字段不一致或零 PID/时间；以接收时间和请求 ID 稳定选择最近项。`setup` 在注册接收器前回填既有 `ActivationState`，前端沿用既有订阅后读快照，未新增常驻按钮。
- **合同：** `notification_` 定向 10/10 通过，覆盖旧的 COM 回调、临时 COM 类工厂、身份冲突/快捷方式保护、损坏回执拒绝，以及新增的跨实例读取、启动恢复最近回执和损坏 accepted record 不可静默跳过。既有 `identity_client.rs` 的 4 个编译警告未触碰。
- **构建：** `scripts/app.ps1 build` 通过；当前 `target/debug/nanfeng-zhitou.exe` SHA-256 为 `723fa4b2596e5f58f9c72b4be3a3b990e16c9eee2bd51acf15d4f6537c9a2f50`。仅有既有 OpenSSL PDB 与前端单包大于 500 KiB 警告。
- **真实 Windows UI → Native → 系统历史：** 全新 WebView2 profile、隔离 foundation root 下，从真实窗口展开“其他工程探针”并点击“发送验证通知”与“核对本次通知”；本次 ID `ba4abf26d07544ecb1333608b7f158a7` 两次均在固定 AUMID `com.nanzhufeng.zhitou.poc.notifications`、固定 Tag/Group 的本应用历史中出现，界面同时显示“本进程激活接收器已就绪”。结果、原生日志和截图在 `.runtime/validation/v00-notification-activation-20260911/`。
- **明确未通过项：** 此自动化环境没有可控的 Windows 通知横幅/通知中心点击表面，因而没有伪造 COM 回调、没有 accepted receipt、没有冷启动窗口聚焦或“用户已读”证据。通知提交/本应用历史不等于横幅展示、用户点击或冷启动恢复；系统点击可用时必须以实际通知点击、发送/接收 PID、窗口状态和同一 EXE 指纹另行续验。

## 2026-09-11：只读注册检查的稳定 CLI 捕获

`register-notification-probe.ps1 -InspectOnly` 原先用 PowerShell 子表达式直接捕获当前 GUI EXE 的 stdout；在本机自动化宿主中该管道会被提前关闭，导致 CLI 在输出身份 JSON 时以 `os error 232` 退出，脚本随即按安全设计停止且不注册任何内容。该问题不是 COM 身份或快捷方式本身失效。

- 脚本现改用 `System.Diagnostics.ProcessStartInfo` 的受控 stdout/stderr 重定向：等待子进程结束、检查非零退出或空 stdout 后才解析 JSON。它没有改变非 InspectOnly 的冲突拒绝、当前用户范围或快捷方式升级/备份规则。
- 当前只读结果为 AUMID、DisplayName、固定 CLSID、LocalServer32、`ServerExecutable` 和自有激活快捷方式均匹配；没有执行注册、提交或清理通知。`cargo test -p nanfeng-zhitou --lib notification_ --features foundation-probe --offline` 的通知协议/COM/快捷方式合同 **10/10** 通过；仅有既有 `identity_client.rs` 4 个 unused import/mut 警告。
- 计算机控制表面清单没有原生应用或通知中心，故无法安全自动点击真实系统横幅；未模拟 COM 回调，也没有新 accepted receipt、冷启动聚焦或用户已读结论。该项仍是 V00 未放行的唯一系统交互验证缺口。

## 2026-09-11：COM 本地服务器冷启动与参数拒绝

当前 Debug EXE 在不发送通知、不调用注册脚本的情况下，以 `--notification-activation-server` 启动。该入口只允许额外的 `-Embedding` 或 `/Embedding`，随后进入正常 Tauri 初始化和既有 COM 类工厂注册；它不是一条可伪造 activation callback 的测试后门。

- 实测隐藏启动的测试 PID `22880` 枚举到真实窗口标题 `南枫智投 · 工程验证`；验证后只停止该 PID，未留下测试进程。运行时 WebView2 profile 指向已有隔离验证目录。
- `--notification-activation-server --not-allowed` 在创建窗口前以退出码 `1` 拒绝，并输出“工程通知激活启动参数无效”。这证明任意尾随命令不会被该 COM 本地服务器解释。
- 当次 EXE SHA-256 为 `d93c27a8dc0eeb0f6651ebfb77886486e4b3f9c131d99c6d607db76cef93f32d`。既有 `notification_` 协议、COM 和回执重开合同 **10/10** 仍是回执幂等/启动恢复的合成证据。
- 此次只证明 COM 服务器分支能冷启动和安全拒绝参数；没有从 Windows 通知中心触发 callback，因此没有新的 accepted receipt、点击后的窗口聚焦或用户已读结论。

## 2026-09-11：连续冷启动的受控进程与回执零写入核验

在不发送通知、不运行身份注册/清理脚本、也不调用 callback 的条件下，以新的隔离 WebView2 profile 顺序启动同一当前 Debug EXE 两次 `--notification-activation-server`。两次均创建真实主窗口 `南枫智投 · 工程验证`：`legal-1` PID `3004`、`legal-2` PID `118600`；每次只由验证器停止该次精确 PID，并在 10 秒内确认退出。收尾 `nanfeng-zhitou` 进程清单为空。

同一轮的 `--notification-activation-server --not-allowed` 仍在创建窗口前以 exit `1` 和“工程通知激活启动参数无效。”拒绝。启动前后，本应用 `notification-receipts-v1` 常规文件清单和 SHA-256 均一致（`1 → 1`），因此这两次服务初始化没有签发、接受或改写工程回执。当前 EXE SHA-256 为 `d93c27a8dc0eeb0f6651ebfb77886486e4b3f9c131d99c6d607db76cef93f32d`，WebView2 仅写入 `.runtime/validation/v00-notification-coldstart-idempotence-20260911/`。

该核验只覆盖合法冷启动可重复、非法尾参拒绝和进程/回执边界；并不触发系统通知或 COM `Activate`，不能证明已注册状态、真实横幅点击、accepted receipt、启动后的窗口聚焦或用户已读。

## 当前行为与边界

旧实现只有 Toast 对象上的进程内 Activated，进程退出后无法继续接收。本增量沿用工程 AUMID `com.nanzhufeng.zhitou.poc.notifications`，新增本应用固定 COM 类 `{8F9360A8-76A8-4D77-944C-99381B77E3D0}`。正常工程窗口与 `--notification-activation-server` 启动均在独立 MTA 线程注册类工厂；App 退出时撤销注册并结束线程。COM 启动仅允许可选的 `-Embedding` 或 `/Embedding` 参数，不解释任意 URL、命令或输入字段。

通知 launch 仅携带固定前缀与 32 位小写十六进制请求 ID。发送前在本应用 `notification-receipts-v1` 保存该 ID 与发送进程；接收器校验 AUMID、参数长度/格式、无外部输入字段，以及对应的已生成请求记录。未知/损坏请求拒绝，不能转成其他动作。

首次接收按独占发布保存 ID、发送/接收 PID、UTC 毫秒时间与 Schema 1；重开可读取，重复/并发回调保留第一份回执，损坏文件不会被新成功值覆盖。原记录和通知历史不会因拒绝而删除。这里只有非敏感工程关联元数据，不包含账户、持仓、原始 CSV、密钥或通知正文，也不是正式业务数据库/投递队列；后续业务数据仍服从加密合同。

COM 回调只产生回执或错误快照，由 GUI 适配层发回既有工程窗口。成功时请求显示/还原/聚焦；失败也回传状态并保留之前的回执。前端先订阅再读取快照，避免页面尚未装载时漏掉早到事件；旧初始读取不会覆盖更新事件。窗口展示明确区分首次接收进程/时间、进程内回调与 COM 回执，不把回执单独当作人点击或横幅可见的证明。

## 身份注册与升级

`scripts/register-notification-probe.ps1 -InspectOnly` 仅检查本应用身份、固定 CLSID/LocalServer32 和一个自有快捷方式，不创建或修改它们。

正式执行该工程脚本时，仅在当前用户下准备本应用 LocalServer32 的带引号 EXE 命令与 ServerExecutable，不写 HKLM、登录自启或系统通知策略。所有已存在目标先检查，冲突拒绝。旧自有快捷方式必须同时匹配 EXE、空参数、说明和 AUMID；只给这种旧格式追加 ToastActivatorCLSID，新文件先验证，再以 ReplaceFileW 替换并保留旧文件的原字节备份。备份扩展名为 `lnk.previous-<随机ID>`，不会产生第二个快捷方式图标；重复准备不产生第二次升级。已有其他激活器不覆盖。

依据是 [Microsoft 通知激活接口](https://learn.microsoft.com/en-us/windows/win32/api/notificationactivationcallback/nn-notificationactivationcallback-inotificationactivationcallback) 与 [官方桌面示例](https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/DesktopToasts/CPP/DesktopToastsSample.cpp) 的快捷方式 CLSID、当前用户 COM 服务器及类工厂职责。代码自行实现，未复制上游产品或引入通用通知框架。真实安装器仍需负责正式包身份、安装/升级/卸载和遗留通知生命周期。

## 已执行的证据

| 验证 | 实际结果 |
|---|---|
| 首个红灯 | 请求重开合同真实执行 1 项，因尚缺请求持久记录失败；不是编译环境失败 |
| 请求回执 | 重建 Store 后可接收已生成请求；重复回调保留首次 PID/时间 |
| 输入/损坏拒绝 | 其他 AUMID、未知请求、路径/额外参数不创建回执；损坏既有回执保持原字节 |
| COM ABI | 通过真实 INotificationActivationCallback 接口调用接收/拒绝；成功和失败均传到 sink，拒绝后旧回执保留 |
| 临时类工厂 | 随机自有测试 CLSID 的 CoRegisterClassObject → CoCreateInstance → Activate → sink 通过；结束撤销，无永久注册或系统通知 |
| 快捷方式 | 合成旧格式升级保留原字节备份，重复不升级；其他激活器冲突拒绝且原文件不变 |
| 回归 | 全工作区 40 项通过，0 失败/忽略/过滤；最后的失败回传修改又运行 2 项 COM 定向合同通过 |
| 静态/构建 | Clippy -D warnings、fmt、TS、Vite、Windows EXE 构建通过；最后原生构建 18.15 秒 |
| 当前 EXE CLI | 只读身份检查成功；额外激活参数被拒绝，退出 1；无 App 残留进程 |

当前 `target/debug/nanfeng-zhitou.exe` SHA-256：`bbbcf1c33f2bdc4250edc45e3aa6b43405ba12f8ebf7a8908fbdd7e6c076bb76`。本次尚未打开其真实 GUI；不能沿用旧 EXE 的通知历史/文件现场证据作为新版 GUI 验收。

当前真实只读检查为：DisplayName 与基础快捷方式有效，`comServerReady=false`、`activationShortcutValid=false`。这证明本机仍是旧注册状态，新增冷启动链尚未安装/实测；不是 Windows 不支持该能力。没有执行实际注册、发送、清理或点击，也没有本轮系统通知审批拒绝记录。

编译定位记录：windows implement 宏要求直接引用锁定 `windows-core 0.61.2`，因此提升为显式可选依赖；包本已存在，没有新增包/版本。首次 COM 测试直接关联 GUI，导致测试 EXE 引入仅 v6 Common Controls 提供的 TaskDialogIndirect 并在测试开始前以 0xc0000139 退出；系统 DLL 导出核对定位后，将平台回执 sink 与 GUI 集成分开，原 COM 合同实际运行通过。没有忽略失败测试、修改系统 DLL 或系统策略。普通 MSVC 导入库提示仍被 Rust 作为 linker_messages 警告记录，不是失败。

依赖清单仍为 474 个 Rust 包和 27 个前端包，声明/清单均可读；完整分发许可与漏洞审计未在本轮完成。本轮未构建/运行 Android，既有 APK 指纹只维持原有证据范围。

## 本地证据与下一阶段

证据位于被忽略的 `.runtime`：`notification-receipt-red.log`、`notification-receipt-green.log`、`notification-activation-compile*.log`、`notification-activation-contracts.log`、`notification-activation-workspace-tests.log`、`notification-activation-final-checks.log`、`notification-activation-final-build.log`；只读状态为 `notification-activation-readiness.json`。当前资料库基线计 7 文件，包含原有 6 个数据/发布文件及 0 字节 `.lease`，不是新增一份数据。

下一阶段先使用当前 EXE 执行/复核本应用工程身份升级，再验证运行中点击与退出后点击：记录系统操作前是否有本应用进程、发送 ID、接收 PID/时间、窗口状态和新 EXE 指纹。只处理本应用通知；若自动审批拒绝某项系统动作，停在该动作，不改通道绕过。失败保留历史，不删除已保存样本或用户通知。

全局 context_gate 仍因缺少 codex_thread_token_audit.py 失败，未修改全局工具或将其标为通过。
