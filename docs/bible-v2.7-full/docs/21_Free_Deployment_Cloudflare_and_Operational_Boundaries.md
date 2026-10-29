# 21｜免费部署、Cloudflare 方案与运维边界

## 1. 目标

第一阶段尽量实现零部署费用，同时保留本地完整运行。零费用是当前约束，不承诺未来用户量扩大后永远免费。

## 2. 建议组合

- 静态 Web/邀请管理页：Cloudflare Pages
- 同源 API：Pages Functions 或 Workers
- 结构化云端投影/认证元数据：D1
- 加密备份和用户选择同步的附件：R2
- 定时公共任务：Cron Trigger
- 客户端：Tauri + 本地 SQLite

考虑用户曾遇到 `pages.dev` 可访问、`workers.dev` 不可直接访问，用户端 API 优先通过 Pages 同源路径；后台 Worker 可内部执行，无需用户直接访问 workers.dev。

## 3. 云端职责

适合云端：

- 邀请制身份和会话
- 设备/同步事件协调
- 公共行情、财报、Instrument 元数据缓存
- 不含私人金额的价格提醒
- 邮件简报
- 加密备份 Blob

不适合云端作为唯一来源：

- 本地账本主库
- 未加密完整持仓/交易/日志
- 银行/券商密码和交易 Token

## 4. 免费额度保护

实现：

- 用量仪表盘
- 70/80/90% 阈值提醒
- 公共数据多用户复用
- 批量读写与缓存
- 原始 OCR 图默认不上云
- 云端任务降频/暂停
- 超限后本地功能不受影响

## 5. 费用来源

未来最可能产生费用：

- AI API
- 高质量实时行情/基本面数据
- 邮件发送
- R2 附件和备份
- 用户规模导致的数据库/请求增长

因此 AI 与市场数据费用和平台部署费分开统计。

## 6. 迁移能力

Cloudflare 是初始 Adapter，不是领域层依赖。后续可迁移到 PostgreSQL/S3/自建服务，事件协议、加密格式和客户端领域模型保持稳定。

## 7. 部署安全

- Secrets 放平台 Secret 管理，不进 Git。
- CORS、CSRF、Session、Rate Limit 和审计必须配置。
- D1 每条私人数据服务端校验 Owner。
- R2 对象使用不可猜 ID 和授权签名。
- 日志脱敏，不记录私人 payload。

## 8. 发布环境

- local/dev
- staging
- production

Migration、认证、同步协议和通知在 staging 验证后发布；不可直接拿真实金融主库测试未经验证的 Migration。
