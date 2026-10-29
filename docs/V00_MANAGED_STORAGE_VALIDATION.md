# V00 资料库恢复增量验证

日期：2026-09-02。承接 76e5cb5 的基础存储增量，对应 MC-09/12 与 ADR-007。V00 仍未整体放行。

## 本次结果

- 19 项测试通过：原有 12 项，加 6 项受管理资料库合同和 1 项独立进程合同。
- 受管理资料库恢复同一份数据，第二个持有者明确返回 InUse；缺密钥不重新生成，最新记录损坏/非法路径标识不跳过；初始化准备后中断可续接。
- 新密钥回读失败，旧代仍可打开；之后重新轮换可成功。新代的密钥与数据验证完毕，才追加发布记录。
- 已完成初始化的目录若丢失全部发布记录，即使旧数据库仍在，也拒绝重走初始化；该行为先观察到失败，再修复并通过回归。它不构成任意磁盘损坏或历史回滚攻击的检测承诺。
- 独立 Windows 进程执行 8 次 create/read/crash 操作：正常重开；事务提交后 exit(23) 跳过析构；轮换发布前 exit(24)；发布后 exit(25)。恢复数值符合独立预期，发布前保持第 1 代，发布后使用第 2 代。该测试的随机系统凭据已清理。
- Rustfmt、Clippy（工作区、全部目标、foundation-probe 与 platform-credential-tests、-D warnings）、TS 与前端构建通过；Windows Debug 未打包 EXE 构建通过。
- 真实桌面操作：保存样本 → 退出窗口并确认进程窗口消失 → 重新启动 → 读取同一金额 → 轮换样本密钥，显示第 2 代，金额仍为 9007199254740993.12345678。

当前验收 EXE：target/debug/nanfeng-zhitou.exe，SHA-256 `a7015740b420334294367eeabddcba075c85a1741a6f50daf1f7d0250661e9ba`。完整保存/重启/轮换操作最先在 `5da51b3d1494b16ced34fe04dc8eb70e0910196c668932610fa173d6b30f01e4` 验证；补齐初始化保护后重新构建，在当前程序真实窗口重新读回第 2 代及相同精确金额，并退出确认窗口消失。旧增量报告中的 4eb891… 是更早的程序指纹，不能替代本次。

日志：.runtime/logs/managed-all-tests.log、managed-process.log、managed-clippy.log、managed-desktop-build.log；窗口可访问文本：.runtime/evidence/persistent-probe-accessibility.txt。Computer Use 对新窗口需要先取得截图几何信息，文本状态足以核对结果，但不总能直接支持首次鼠标输入。

## 保留的隔离状态

桌面工程样本保留在 `C:/Users/Administrator/AppData/Local/com.nanzhufeng.zhitou.poc/foundation-managed-v1`，当前第 2 代；它与真实账本无关。对应两个本应用随机测试密钥保留在 Windows Local 凭据中，以支持继续重启验收。这里的保留不同于自动化测试临时凭据的清理，不宣称系统内所有 PoC 凭据均已删除。

没有读取真实账户、调用券商/行情/模型 API或访问主设备。未测试系统断电、磁盘损坏、跨 Windows 用户迁移或恢复码。密钥管理仍需恢复码/用户确认的备份和旧代保留策略，当前底层保护不等于完整产品流程。

## 仍需继续

Windows 通知；Android 文件/OCR 与原生加密可行性；IBKR/行情只读可行性；最低身份链提案；跨平台报告与最终依赖分发审查。金融 V01–V10 继续遵循总控依赖顺序，不因本次 19 项通过提前声明完整基础阶段完成。
