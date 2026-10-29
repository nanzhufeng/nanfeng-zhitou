# V00 Windows 通知验证

日期：2026-09-02。对应 MC-10/12、ADR-008/012。本文记录旧指纹的工程身份、原生提交、限定历史匹配及清理实测。后续 COM 激活/回执代码、合同及新 EXE 指纹见 [激活验证记录](V00_NOTIFICATION_ACTIVATION_VALIDATION.md)；真实身份升级、横幅/点击/冷启动和正式安装生命周期仍待验。V00 整体仍在进行中。

## 当前程序与验收

本文所验证的历史 Debug 程序 SHA-256：`32ba65d58a0c3abcb288b701b70367ad0db3732dd5ce756d0be1796344c7a497`。该构建的真实窗口已发送合成提醒并显示本次请求存在于本应用历史。窗口进程 72272 已关闭，最后工程提醒已限定清理。当前 target/debug 程序已在后续增量更新，不能混用现场证据。

| 实验 | 实际结果 | 证据（本地忽略目录） |
|---|---|---|
| 准备前身份核对 | 快捷方式不存在；未创建 | notification-identity-before.json |
| 准备前发送 | Setting 为 Enabled；请求 48d12b99ccab4db58bafb703417da543 在本应用历史中存在 | notification-history-before.json |
| 显式注册、读回及重复执行 | 快捷方式有效；首次 created=true，重复 false；前后哈希不变 | notification-identity-prepare.txt、notification-identity-after.json、notification-identity-repeat.txt |
| 注册后发送 | 请求 8d080879c3d14929accb1ca83612f652 在限定历史中存在，无同步/异步错误 | notification-history-after.json |
| 工程窗口发送与重新核对 | 请求 aee4bc4bec58414cb85a26dbcd0d2b2d 为 present | notification-history-ui.json |
| 限定清理后原窗口重新核对 | 同一请求为 absent；未沿用旧的成功状态 | notification-history-cleanup.json、notification-history-ui-after-cleanup.json |
| 最终构建窗口发送 | 请求 4931897be28f428c8d51a91aa0c9b3cc 在限定历史中存在；按钮间距和状态文本可读 | notification-history-final-launch.json、notification-history-final-ui.json/png、notification-history-contact.jpg |
| 结束清理及保存内容核验 | sampleRemoved=true；53 个原始文件与 6 个已保存资料库/发布记录文件哈希不变 | notification-history-final-cleanup.json、notification-increment-final-verification.json |

以上证据均位于 `.runtime/evidence/`，不进入 Git。中间 UI 构建指纹为 `b2781152d4453f80f2b2cc38bfcb8d8ba413172afc764608cbbf50e7b9b1184b`；其清理后重新核对证据与最终构建的发送证据分别归属，不能混用。当前 WinRT 历史证据只证明系统保存了指定请求，不证明横幅、通知中心视觉展示、用户已读或点击。

新增一项实际 COM 适配器测试，覆盖快捷方式创建、重复执行及目标冲突不覆盖。Windows 全工作区 28 项测试通过，0 失败/忽略/过滤；Clippy -D warnings、cargo fmt --check、TS/Vite 和最终 EXE 构建通过。日志为 `.runtime/logs/notification-identity-test.log`、`notification-history-regression.log`、`notification-history-clippy.log`、`notification-history-final-build.log`。本轮没有 Android 构建/运行，不能用这些结果证明新版 APK 已验。

## 身份、查询和清理边界

固定 AppUserModelId 为 `com.nanzhufeng.zhitou.poc.notifications`。脚本仅准备当前用户 `HKCU/Software/Classes/AppUserModelId/` 下该身份的 DisplayName“南枫智投 · 工程验证”，及当前用户开始菜单 Programs 中的 `Nanfeng Zhitou Engineering.lnk`。快捷方式包含同一 AppUserModelId，指向当前工程 EXE，参数为空；已有目标/身份/说明不一致时拒绝覆盖，新建经临时文件校验后不覆盖发布。

每次请求带随机 ID，使用固定 Tag `v00-notification` 和 Group `v00-engineering`。历史读取仅使用 GetHistoryWithId 的本应用身份，再匹配 Tag/Group/请求 ID，不输出历史正文或其他应用元数据。GUI 的“核对本次通知”重新读取实际历史；失败回调与提交状态分开，未知/超时不表示成功。[Microsoft 历史接口](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotificationhistory.gethistory?view=winrt-28000)

清理命令只移除本应用这一 Tag/Group，并再次验证不存在，不清空全部历史。工程注册项与快捷方式保留供后续验证；没有改系统通知策略、权限、勿扰或自启。未访问无关通知/桌面标题，没有读取账户文件。撤回时先核对工程身份归属，再按明确范围处理；当前不移除身份或数据。

## 历史失败与不能推断的原因

早期构建 `71934e18724b099dac63f1882c0f0196f477b43a3274c8be680346eba3c9437c` 的 Setting 返回 80070490，创建 notifier 成功但尚未调用 Show。随后只对该记录缺失保留“设置未知”，由正常 Show 执行系统策略；已知禁用仍不发送，其他设置/提交错误仍报告。旧窗口证据为 notification-host-failure.txt、notification-stage-failure.txt、notification-submission.txt。

本轮创建快捷方式前，Setting 已为 Enabled，且历史匹配成功。因此不能把旧 80070490 或缺少展示证据归因为快捷方式缺失；仅确认工程身份准备此前不完整。没有通过改系统权限来验证该假设。[Microsoft 设置接口](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.setting?view=winrt-26100)

早期扩大到全部桌面窗口标题的操作被自动审批拒绝，原因是可能暴露无关私人元数据，未绕过。最后截图的非排他保存也曾因潜在覆盖既有证据被拒绝；核对目标不存在后改为独占新建，成功保存，未覆盖旧记录。

## 采用依据与剩余门禁

继续复用锁定 Microsoft windows 0.61.3（MIT OR Apache-2.0），仅扩展 COM 属性存储等特性；无新包。Tauri 通知插件 2.4.0 的桌面发送忽略底层异步 show 错误，因此工程探针保留直接 WinRT 路径，未改上游。[发行版源码](https://docs.rs/crate/tauri-plugin-notification/2.4.0/source/src/desktop.rs)

Microsoft 桌面通知文档要求开始菜单快捷方式携带匹配的 AppUserModelId；官方示例也区分运行中回调与 COM 激活。这里只实现运行中 Activated 回调代码，未触发实测，也未注册冷启动 COM 激活器。[桌面说明](https://learn.microsoft.com/en-us/windows/win32/shell/quickstart-sending-desktop-toast)、[官方示例](https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/DesktopToasts/CPP/DesktopToastsSample.cpp)

剩余验收：获准环境中的横幅/通知中心视觉展示、已知禁用路径、实际点击返回、冷启动激活，以及正式安装/卸载身份生命周期。工程注册脚本不是安装器，Windows 证据不延伸为 Android 通知可用。原数据、密钥、Schema 均未改动；全局 context_gate 仍因缺少 codex_thread_token_audit.py 失败，不能报告为通过。
