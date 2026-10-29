# 23｜仓库结构、Codex 工作流与开发规范

## 1. 文档驱动

重大功能开发前必须存在：

- 需求/范围
- 数据模型和接口
- 失败/降级策略
- 测试和验收

文档不是完工后补写；代码和文档同一个提交更新。

## 2. Git 策略

可以使用：

- `main`：稳定可运行
- `develop`：集成（若实际需要）
- `feature/<issue>`：功能分支

个人项目不强求复杂 Git Flow，但禁止长期直接在主分支混合多个未验证改动。

提交示例：

```text
feat(ledger): add append-only transaction events
fix(fx): preserve historical rate direction
refactor(ai): extract provider adapter without behavior change
test(cost): add split and dividend golden cases
docs(adr): record decimal storage decision
```

## 3. 修改前检查

Codex 每次先执行：

- `git status`
- 当前分支和最近提交
- 相关测试
- 相关文档和 Migration

若有用户未提交改动，不得覆盖；先报告并选择保护策略。

## 4. 任务执行格式

开发前输出：

```markdown
## 目标理解
## 现状与根因
## 实施方案
## 影响文件
## 数据/Migration 影响
## 测试计划
## 风险与回滚
```

实施后输出：

```markdown
## 修改摘要
## 文件清单
## Migration/ADR/文档
## 测试命令与结果
## 未完成/已知风险
## 下一步（仅当前任务直接后续）
```

## 5. 根因优先

排查故障一次只改变一个主要变量：

1. 复现和记录。
2. 判断是数据、计算、适配器、状态还是 UI。
3. 添加失败测试。
4. 修复根因。
5. 回归相关模块。

禁止同时改网络、缓存、数据库和 UI 以“试试看”。

## 6. Migration 规范

- 顺序不可变、文件不可重写已发布版本。
- Up/Down 或明确不可逆说明。
- 迁移前自动备份。
- 旧数据夹具重放。
- 迁移后运行不变量检查和 Position 重算对比。
- 云/本地 Schema 版本分别管理但契约一致。

## 7. API/契约

- Provider/Connector/Hub/Sync API 有显式版本。
- 内部 DTO 与领域对象分离。
- 输入采用严格 Schema，未知字段策略明确。
- 不因第三方 API 字段变化静默写错内部语义。

## 8. 依赖治理

- 依赖最小化和版本锁定。
- 新依赖说明用途、维护状态、License、替代方案和打包影响。
- 保留构建环境文档/锁文件，目标是停用半年后 5 分钟内恢复开发环境。
- 不引入重型框架只为一个小功能。

## 9. Feature Flags

高风险/未稳定功能可用 Flag：

- IBKR Connector
- Android OCR
- Cloud Sync
- AI Hub
- Local Model

Flag 不能替代完整 Migration 和清理计划。

## 10. Codex 禁止事项

- 自行扩展一级产品模块。
- 将南枫 AI Hub、南枫记、南枫知识库代码合并。
- 直接操作用户真实数据做试验。
- 使用 float 保存正式金额。
- 在 UI 组件里实现正式金融计算。
- 未经确认引入自动交易或保存金融凭据。
- 以“测试太难”为由跳过金融测试。
- 删除历史文档或决策以保持“整洁”。

## 11. 开发日志

每个里程碑记录：

- 完成和未完成
- 重要 Bug 及根因
- 数据/Migration 变化
- 真实试用反馈
- 下一阶段风险

## 12. README 与 Project Bible

README 只做入口，Project Bible 是长期权威。不得再次把完整文档压缩成纲要后宣称等价替代。
