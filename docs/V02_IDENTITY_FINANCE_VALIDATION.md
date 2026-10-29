# 身份财务入口验收

2026-09-09；MC-03/04/09/12/13、ADR-057；本轮仅补 V00/V02 的身份财务接入，不关闭 V00–V10 任一完整阶段。

真实 Better Auth 身份通过原生入口进入独立 `identity-finance-v1/{authority-user_id}` SQLCipher 财务库。账户、期初、现金、买卖、投影与确认回执均复用共享 `ledger_workflow`；工程入口仍使用原 migrations 1–5，新财务 catalog 追加 v6 不可变身份绑定。旧库和身份文本样本未迁移或覆盖，未引入新依赖。

| 验证面 | 实际结果 |
| --- | --- |
| 原有兼容 | `engineering_ledger_contract` 7 项通过（含子进程/响应丢失恢复）；共享抽取保留既有金融规则。 |
| 身份存储 | `identity_workspace_contract` 3 项通过：授权/密钥、双用户财务与精确结果、标记暂存初始化恢复；未知工程库拒绝接管。 |
| 原生失败注入 | `identity_client::tests` 2 项通过：撤销缓存写失败、验证成功后打开失败、注销及切换写失败，均清除资料/财务库、预览和 access_id；独立拒绝文件继续禁止离线。使用隔离 Keys/会话夹具，无真实凭据。 |
| 真实双用户 UI | Alice 建立1000期初、现金+100、SYN买2×10费1、卖1×15费1；现金1093、持仓1、成本10.5。注销后 Bob 独立空库建立500期初、现金−25→475。陈旧 Alice 读取/取消/确认/回执及异库预览 token 均拒绝。 |
| 响应丢失与离线 | 原生 IPC 提交 Bob +5，故意丢弃确认回包且不更新 UI；另读持久回执后终止原生进程。停止身份服务、重开窗口并明确离线，UI 读取回执恢复480，重复读取不增记。离线 UI +2→482/3条现金事件。网络检查失败关闭账本，需明确离线重进。 |
| 撤销后确认 | 恢复服务、真实会话校验；UI 生成999预览，另一真实服务会话撤销当前设备，再点确认被拒绝，账本及离线授权锁定。真实密码重登后仍482/3条；本次进入标识已换，旧请求拒绝。 |
| 最终产物 | 最终 EXE 再用两用户邮箱/密码登录，UI 读取回执：Alice1093/1现金/2交易，Bob482/3现金/0交易；均注销退出。 |

暂存恢复测试精确覆盖：ManagedVault 已创建但尚未业务迁移、身份绑定事务已提交但尚未 rename、未发布半截草稿不阻塞重试；另验证 ready 标记后的库缺失不会重建空库。**不宣称 ManagedVault::create 内部任意指令、任意断电阶段均可恢复。** 创建记录在完整写入并同步后以 hard_link 独占发布，未知目标目录拒绝接管。

证据目录 `.runtime/validation/identity-finance`：online.json、lost-reply.json、offline.json、revoke.json、final.json 与两张脱敏截图。前端 localStorage 为空；测试秘密从受限本机夹具读取，不输出、不进入 Git。脚本第一次同秒交易/同序现金预览被既有规则拒绝；补明确时间/顺序后通过，未放宽领域约束。

TS/Vite、离线 Windows 构建、Clippy、fmt/diff 通过；构建仅有 MSVC 创建导入库提示。首次不带 custom-protocol 的原生测试命中旧缓存权限路径，使用与验收 EXE 相同 features 后两项测试通过；未清空共享缓存。Bible 53文件哈希一致。依赖基线仅因ADR输入更新，发行仍不放行。context_gate 仍缺全局 codex_thread_token_audit.py，未声称通过。

最终 EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，SHA-256 `95be9deceef4069d738f2aa892e2cc48245b8f5b576eeb2c90276bc2504baea4`。本次拥有的服务/原生进程验收后关闭，隔离账本保留。

尚未覆盖：真实证券、多币种、文件导入→持仓→对账→备份恢复的完整用户流程、生产身份与邮件、同步、Android/macOS及正式发布。USD/SYN 仅当前本地闭环，不代表完整账本；下一增量直达上述真实输入用户流程，保留总控全部范围，不以估算百分比报告整体完成度。
