# V00 通知真实注册与启动验证

日期：2026-09-02。代码 a9180d1；当前 EXE SHA-256 `bbbcf1c33f2bdc4250edc45e3aa6b43405ba12f8ebf7a8908fbdd7e6c076bb76`。本应用真实身份升级、回读及窗口启动/退出已完成；发送被自动审批拒绝，系统点击与通知冷启动仍未验证。

## 已发生的操作

显式执行 `scripts/register-notification-probe.ps1` 成功。固定工程 AUMID `com.nanzhufeng.zhitou.poc.notifications` 保持不变，仅新增当前用户下本应用 CLSID `{8F9360A8-76A8-4D77-944C-99381B77E3D0}` 的 LocalServer32/ServerExecutable，并升级原自有快捷方式的 ToastActivatorCLSID。未写 HKLM、登录自启、通知策略或其他应用身份。

后续 `-InspectOnly` 回读：displayNameReady、shortcutValid、comServerReady、activationShortcutValid 全为 true。原快捷方式备份 `Nanfeng Zhitou Engineering.lnk.previous-ef25f59def4d4507a21cf91b7d21abc2` 为 1363 字节，与上轮保存的原件 SHA-256 一致。备份与新注册保留，供获准后继续验证；没有撤销到旧格式或删除用户资料。

通过 Computer Use 显式启动当前工程 EXE，取得唯一自有窗口“南枫智投 · 工程验证”，进程为 69144。读取该窗口可访问性状态，显示“本进程激活接收器已就绪”，证明本次启动完成了 COM 接收器就绪路径。页面中的固定冷启动准备说明不代表实时永久注册状态，永久状态以上述只读回读为准。

## 审批阻断的准确范围

随后请求独占保存本应用窗口证据并点击“发送验证通知”，自动审批在执行前拒绝。理由为缺少本线程用户对发送 Windows 通知的直接授权，不能使用代理转述代替。拒绝后未重试发送，未改用 CLI、COM 调用或其他通道模拟这次操作；已向本线程用户发出一次直接确认问题。

只读核对确认，该被拒绝调用的证据文件未创建，notification-receipts-v1 目录未创建，因此没有生成新的工程请求。只读取固定 AUMID 的历史、检查固定 Tag `v00-notification` / Group `v00-engineering`，当前不存在这条工程通知；没有读取通知正文、展开无关通知或输出其他应用的元数据。这不是对全部历史做前后逐项比较，也不能用来声称系统通知已投递或已点击。

关闭按钮的第一次自动化操作因缺少坐标几何信息失败；重新获取本应用窗口并激活后，使用 Alt+F4 正常退出。确认进程 69144 已不存在，再次刷新确认自有窗口为 0。承载 COM 接收器的进程已退出，没有尝试冷启动它来绕过发送审批，也没有终止其他进程。

## 完整性与证据

- 53 个原始 Bible 文件全部原哈希。
- 既有工程资料库 7 文件（包含原有 6 个数据/发布文件与零字节 .lease）全部原哈希；未升级 Schema、导入 CSV 或触及密钥。
- EXE 指纹不变；本轮没有代码改动、重新构建、Android/AVD 操作、ECB 请求或对外发布。
- 实际注册输出：`.runtime/evidence/notification-live-register.txt`；最终状态、原件备份与完整性：`notification-live-final-verification-v2.json`。原 JSON 保留；v2 仅把 PowerShell 枚举产生的文件计数数组规范为实际计数7。
- 自有历史检查只使用固定身份/Tag/Group，脚本保留在 `.runtime/notification-read-own-history.ps1`；窗口就绪/退出的原始观察在本轮受限 Computer Use 工具输出中，未把被拒绝的 JSON 写入当作已保存证据。

下一步通知分支等待直接授权被审批识别，再验证运行中点击及关闭后点击。当前“真实注册成功”和“发送/点击未执行”分别成立，不扩大为通知闭环通过。继续推进不依赖此动作的 V00 备份/恢复与旧代保留；ECB 和 arm64 实机分支保持原边界。

全局 context_gate 再次因缺少 codex_thread_token_audit.py 失败，未修改该全局工具，也未将检查记为通过。
