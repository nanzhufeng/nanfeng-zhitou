# Codex Prompt：发布前验证

请依据 `docs/24_Testing_Data_Quality_and_Release_Gates.md` 执行发布审查。

必须输出：

- Git/版本/Migration 状态
- 构建和测试命令及真实结果
- 金融黄金测试
- Position 重建一致性
- 备份/恢复演练
- Connector/AI/Null/Hub 降级验证
- 安全和敏感日志检查
- 已知限制
- 是否允许发布及阻断项

不得因“主要功能能用”忽略数据正确性阻断项。
