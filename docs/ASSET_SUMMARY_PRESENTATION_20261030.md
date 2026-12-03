# 资产摘要展示增量 · 2026-10-30

本轮属于 MC-19 资产界面与 MC-12 V04 现有资产展示闭环，由 BrokerAssetSummary/PortfolioTotalSummary 展示层负责；无金融写入或数据库迁移。依据用户持续反馈合并实施，旧工作区保留。

## 已实现

- 平台标题22px，卡片标题14px、币种13px；币种菜单顺序人民币、美元、港币。
- 下拉箭头采用实心三角，卡片金额眼睛复用已有实心图标，显示/隐藏状态保持。
- 证券总价值、现金、浮动盈亏、本金、融资金额、杠杆倍数统一700字重，消除原账户指标500覆盖；保留正负号、颜色、精度。
- 明细默认展开，整块指标与更新时间区域点击或Enter/Space可收起；上箭头在浅分割线上方，收起后保留48px整行展开区域。总资产、账户总值、今日盈亏与操作入口不折叠。
- 时间统一“更新 MM-DD HH:mm”（跨年保留年份），取两个来源较新时间，原始时点仍在资料中；删除总资产下成功来源长段，缺完整来源时的异常说明保留。
- 可用资金位置改为融资金额，读取独立financing字段；不复制现金或可用资金。
- 杠杆缺原值时，仅同一时点、完整持仓合计与摘要市值一致且净资产有效，才估算市值/净资产并显示≈；不据差额编造现金/融资。
- 功能审阅增加资产明细折叠，分类归资产。已获用户明确保留要求。

## 验证与边界

- Code baseline: b9ed0826169110a78b0c23ca55cafeb860ce5141；Verification scope: WORKTREE，source-manifest.json记录1407构建输入；无提交/推送/发布。
- TypeScript通过；六宽度盈透浏览器回归通过，包含六数字实际计算字重、实心眼睛、点数字收起/整行展开/键盘、总资产与账户总值保持、遮蔽金额、持仓和导入读回。
- 四宽度三平台总资产浏览器回归通过；截图夹具现包含总资产、券商卡片和持仓，合成值不代表用户余额，不能称真机最终图。
- 先前IbkrSummaryMetrics合同红绿验证及已提供来源核对见green.log、supplied-source-check.json；实际现金和融资没有新来源，不承诺已填满。
- 功能审阅旧整页测试尝试未通过：便携脚本未列入allowlist；独立适配后旧Identity夹具等不到“打开个人中心”，没有完成该入口验收。新目录项映射已通过类型检查，不以资产浏览器回归代替该整页检查。
- 正式Android构建、原Windows同证书验签、non-debug ARM64及16KB ZIP/ELF检查通过；独立AVD emulator-5588 保数据覆盖并冷启动至资产解锁页。原生4秒截图仍为启动过渡，后续ready图才是有效启动证据；不代表私人资产已验收。
- SHA256: b86e2e24a89d295d0a361ccfb260659f6d4a162c0cc378d2d3b3bfb49ceb7e5c
- 主手机本轮未连接，未覆盖、未重新导入/更改真实资料。当前最后已核验实装仍为3f2acab2563e；此候选包含本轮UI和此前20秒资产恢复等待保护，不声称真机旧症状已经消失。

## 产物与接续

本机忽略目录 `.runtime/mac-continuation/asset-summary-20261030/`：正式APK、release-verification.json、release-startup.json、source-manifest.json、details-browser.log、details-typecheck.log、details-release-build.log、details-contact.png。数字加粗源 `apps/desktop-mobile/src/broker-holdings-grid.css`，交互源 `BrokerAssetSummary.tsx`。

下一步仅当主手机连接：使用现有install-authorized.py前重新核对原包身份/哈希，沿用户已授权同签名保数据覆盖；正常资产入口分开核对视觉和实际金额。不得卸载、清数据、connected*AndroidTest或接管无障碍服务。缺现金/融资来源仍保持未知。回退只针对本轮显示层精确改动，保留既有WIP与资料，不回滚真实资产。
