# 27｜架构冻结与变更控制

## 1. 已冻结一级模块

- 首页
- 投资终端
- 基金中心
- 组合
- 市场观察台
- 公司研究
- 估值
- 机会观察
- 投资日志/投资会议
- 提醒中心
- 设置

## 2. 已冻结核心技术边界

- Windows 优先，Tauri/React/TypeScript 候选基线，预留 macOS/Android。
- 本地 SQLite 完整数据和 Local First。
- Transaction 真相源、Position 派生。
- 多币种、公司行为、价格/汇率历史、负债、对账、版本化。
- App 自有 AI Provider Framework，AI Hub 可选。
- AI 不写账务或正式估值。
- 事件同步，不同步活跃 SQLite 文件。

## 3. 允许的普通变更

- 现有模块内字段、交互、性能和可用性改进。
- 新增 Provider/Connector Adapter。
- 补充公司/基金模板。
- 更换 UI 组件实现但保持设计 Token 和交互语义。

## 4. 必须 ADR 的变更

- 成本法、收益率或价格/汇率口径。
- Instrument/Transaction 等核心实体语义。
- AI Hub 依赖方向。
- 账号、加密和同步模式。
- 允许自动交易或新增一级业务模块。
- 从 Tauri/SQLite/Cloudflare 迁移。

## 5. 用户需求冲突规则

外部方案、Codex 建议或行业惯例不能覆盖用户已确认需求。出现冲突时：

- 指出冲突。
- 保留用户需求。
- 提供不冲突的安全实现。
- 只有用户明确同意才修改决策登记册。

## 6. 文档版本

Project Bible 新版本必须：

- 完整继承上一版内容。
- 用 Changelog 标明新增、修改和废弃。
- 不得只输出增量纲要并冒充完整包。
- 打包前做文件清单、行数和关键需求检查。
