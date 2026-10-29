# Codex 使用顺序

## 1. 放入仓库

将本包内容完整放在南枫智投仓库根目录。不要只复制 README，也不要把 `docs/` 再压缩成摘要。

## 2. 第一次对话

向 Codex 发送：

> 请完整阅读仓库根目录的 `START_PROJECT.md`，严格按其中要求执行。第一步只输出《南枫智投项目理解与开工审查报告》，不要修改任何文件、不要初始化工程、不要写代码。

## 3. 审查 Codex 的理解报告

重点检查它是否理解：

- Transaction 是事实源，Position 是派生结果。
- 基金/东方财富使用真实快照 + 行情估算 + 后续校准。
- 每个软件拥有自己的 AI Provider Framework，AI Hub 只是可选增强。
- DeepSeek 可以兜底，但高准确任务只能生成 provisional 结果。
- AI 不能写 Transaction、Position 和正式 Valuation。
- 用户需求优先于一般最佳实践。

理解有误时先纠正文档理解，不进入编码。

## 4. 启动 Phase 0

理解报告通过后发送：

> 现在执行 `prompts/01_Phase0_Foundation_Prompt.md`。先检查 Git 状态并输出详细实施计划、影响文件、PoC 隔离方式、测试和回滚方案。计划确认前不要修改代码。

## 5. 进入 Financial Data Foundation

Phase 0 验收后发送：

> 现在执行 `prompts/02_Financial_Data_Foundation_Prompt.md`。先读取其中指定文档，输出字段、不变量、Migration、Decimal 方案和黄金测试计划。计划确认前不要修改代码。

## 6. 后续每项功能

使用 `prompts/03_Feature_Task_Template.md`，每次只做一个 Issue。出现架构或数据语义变化时先写 ADR。

## 7. 阶段审查

- 架构/数据审查：`prompts/04_Architecture_and_Data_Review_Prompt.md`
- 发布验证：`prompts/05_Release_Validation_Prompt.md`

## 8. 禁止做法

- 一次让 Codex 生成完整 App。
- 跳过 Migration 和金融黄金测试。
- 在真实主库上验证未审查迁移。
- 因某个 Provider SDK 方便而绕过 AI Gateway。
- 因外部审查建议而静默改掉用户已确认需求。
