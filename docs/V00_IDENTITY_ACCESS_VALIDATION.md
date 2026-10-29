# V00 本地身份访问边界验证

日期：2026-09-03。对应 MC-03、MC-09、MC-12、D-02 与 ADR-022。状态：本地合成契约完成；首次真实联网认证、邀请、邮件、第三方登录、Cloudflare、正式账户和发布仍未实施。

最终验证：全工作区 `cargo test --offline --workspace --all-targets --features foundation-probe,platform-credential-tests` 共 105 项通过；Clippy（`-D warnings`）、Rust fmt、`pnpm check` 与离线 Tauri 构建通过。构建程序为 `target/debug/nanfeng-zhitou.exe`，SHA-256 `0d10d072680bb189b90ba3c0123999f8b46ed213047abcf532c229f0aefc7c00`，仅构建、未启动 GUI。

## 已实现的最小边界

- `core::auth` 将金融领域 `owner` 与认证主体 `principal` 分开。owner 仅是数据命名空间，不能自行取得会话或权限。
- `AuthenticationAdapter` 只定义未来提供方的输入/输出边界。`UnconfiguredAdapter` 明确拒绝认证；工程没有密码、OAuth、邮箱、访问令牌、恢复码或网络实现。测试中的 synthetic adapter 仅接受合成票据，不能作为产品登录方案。
- 已验证会话只存在 `LocalSessionBook` 的内存中；其中的 reference 是非秘密审计关联 ID，真实会话令牌必须由未来平台/提供方边界拥有，不能序列化进 SQLCipher、日志或前端。
- `storage::identity_access` 追加独立 SQLCipher schema：不可变主体、owner 绑定、active→revoked 状态历史和不含凭据的绑定/认证/登出/撤销审计。旧账本 owner 可以保持未绑定且可读，不会被自动标为已认证。
- `read_authenticated` 与 `append_authenticated` 每次以当前内存会话和数据库目录确认 owner 绑定及撤销状态。登出后受保护入口拒绝，既有不可变账本历史不删除；撤销后新会话和既有会话均拒绝。

## 证据

1. core 合同先验证缺少 `auth` 模块的编译红灯，随后两个行为测试通过：未配置适配器/伪造 owner 被拒绝；登出和撤销无法再取得授权。
2. storage 合同先验证缺少 `identity_access` 模块的编译红灯，随后覆盖绑定唯一性、直接 SQL 的 UPDATE/REPLACE 拒绝、认证读写、登出保留历史、撤销和审计指纹。
3. 审计会读取完整 principal 状态历史；即使攻击者保留表面合法的 revoked 最新行、删除 active 初始行，身份审计与全库现金审计也会拒绝。
4. 独立 Windows 进程使用随机测试 KeyId：事务内撤销后 `exit 91` 完整回滚；提交后 `exit 92`，新进程读到 revoked 与变化后的审计指纹。测试凭据按随机 ID 清理。
5. cash-store 审计新增 v5，包含主体、绑定和访问审计事实。带本地身份 schema 的恢复要求数据版本 5；v2/v3/v4 的旧数据/审计兼容测试仍保留，旧包不补造身份表或绑定。

## 明确未覆盖

- 本地会话不跨进程保存；重启后的联网认证、允许离线的已认证解锁窗口、设备会话与远端撤销传播须在批准实际 provider 后另立 ADR 和端到端验证。
- 没有从现有工程资料库自动迁移 owner，也没有把本测试 migration 接入 Windows/Android 产品 catalog 或 GUI。后续正式入口必须通过受保护访问 API，不能把遗留 `events::append/read_journal` 内部原语当作用户认证入口。
- SQLCipher 的资料库密钥、认证凭据和独立恢复材料仍是三条不同边界；密码重置和身份恢复不能解密丢失的本地资料库。
