# 本机隔离身份服务

仅供 D-02 Windows 原生链验收。Node 24.15.x、Better Auth **1.7.3**（MIT，完整声明见 BETTER_AUTH_LICENSE.md），锁文件固定传递依赖。沿用库默认密码算法与参数；未自写密码散列。

在仓库根目录执行 `pnpm --filter @nanfeng/identity-service start`。服务仅监听 `127.0.0.1:17365`，客户端使用编译固定地址。运行目录 `.runtime/identity-service-v1` 在 Git 忽略范围；Windows ACL 仅当前用户及 SYSTEM，包含服务密钥、SQLite 和本机测试投递。数据库现存而密钥丢失时拒绝启动，不生成替代密钥。

Windows 完整原生构建会调用 `scripts/stage-windows.mjs`，从锁文件部署生产依赖并将本机 Node 24.15.x 与服务作为 EXE 旁资源打包。由软件托管启动时，服务数据改写入该应用当前用户的 `identity-service-v1` 私有目录；不会使用仓库 `.runtime`，窗口正常退出时服务也退出。`NANFENG_IDENTITY_SERVICE_ROOT` 仅接受绝对路径；`NANFENG_IDENTITY_MANAGED=1` 只用于父进程以 stdin 生命周期管理。独立部署、原生窗口服务生命周期和隔离 GUI 的激活→登录→账户→规范 CSV→持仓→重开合同分别见 `test/packaged-runtime.test.mjs`、`test/native-window-service.test.mjs`、`test/native-identity-ui.test.mjs`；后者只在测试子进程启用本地 WebView2 检查端口，不修改正式软件配置。当前只证明本地合成样本构建，不等于正式服务或公开发行；正式再分发前还需核对 Node 运行时许可与安装后环境。

本机管理员执行 `node apps/identity-service/src/invite.mjs user@example.test sample_user` 创建受邀身份材料；命令只打印受保护文件路径。邀请秘密在文件中取用，不能贴进日志或提交。客户端“我有邀请”激活后，用受邀邮箱或用户名及密码登录。公开注册关闭；创建账号仅由服务内一次性邀请事务调用库的服务器 API。过期或已消费邀请拒绝，失败回滚，并发消费只有一次成功。

密码恢复只写本机受保护测试文件，**不验证真实邮箱归属、不发送邮件**。用客户端恢复入口提交材料，库负责一次性校验及撤销旧会话。服务数据含库管理的会话记录，使用文件 ACL 保护，并非 SQLCipher；客户端身份缓存与用户资料库使用 SQLCipher 和 WindowsKeyStore。不能把本机同用户进程隔离或离线授权称为远端实时撤销。

运行 `node --test apps/identity-service/test/identity.test.mjs` 验证临时目录的服务协议。不要将本服务直接对外监听或部署；Cloudflare Workers/D1 的密码计算预算与跨步骤事务尚需单独设计验证。完整取舍见 docs/decision-log.md 的 ADR-056。
