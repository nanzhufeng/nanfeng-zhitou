# 手机资产数字、账户、持仓与独立分析交接

2026-10-13，LOCAL ONLY。当前事实以 [PROJECT_STATUS](PROJECT_STATUS.md) 为准；完整 MASTER Active。ROOT 01a08ba0-6c5c-7be1-939c-23b22d970eac只读；本轮唯一writer 01a1343a-b04a-72a0-93b6-10cd2574f36a，sol/medium/never/disabled与本actual turn_context均已核。无commit/push/PR/发布/新worktree。前轮[首页导航交接](MOBILE_UI_CURRENT_HANDOFF_01a13419.md)保持历史，不执行旧已关闭AVD脚本。

## 实际实现与边界

对应MC-14手机资产分层与MC-12/13/18最小闭环；原金融真相源/请求/门禁/精度不变。

- `AssetOverview.tsx`：明确未读取来源；账户卡展示原币、汇总时间、缺口和可访问的精确账户来源入口；分析打开时概览inert，返回恢复焦点。既有owner偏好、范围估算与未知保留。
- `Ledger.tsx` 的 `Figures` 新增可选cards呈现；默认table保持。`AssetPositionsPanel.tsx`选cards，读取原Snapshot精确数量/成本/盈亏，412单列/842双列；没有Number转换或收益重算，也没有新增常驻交易/保存入口。
- `AssetAnalysisPanel.tsx`来源覆盖说明可展开，结果从顶部阅读。返回栏固定，四类与六期限沿旧规则，`useAssetReadingAnchor.ts`按实际返回栏底边选择可见锚点，恢复记录留出顶部空间。个股贡献/基准/风险序列仍未知，不造图。
- `mobile-investment.css`沿暖灰/白卡/橙强调；既有featureReviewCatalog资产条目更新。没有向用户打开网页版或拿旧包冒新设计。

## 检查及精确新包

- 资产Hierarchy/Positions/Analysis：21P/0F/0skip；TS与前端构建通过。`AssetReading.browser.cjs regression` 8项真实浏览器阅读恢复通过，使用既有Playwright运行时；不是Native证据。
- `tests/MobileAssets.browser.mjs`真实生产InvestmentWorkspace和Ledger消费者，transport明确隔离合成。412/842精确长金额、未知估值、无横溢出、港币账户来源下钻、返回焦点、分类/期限保持及没有金融保存或AI生成通过，pageerror0；`mobile-assets-01a1343a/receipt.json`及contact.jpg。卡片长金额自然换行，未改变精度。
- 手机6项最终4P/2F：受改资产旧文案断言改为缺来源明确、无虚构图形或冻结结果，完整组中通过。另两项共享导航存储夹具失败保持，完整日志 `mobile-assets-01a1343a/mobile-six-final.log`；误从repo根运行的环境失败另保留wrong-cwd日志，不当产品红灯。旧107全集不重跑。
- 单次绑定构建36.57s、exit0；源码及monitor稳定，kernel-job完整无自有残留。包SHA-256 `75456281f84fcac5963fc99bf5e6b287df4691b4a1b9951d8d37a8c8737af4a3`，Android Debug issuer `0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3`，不是正式签名交付。绑定收据 `m3-bound-mobile-assets-01a1343a.json`；旧8014包 `mobile-assets-01a1343a-previous.apk`保存。
- 该build与8014的生产清单仅7个受改文件（Overview/Positions/Analysis/Ledger/css/reading-anchor/featureReview）。没有其他生产来源变化；新增浏览器测试及受改手机测试的独立hash见最终收据，清单不冒完整依赖图。

## 原生实际范围与收尾

同原 `NanfengZhitou_Fold_API35` / 5580 / D原userdata / RAM4096 / heap576 / swiftshader / no-snapshot-load/save。新guardian持qemu44608原HANDLE；没有主设备命令或connected*AndroidTest。正常系统PIN仅一次，凭据仅service且未输出；同签install-r保持首次安装时间2026-10-05 05:10:19。

安装前后启动前76个所选files/identity-mobile-v1/no_backup/ordinary目录/shared_prefs/WebView Local Storage哈希逐字一致。初版仅12个目录选集另留service，不冒完整owner基线；76是修正目录覆盖后实采。文件一致不等于8owner新语义授权复验。

原生访客PID3741，842资产未知→分析→个股盈亏/近3月，真实ADB触摸，折412同PID保持选择；外屏触摸其他分类补齐四类，Native Back和返回资产按钮都回资产。CDP只读结构/可见命中点，无CDP点击/focus/setvalue/scroll或认证注入。访客不读取私人树；没有金融保存、AI生成或发布。普通7KV除一个version1/view导航逐字保持；无新零基线。既有SECURE策略保持，本轮未重复黑截图，Native像素未证实。

`m0-preclose-approved-01a1343aassets.json`验证无私人树、弹窗、IME及7KV保护后sync、正常关闭；guardian exec22309 exit0，normalClose/originalHandleTerminal。无已知live自有操作。旧非请求restore11138/42148 UNKNOWN不被覆盖。

最终收据 `mobile-assets-final-01a1343a.json`。Native带合法授权账户读模型的持仓/来源下钻、真实金融资料、ARM、IBKR、正式issuer、全像素和完整MASTER继续欠验；工程/合成浏览器/访客Native分别报告。

## 下一主要页面

ROOT只读已定位OrdinaryWatchlist.tsx顶部常驻4字段表单、列表层次弱；每行onResearch只跳研究页没有证券上下文。下一主线合并改善自选列表阅读/添加管理层次和现有市场工具入口，412/842同任务。证券上下文复用稳定身份及核对映射；普通手填id不得冒Native核验证券。MarketToolRegistry现有6网站及registered opener保留全部URL、真实打开和中文失败反馈；不重造目录，不把Level0工程说明当正常手机UI。

保留全部WIP，branch codex/v00-foundation，HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY，Rollback UNKNOWN。新增本测试/本交接后预期1845 WIP，仍须现场计数；ROOT派唯一续写者，本writer不自建第二writer或扩另一个业务。
