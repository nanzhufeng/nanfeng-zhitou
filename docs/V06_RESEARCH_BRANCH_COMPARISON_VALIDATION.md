# V06 冻结研究分支对照验证

范围：MC-06 的同一 Thesis 分支只读比较。实现不创建合并分支、不会选择结论，也不写入账本、成交或真实账户数据。

## 已验证

- 核心 `compare_branches` 仅接受相同范围、Thesis 与知识截止的两个不同分支，且两边都必须存在冻结发布；`research_contract` **8/8** 覆盖 `base ↔ bull`、双方独有假设与同分支拒绝。
- 身份层从同一加密工作区读取两个报告，再经 Ledger Native 请求返回比较；定向 `identity_research_human_preview_history_backup_and_foreign_inputs` **1/1** 现创建 `base`／`bull` 两条正式分支，断言恢复工作区的比较结果与主工作区逐字相同，并继续拒绝研究保存、发布预览、发布及决定快照写入。
- 前端 `ResearchBranchComparison` 把冻结分支的标题、正文、期限、证据集和双方独有假设差异作为只读展示；SSR 合同 **2/2**、TypeScript 检查与 Vite production build 通过。展示明确不合并、发布或选择结论。
- 已用 UTF-8 PowerShell 包装器以 `--bundles nsis --no-sign --features foundation-probe` 重建未签名 NSIS；包装器 exit **0**，`target/release/bundle/nsis/南枫智投_0.1.0_x64-setup.exe` 为 9,762,621 bytes、`Get-AuthenticodeSignature` 为 `NotSigned`。产物未运行、安装、签名或发布。
- 当前源码的隔离 Windows WebView2 验收在 `.runtime/validation/v06-branch-compare-20260911/result.json`：实际界面创建并冻结 `base` 与 `bull` 合成分支，点击“比较两个冻结分支”，确认标题、正文和双方独有假设差异；进程重启后两份冻结发布及差异不变，普通账户列表不变。截图为 `comparison.png`；Native 与本地身份服务 stderr 为空。

当前验收 EXE SHA-256：`86eca754883ac56d57821d4144df1523ed2adde479e62fce5eed7e5543b869de`。

## 未覆盖

这只是合成、隔离的本地路径。真实来源归属核验、贡献归因、完整执行覆盖与真实数据路径仍未完成；不得把它称为 V06 或 v1.0 完整放行。
