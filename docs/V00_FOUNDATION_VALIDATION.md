# V00 首个工程增量验证

日期：2026-09-02。范围：MC-03/04/09/12 的精确数值、加密存储与 Windows 工程窗口。V00 及完整产品仍在开发，不能将本记录理解为稳定版放行。

## 已运行的验证

| 层次 | 实际结果 | 证据位置 |
|---|---|---|
| Decimal 边界 | 2 项通过；超 JS 安全整数的金额精确往返；浮点 JSON/科学计数法/非法格式/精度越界拒绝 | crates/core/tests/decimal_contract.rs |
| 加密存储 | 9 项通过；正确/错/缺密钥，明文文件保护，事务回滚，迁移重复/失败/篡改/降级，独立密钥备份恢复，目标不覆盖，损坏备份，数据库轮换 | crates/storage/tests 下 vault/migration/backup/rotation_contract.rs |
| Windows 系统凭据 | 1 项通过；本应用随机 ID、本机 Local 持久化，重建适配器后解锁样本，重复创建拒绝，显式清理后缺失 | credential_contract.rs；需 platform-credential-tests 特性 |
| 静态检查 | Rustfmt 规范化；Clippy 工作区/全部目标/工程探针启用，-D warnings 通过；TS 检查通过 | .runtime/logs/clippy.log；desktop-build.log |
| Windows 构建 | Tauri Debug 未打包 EXE 成功，前端构建成功 | target/debug/nanfeng-zhitou.exe |
| 原生用户路径 | Computer Use 打开真实 WebView2 窗口、点击运行验证，5 项全部通过；双向 Decimal IPC、存储重开、错/缺密钥、明文标记、迁移恢复、轮换 | 本任务窗口观察；.runtime/evidence/native-probe-accessibility.txt |
| 浏览器边界 | 本地网页显示浏览器不能执行加密验证；按钮禁用，读取时没有控制台错误 | 本任务 Browser 观察，127.0.0.1:1420 |

定向测试命令：`./scripts/cargo.ps1 test -p nanfeng-core -p nanfeng-storage --features platform-credential-tests`。12 项通过，0 失败。异常密钥测试会使 SQLCipher 输出预期 HMAC 错误，不是正常密钥读取失败。未进行伪造的长时稳定性测试。

最新实际验收 EXE SHA-256：`4eb891ed0fed3067f6c990176b96d123335b16ec2ea5c504317596e96fee40ce`。该程序返回实际 cipher_version `4.14.0 community`，金额回读 `9007199254740993.12345678`。EXE 后续重建会变化，不能用本次证据证明不同指纹程序已验收。

## 发现并处理的问题

- 原生 OpenSSL 构建曾因 MSVC 预处理的中文路径非 UTF-8 失败；目标 CFLAGS=/utf-8 修复，不搬迁目录、不改上游代码。完整原生编译已验证。
- 原生调试符号 ossl_static.pdb 位于 OpenSSL install/lib，链接器在 target/debug/deps 寻找产生 LNK4099。将同一构建生成的 PDB 放入该缓存查找位置后，当前链接不再产生该类警告；干净环境如复现可按这两个位置核对，不能复制不匹配版本符号。
- SQLCipher 全内存保护在 Windows 锁页额度不足时触发日志分配递归，栈溢出已复现；按 ADR-004 保留默认密码缓冲区保护。所有敏感应用内存的锁定/清理未被证明。
- rekey 后 WAL 尚未合入的主文件不能直接用新密钥做物理页校验；先切 DELETE journal，再轮换与验证，最后恢复 WAL。应用层平台凭据与数据库的中断恢复尚待实现。
- Windows 链接器“正在创建库”提示被当前 Rust 记为 linker_messages 警告；构建成功但不是“零警告构建”。Clippy 单独通过。
- Computer Use 一次返回 coordinate input geometry is unavailable；重新选择唯一窗口并激活后重试成功，没有向其他窗口发送输入。

## 尚未放行

本轮只使用隔离数据库、随机测试密钥和测试凭据，不含真实投资数据。未完成：应用跨进程/重启恢复、轮换恢复状态机、完整备份产品流程、Windows 通知、Android 文件/OCR及原生加密验证、最低身份链、IBKR/行情可行性和真实接入、正式产品 UI、V01–V10 业务闭环。

默认 Tauri 图标仅用于工程探针，未获品牌确认。程序未签名、未安装、未发布；独立 EXE 构建与截图不是正式分发证据。当前锁定依赖许可字段检查见 DEPENDENCIES.md，不替代发行材料/漏洞审计。

工作流 context_gate.py 仍因全局 codex_thread_token_audit.py 缺失而失败，本轮没有改动全局工具，不能报告该门禁通过。
