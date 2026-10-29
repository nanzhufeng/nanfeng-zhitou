# 手机自选与首页来源闭环 · 2026-10-05

本增量对应MC-09/13/14/18。真实来源设备、完整产品与正式交付未完成；保留所有原WIP。

- 底部自选独立路由watchlist，机会观察保持原职责，头像原11模块不增删。
- 证券身份复用Ledger目录；identity_watchlist拥有关注关系，catalog/instrument/listing明确。迁移64追加历史，版本冲突停止，重复相同选择不追加；不联网或建立估值/观察任务。
- watchlist_view/watchlist_set通过原身份Finance权限入口，原生隐藏财务内容时拒绝读写，恢复库只读；前端未完成账务草稿时禁止修改自选。
- 当前读取回执校验版本、身份、时间、重复项。保存回执缺失/丢失时不报告成功，先刷新；旧身份延迟回包不覆盖新身份。
- 首页与自选共用读取模型；首页市场线索来自market_insight_list，AI状态来自ai_view（候选/本地合成不等于正式判断）。原HomeDuePanel聚合真实待办替代重复未知事件占位。行情/VIX/VXN与买点来源仍未接通。
- identity_watch审计包含自选历史，主库指纹和恢复审计共用；备份/旧恢复接口也纳入此审计。设置功能审阅增加自选条目和可持久化选择。

## 验证

- Node2048MiB串行：SecuritiesWatchlist交互7/7；HomeDuePanel10/10；MobileInvestment6/6；InvestmentWorkspace合同11/11。测试含同代码不同市场、回执丢失、跨身份旧回包/来源拒绝、未知与已读空值区分。
- 固定D盘：storage identity_workspace_contract筛选securities_watchlist 1/1，覆盖重开、身份隔离、冲突/幂等、加密备份恢复和恢复库禁止修改；native securities_watchlist_native 1/1，覆盖访问凭据/隐私/恢复只读。首次默认测试栈溢出后使用项目既有32MiB独立夹具线程通过，不改变产品栈/Node配置。
- pnpm check/build通过；Native cargo check --lib --locked通过（既有26警告），Native定向测试15既有警告。未全平台回归。
- 无头隔离合成页面：390×844与840×780，底部自选→搜索→加入→首页摘要→返回移出通过；无横向溢出/侧栏/pageerror，输入44px触控、长名称/长URL可换行。Browser插件未提供，使用现有Playwright，不打开可见窗口或外部网站。初始夹具HTML缺charset导致中文路径404，已修正；不是产品缺陷。
- 收据/截图/runner：`.runtime/watchlist-ui-qa/receipt.json`、同目录outer/inner-watchlist.png、`.runtime/watchlist-ui-qa.mjs`；后台Vite与无头浏览器已finally关闭。源码夹具`.runtime/watchlist-ui-fixture.tsx`只在隔离QA用。
- 日志：`.runtime/watchlist-storage-tests.log`、`.runtime/watchlist-native-tests.log`、`.runtime/watchlist-native-check.log`、`.runtime/watchlist-frontend-build.log`。前端截图不证明原生/Android设备/正式包。

## 下一主要成果

资产持仓和可靠独立分析序列：先读AssetOverview/CurrencySummaryPanel/既有summary、portfolio_return_history等读取协议，复用已冻结、可核验口径，禁止把单次快照伪造历史/价格曲线。再持续完成MC-14 M0–M5及MC-15全部G01–G24缺层。真实行情/IBKR/Android平台/设备与正式APK/EXE仍待验，不停止其他安全工作。
