# V05 现金分红候选 Windows 验证

状态：已完成本地合成的 Windows/WebView2 用户链；不是平台分红、真实 NAV/披露、真实账户、交易、Android 或发布验证。

## 范围与边界

- 仅使用当前 `foundation-probe` debug EXE、本机 `127.0.0.1:17365` 合成身份服务、全新短隔离根和独立 WebView2 profile。
- 基金来源、申购、现金分红与确认文件均为本地合成资料；不联网、不接真实数据/API/账户，也不创建普通现金账户、现金事件或成交。
- 现金分红确认只使基金持仓投影的 `cash_dividend_entitlement` 变为应收；实际到账仍须通过既有“基金结算与现金衔接”原文→预览→复选入口。

## 当前 EXE 与红灯

- 首次使用旧 EXE `01e13398ff191952ace857a6ffabc90323337719cb97f6e0213904e2186e4214` 时，实际“基金申请种类”下拉框不含 `cash_dividend`，不能把源码/契约绿灯当作 Windows 证据。
- 仅重建本地 debug `foundation-probe` 后，验收 EXE SHA-256 为 `db238f8a4421ce079c6beb5e34a775679cb6ae46abe8d408cdc2d443e0738a54`。构建通过；仅有既有 OpenSSL 静态库 PDB 链接警告和前端单包大于 500 KiB 提示。

## 实际 WebView2 链

1. 在全新 `.runtime/v05cd-p-20260911` 中通过真实基金资料页配置本地 CNY 账户，归档并复选确认 `NF-V05-CASH` 合成声明。
2. 通过真实基金候选页先完成合成基础申购 `20 CNY → 10` 份、成本 `20`，再选择“现金分红（不自动入账）”、填写 `4 CNY`、预览并复选确认；确认原文不含份额或 NAV。
3. Native 读模型确认现金分红候选 `d8aadd71208e0e8b11650585ec05e1ef` 已确认，持仓仍为 `10`、账面成本仍为 `20`，`cash_dividend_entitlement=4`；普通账户数为 `0`。
4. 精确关闭第一个 EXE 后，同根重启并实际点击“离线进入”；Native 和基金候选 DOM 均读回该候选与应收。
5. 通过实际恢复页验证加密备份、复选确认恢复、列出并显式打开工作区 `c99ef231c44e8fb0a5aae9355f1a3108`。只读 DOM 读回候选，候选预览按钮不存在；Native 新 `fund_order_prepare` 请求被“只读”门禁拒绝。

## 证据与清理

- 结构化结果与截图：`.runtime/validation/v05-cash-dividend-cdp-20260911-rerun15/result.json`、`confirmed-cash-dividend.png`、`offline-restart-cash-dividend.png`、`readonly-recovered-cash-dividend.png`。
- 初次恢复脚本在已完成恢复确认后因列表仍在刷新而将两个禁用按钮当作唯一目标；随后只读续跑等待列表启用并显式打开恢复工作区，未创建更多业务候选。该自动化定位失败记录保留为 `failure.json`，不影响最终恢复读回/拒写证据。
- 运行服务和 EXE 都按本轮精确 PID 关闭；17365 与 CDP 9453/9454/9455 无监听，Native 与服务 stderr 均为空。
