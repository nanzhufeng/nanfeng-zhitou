# Codex Prompt：Phase 0 工程与 PoC

请按 `AGENTS.md` 和 Project Bible 执行 Phase 0。先不要开发业务 UI。

## 目标

建立可长期维护、可测试和可回滚的工程基础，并验证会影响核心架构的技术风险。

## 必须先输出

- 当前仓库/Git 状态
- 实施顺序
- 会创建/修改的文件
- PoC 与正式代码如何隔离
- 测试和回滚计划

## 范围

1. Monorepo 和工具链。
2. React + TypeScript + Tauri 最小应用。
3. 测试/格式化/类型检查/CI。
4. SQLite Migration 最小框架。
5. Decimal、时间、ID 和错误模型设计草案。
6. SQLCipher/加密 PoC 骨架，不要未经验证宣称完成。
7. 建立 ADR 和开发日志。

## 不做

- 不做完整 Dashboard。
- 不接真实交易权限。
- 不接 AI 业务。
- 不创建未经确认的大量数据库表。
- 不做云同步。

## 验收

- Windows 可重复构建和启动。
- 最小 Migration 可运行和测试。
- CI/本地检查命令明确。
- PoC 风险和结论写入文档/ADR。
- Git 提交小而清楚。
