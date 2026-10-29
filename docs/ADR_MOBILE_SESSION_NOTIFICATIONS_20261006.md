# Android 授权会话调度与通用系统通知

2026-10-06；MC-08/09/10/12/14/16/18。本增量实施中，当前手机主线交接独占动态验收状态。

## 原问题与增量边界

当前已安装 home-surface APK 中，本人正常系统 PIN、明确离线及资产 PIN 后，正常头像设置的调度读取显示“此动作尚未接通 Android 原生入口”。同一时点只读原生回核返回 `ANDROID_OPERATION_UNAVAILABLE`，正确身份及资产均已解锁。读取面板仍显示 Windows 通知说明。证据：`.runtime/android-identity-qa/automation-current-readonly.json`，App PID8064；正常按钮首轮已发读取，但 Node 等待表达式漏掉实际翻译文案超时，不能把该 timeout 自身算产品红灯。

本增量让原正常设置、原观察详情进入 Android 身份原生适配，贯通授权会话状态、明确授权、原本地调度及 Android 通用通知。授权只在身份与资产均可用的前台会话成立；离开应用、锁屏、锁定、退出或冷重开不自动恢复。此约束服从既有资产生命周期，不为后台放宽密钥或隐私边界。

**不替代完整 M4。** IBKR 持久化 6–10 日检查窗口、补历史、外部下载/归档、断网/休眠/限流、月度成功终止重试、Token失效停止，以及关闭应用后的受控后台执行仍须独立实现和验收。会话轮询与系统提交不等于后台准点、真实 Provider、主设备或正式交付。

## 唯一所有者与入口

| 概念 | 所有者 | 本增量职责 |
|---|---|---|
| 任务、冻结来源、预算、运行、通知事实 | 原 Core/Storage `watch_jobs` 与 Ledger | Android 仍经原 `watch_local_tick`；不新建金融、研究或 AI writer |
| 会话授权、单任务公平轮询与间隔 | `local_watch_session` | 从原 Windows 会话实现提取共享规则；不复制金融算法 |
| 身份与加密库 | 原 `mobile_identity`、IdentityCache、PrivateWorkspace | 核原 key/access/grant；不从客户端自报 owner 获取权力 |
| Android 调度及投递回执 | `mobile_automation` | 一个固定 5 秒原生 worker，忙时跳过；无 Provider/身份 HTTP 调用，不生成假非空任务 |
| 系统权限、通道、通用投递与点击 | `LocalNotificationController` | 捕获资产代次，实际执行前再核；系统仅收到随机不透明 ID 与固定通用文字 |
| 私人生命周期 | 原 `AssetAccessController`/NativeIdentitySession | 原暂停、锁屏、退出门禁保持；撤回本应用精确通知，旧代次命令不得借新授权复活 |
| 正常界面 | 原 Identity→Ledger→SessionSchedulerSettings/SessionNotificationControl | 按实际构建平台呈现；原低频设置，无新常驻导航 |

Windows 系统通知登记、注册探针与正确平台行为继续由原 Windows 适配负责。Android 不模拟开始菜单登记。Android POST_NOTIFICATIONS 与通道权限按 [官方权限说明](https://developer.android.com/develop/ui/compose/notifications/notification-permission) 和 [官方通知构建说明](https://developer.android.com/develop/ui/compose/notifications/create-notification) 核验。

## 权限与不确定性

- 读取不弹系统权限、不创建通知通道、不发送通知；明确开启且系统未授权时才请求权限。系统选择不代替 App 会话授权；完成后须重新验证身份及资产、再次本人开启。
- 明确开启说明包含一次有超时的通用入口验证提示，和业务投递分开；该提示不创建观察/金融/AI事实。普通系统提交不能证明用户看见；真实点击另有原生回调证据。
- 先登记尝试，再调用系统；未知 probe 保留原 ID，不可用另一个 ID 覆盖。须读取、明确停止并核实撤回后才可重新授权。未知业务投递不自动重发。
- 状态 DTO 缺权限/active/activated 或格式错误时保留未知/无法核对，历史不降成不存在。操作层失败保留原尝试回执；身份、资产代次与授权失败仍由原安全边界拒绝。
- 原会议、决定、复盘、卖后到期只读已有业务 cue/处理周期；已处理或不再到期的精确提示撤回。任务不重发已有公开唯一问题、决定或观察，也不将普通事实迁入私人域。

真实首包 OS 提交与 SystemUI 点击已出现；点击触发生命周期锁定后，同一身份正常资产 PIN 恢复的原回执为 null，暴露了只读点击证据被随授权销毁的断点。修复只保留当前进程、原身份绑定的非授权回执快照：暂停时原平台句柄清除、任务与通知授权全部停止、旧业务点击的导航资格永久取消；原身份可信恢复且 key 精确一致后才可读取原提示 ID/提交与点击事实。不同身份不接收快照，冷重开不恢复任何授权。系统最多保留128个已发行不透明 token 的通用回调事实；不含 owner/业务target/密钥。旧 token 可确认“收到回调”这一非授权事实，不能解锁、恢复调度或导航私人业务；所有实际平台命令仍核捕获的代次，不能被新 lease 救活。系统历史数组按实际范围严格验证，UI仅映射原身份自己的回执。

## 兼容、回滚与验收

无新业务 Schema 或迁移，无更换凭据存储，原 Windows DTO 向后兼容。回滚仅撤销本增量的适配/UI及共享提取，保留全部 WIP、原库和历史收据；当前运行 APK 在新包验收前仍以 home-surface 收据为准。

验收依次为原生公开入口合同、Windows相邻回归、平台编译、组件/类型检查、源码绑定 APK、专属 AVD 正常权限/授权/停止/再授权/锁定/冷重开、真实 OS 提交与点击。fake OS、组件 fixture、Android Rust check、Kotlin编译、实际隔离 App、真实设备和完整后台分层报告；任何一层不能由另一层替代。
