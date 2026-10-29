# 04｜系统与技术架构

## 1. 总体架构

```text
┌──────────────────────────────────────────────────────┐
│ Windows / macOS / Android Client                     │
│ React + TypeScript UI                                │
│ Tauri Shell / Platform Adapters                      │
├──────────────────────────────────────────────────────┤
│ Application Services                                 │
│ Portfolio / Fund / Research / Valuation / Journal    │
├──────────────────────────────────────────────────────┤
│ Domain Core                                          │
│ Ledger / Position / Cost / Return / Reconciliation   │
├──────────────────────────────────────────────────────┤
│ Local Infrastructure                                 │
│ SQLite/SQLCipher / Files / Keychain / Scheduler       │
├──────────────────────────────────────────────────────┤
│ Optional Network Enhancements                        │
│ Market Data / Financial Connectors / AI Providers    │
│ Cloudflare Auth & Event Sync / Optional AI Hub        │
└──────────────────────────────────────────────────────┘
```

## 2. 技术选型基线

建议基线：

- React + TypeScript
- Tauri 2
- SQLite；加密方案通过 SQLCipher/兼容方案 PoC 后冻结
- Tailwind CSS + 可维护的组件系统（可参考 shadcn，但不得无脑依赖）
- 状态管理选择轻量方案，领域数据以 Repository/Query 层为准，不把前端 Store 当真相源
- pnpm workspace + Turborepo（或等价 Monorepo 工具）
- Rust 负责本地能力、密钥、文件、数据库、网络连接器或性能敏感逻辑

技术选型中尚需 PoC 验证：

- Tauri 2 在 Windows/macOS/Android 的数据库加密与迁移一致性
- Android 相机、OCR、文件选择、通知和 KeyStore 插件成熟度
- SQLCipher 打包、升级、备份和恢复
- 实时行情长连接在 Tauri 生命周期和休眠恢复中的稳定性

PoC 失败时允许替换实现，但不得改变领域模型与数据契约。

## 3. Monorepo 建议

```text
Nanfeng-Zhitou/
├── apps/
│   ├── desktop-mobile/       # Tauri + React，共享桌面/移动壳
│   └── web/                  # 可选：浏览器只读/管理页面
├── packages/
│   ├── domain/               # 纯领域模型与规则
│   ├── ledger/               # 账本、持仓、成本、收益
│   ├── market-data/          # 行情标准模型、Provider Adapter
│   ├── connectors/           # IBKR、导入、基金等连接器
│   ├── valuation/            # 确定性估值引擎
│   ├── research/             # 假设、证据、版本和分支
│   ├── journal/              # 决策、复盘、投资会议
│   ├── ai-framework/         # 本 App 自有 Provider Framework
│   ├── sync/                 # 本地事件和云同步协议
│   ├── import-engine/        # CSV/Excel/PDF/OCR
│   ├── ui/                   # 共享组件和 Token
│   └── test-fixtures/        # 黄金样本
├── src-tauri/                # Rust Core/Commands/平台适配
├── backend/                  # 可选 Cloudflare Worker/Functions
├── database/
│   ├── migrations/
│   ├── schema/
│   └── seeds/
├── docs/
├── adr/
├── prompts/
├── templates/
└── tests/
```

## 4. 分层约束

### Domain Core

- 不能依赖 React、Tauri、Cloudflare 或任何具体 Provider SDK。
- 金融计算尽量使用纯函数，输入输出明确，可在桌面、Android、测试和后端复用。

### Application Services

- 编排领域能力：导入、对账、财报事件、生成复核包。
- 不能把 AI 输出直接当作账务命令。

### Infrastructure Adapters

- 数据库、Keychain、文件、API、系统通知、Cloudflare、AI Provider 均为 Adapter。
- Adapter 失败不能破坏领域数据。

### UI

- UI 通过 Application Service/Query API 获取数据。
- 不在组件里计算正式持仓、成本或估值。

## 5. Local First 的准确含义

本项目的 Local First 不等于“完全不联网”，而是：

- 业务主数据、历史、判断和导入原件在本地有完整副本。
- 无网络时可查看、录入、研究、计算、备份。
- 行情、财报、账户 API、AI 和邮件通知是可选联网增强。
- 网络数据一旦拉取并验证，应固化本地，历史重算不再依赖远端仍可访问。
- 云端不是唯一真相源，不得因云故障阻断本地工作。

## 6. 公共数据和私人数据分层

### 公共/可共享

- Instrument 主数据
- 行情、汇率、公司财报和公告
- 公共公司事件
- 模型和数据源元数据

### 私人

- 账户、持仓、成本、交易、负债
- 投资日志、估值输入、研究判断
- API Key、连接器令牌和设备信息

公共数据可在云端多用户复用一份；私人数据必须用户隔离并按敏感级别加密。

## 7. 后台任务

本地 Scheduler 与云 Cron 分工：

- 本地：私密账户估算、持仓重算、对账、离线任务、桌面通知。
- 云端：公共行情/财报抓取、无私人金额的价格提醒、邮件简报。
- 对私人持仓敏感的任务默认在客户端完成，除非用户明确允许将必要数据上云。

任何后台任务必须：

- 幂等
- 可重试
- 有状态和日志
- 支持暂停/恢复
- 不阻塞 UI

## 8. 未来多端复用

- Windows 和 macOS 目标共享绝大部分代码。
- Android 共享 Domain、Repository、AI、同步和 UI 组件；相机、OCR、通知、KeyStore 通过平台适配。
- 不为了桌面便利在领域模型中写 Windows 专属路径或 API。

## 9. 架构决策管理

以下必须创建 ADR：

- Tauri 与替代方案选择
- SQLite 加密方案
- 金额 Decimal 持久化方式
- 成本法和收益率定义
- 本地/云端职责
- 同步冲突模型
- 行情数据源选择
- AI 高准确任务的降级策略

架构变化必须新增 ADR，不覆盖旧决策。
