# D-02 本机真实身份链验收

2026-09-09；MC-09/12/13；ADR-056。范围为 Windows foundation-probe、Node 本机服务和独立 SQLCipher 用户样本库。身份来自实际 Better Auth 密码及会话验证，WindowsKeyStore 只解锁本地密钥。

## 已验证

| 层级 | 证据与结果 |
| --- | --- |
| 服务行为 | `node --test apps/identity-service/test/identity.test.mjs`：1 项综合公共协议测试通过、0 跳过；覆盖过期/并发邀请、公开注册拒绝、故障注入回滚、邮箱/用户名与错误密码、两个用户和两设备隔离、伪造 owner、撤销及服务重启、注销、持久限流、Origin、库密码恢复和旧会话失效。主任务另行独立运行同测试通过。 |
| SQLCipher 合同 | `identity_workspace_contract` 1 项通过：首次离线拒绝、认证绑定不匹配拒绝、切换清旧令牌、两个独立库、重开保留、注销/撤销拒绝离线、缺失密钥不覆盖旧缓存。测试会话仅为存储夹具，运行适配器仍真实请求服务。 |
| 原生真实窗口 | Tauri/WebView2 上 UI 激活 Alice/Bob，错误密码拒绝，Alice 登录保存注销，Bob 初始空库保存；陈旧 Alice 写请求在原生层拒绝且 Bob 数据保持，localStorage 为空。 |
| 真实进程生命周期 | 关闭本次身份服务及原生进程，重开窗口：Alice 离线禁用、明确选择 Bob 离线、读到其样本并保存；在线检查显示网络错误且关闭库，再明确离线可恢复。服务重启后验证真实会话成功；UI 撤销当前设备后库立即关闭，原生离线调用也拒绝。 |
| 最终二进制 | 最终 EXE 重启后仍拒绝已撤销离线授权；使用 Bob 邮箱/密码实际登录，先前离线样本保留，设备状态正确，注销后离线禁用。 |
| 工程 | TS/Vite、Rust 离线 Windows 构建、Clippy（无诊断）、fmt、diff 检查通过。MSVC 构建仅有创建导入库的 linker_messages 提示。Bible 53 文件 SHA-256 一致。 |
| 依赖 | Better Auth 1.7.3 精确固定、MIT 原文保留；官方 npm audit 当次 0 已知漏洞。依赖清单及完整性基线更新，check-integrity 通过；verify-release 仍拒绝发行，6 类既有许可/证据阻断保留。 |

真实窗口证据在忽略目录 `.runtime/validation/identity-chain`：`native-online.json`、`native-offline.json`、`native-revoke.json`、`native-final.json` 及两张脱敏截图。QA 不打印输入值或会话，样本邀请与密码仅保留受 Windows ACL 保护的专用测试目录，不进入 Git。最终可执行文件：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`；SHA-256：`25642868cc39f1e9a6864129f1569630fdf262de0d4c6a1dacb4e4664051f1bc`。

## 目录与边界

- 服务：仓库 `.runtime/identity-service-v1`；仅 loopback；库管理的服务端密码/会话数据库受 ACL 保护，并非 SQLCipher。
- 客户端：系统 appLocalDataDir 下 `identity-client-v1/sessions` 和 `identity-client-v1/private/{authority-user_id}`；SQLCipher/WindowsKeyStore。每个身份新库，无工程 owner 升格或旧库迁移。
- 旧 `isolated-ledger-v1`、旧 catalog、凭据和 Bible 保留。原工程账本仍在独立折叠入口，不称正式账户数据。

离线无法实时知道远端撤销；同一 Windows 用户下的恶意本机进程不是本轮已解决的威胁。恢复材料为本机隔离投递，不证明真实邮箱归属。Workers/D1、生产 HTTPS 域名、邮件交付、正式账户、Android/macOS、财务数据接入和正式发布均未验收，完整 V00/D-02 不据此总体放行。

全局 context_gate 已执行，但缺少 `C:/Users/Administrator/.codex/bin/codex_thread_token_audit.py`，因此未通过；未修改全局工具或假报结果。验收结束关闭本次拥有的服务/原生进程，保留隔离样本以供后续复核。
