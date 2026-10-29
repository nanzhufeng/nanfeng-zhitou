# 波动环境界面实施与验收 — 2026-10-23

> 2026-10-26 更新：事件开关已接通6条核验历史事件、范围筛选、密集合并与原文弹窗；旧文禁用事件说明仅为历史。当前实现与验收见 [研究与市场交互](RESEARCH_MARKET_INTERACTIONS_20261026.md)。

## 本轮范围与最新裁决

入口为市场 → 波动环境。以本轮附件《南枫智投｜VIX / VXN 隐含波动率模块改版实施说明》及上传竖图为结构依据，完成现有共享前端的纵向八区块。对应总控 MC-12/13/19；公开行情适配层拥有原始序列，`volatilityHistory.ts` 集中处理展示统计，不触碰资产账本。

用户随后明确的调整优先于附件：

- 随后删除市场“概览”“宏观与风险”两个入口，只保留“波动环境／事件／观察与信息源”；同时移除两页挂载及市场概览指数轮询，聚焦差异化研究。其他入口与来源目录不扩大删除。
- 删除 1D、1W，周期为 `1M / 3M / 6M / 1Y / 3Y / 5Y / 10Y / 全部`；默认蓝色 5Y。
- VXN 从紫色改为柔和暖橙 `#d88727`；VIX 保持青绿 `#0d9488`。主线、小图、图例、查点圆点及提示框色标一致。
- 同时覆盖 Find N5 内外屏；保留纵向结构，不另改为横向终端。
- 图表整圈蓝框原为键盘焦点，不是选区。现改为底部轻提示，保留键盘操作。
- 当前聊天 high 与旧主线 medium 的差异已经用户明确授权本次继续；不修改其他聊天设置。

本轮为本地未提交实现。HEAD `53fa319892676a462533cde44be0b2b1c0b68fde`、分支 `codex/v00-foundation`；相关既有源文件多数处于未跟踪状态，不能用 HEAD 冒充包含本轮代码。未提交、推送、发布、安装或操作主设备。

## 八区块与实际行为

| 区块 | 已落实与验收 |
|---|---|
| 标题／状态／更新 | 固定标题、说明入口、日收盘状态、真实交易日；加载、部分缺失、双源失败、缓存与待更新分别呈现 |
| VIX／VXN 双卡 | 双卡并排，大值两位小数，前一有效交易日的点数与百分比；真实最近40个记录生成小图，缺值断开 |
| 周期 | 最新批准的八档，默认蓝色5Y；按最新有效行情日期的日历月／年回溯，所有周期在完整历史中筛选 |
| 图例 | 青绿／暖橙对应一致；可隐藏单条线，禁止同时隐藏两条，统计不受曲线隐藏影响 |
| 历史主图 | 原始日期双线、自动Y轴、淡网格、日期轴、默认浅青绿面积；缺值断开、不插值、不补零；保留极值抽稀只用于绘图 |
| 历史导航器 | 全共同覆盖历史，双手柄调整与选区平移；主图横移／缩放和导航器双向同步；帧合并更新、边界夹紧、最小查询宽度 |
| 显示控件 | 面积开、事件开但明确禁用、SMA关；技术指标可打开、配置SMA20并关闭，焦点恢复 |
| 四张统计卡 | 同日差值、相对差值、独立3年／5年经验分位；内屏四卡一排，窄屏2×2，更窄时再降列；窗口／样本数可展开核对 |

事件来源尚未核验，因此不绘制事件，不以空响应伪装功能可用。禁用项的可见说明与技术指标说明均保留。这是附件允许的能力边界，不伪造事件日期。

## 数据源、时间与计算核对

继续复用现有固定 Cboe 官方 CSV 地址及 `public_market_request` 传输；不新增供应商、密钥或服务，不修改 Rust／Android 网络接口。请求仍使用原生已支持的 `5y` 参数；实际响应本来就是全历史 CSV，本轮移除前端最近1400行的截断，并额外保留原始 `dailyHistory`。旧 `series` 字段仍提供所请求期间，其他行情消费者兼容。

- 官方来源：[VIX历史入口](https://www.cboe.com/tradable-products/vix/vix-historical-data)、[VIX CSV](https://cdn-api.cboe.com/api/global/us_indices/daily_prices/VIX_History.csv)、[VXN CSV](https://cdn-api.cboe.com/api/global/us_indices/daily_prices/VXN_History.csv)。这是日收盘，不是实时。
- 本次读取：VIX 9300条，始于1990-01-02；VXN 4306条，始于2009-09-14。共同覆盖从2009-09-14开始，足够显示10Y／全部。各日缺失仍分别保留。
- `tradingDate` 为源交易日，`frequency=daily_close`；源文件没有精确报价／发布时间，界面明确写未知。内部午夜时间仅作日历定位，不作为报价时刻显示。
- App同步时间为 `fetchedMs`，在说明中独立展示；时间显示使用 `America/New_York` 的 Intl 时区换算，自动处理夏令时。日期不做北京时间机械减12小时。
- 校验日期、有效正值、排序、重复交易日及未来日期；空白／`.` 收盘保留 null；错误格式或冲突重复明确拒绝。均线使用有效观测，查点对缺值显示 `—`。
- 最新有效日确定报价；尾部双源均缺失的记录不把查询终点推到无行情日期。两项最新报价日期不同，前两张比较卡显示待同步；历史分位以最新共同交易日为截止。
- 变化及统计先用原始数值计算，最后舍入。均线是20个有效交易日的简单平均，样本不足20不画。
- 经验分位为 `count(有效日收盘 ≤ 截止日值) / 有效样本数 × 100%`。3年／5年各指标独立计算；最低600／1000个样本且覆盖窗口起点附近14日，否则不显示百分比。窗口与样本数可查看，样本不混合。

本次官方数据与图示独立核对：

| 项目 | 本次实际结果 |
|---|---|
| 最新共同交易日 | 2026-10-22 |
| VIX／前收／变化 | 19.03／16.68／+2.35（+14.09%） |
| VXN／前收／变化 | 28.72／24.42／+4.30（+17.61%） |
| 当前差值／相对差值 | 9.69指数点／+50.9% |
| 三年分位／样本 | VIX 77.5484%／775，VXN 94.2895%／753 |
| 五年分位／样本 | VIX 60.9472%／1288，VXN 81.6879%／1256 |
| 2024-08-05原始日值 | VIX 38.57，VXN 35.10；与截图占位值不同，使用源记录 |

独立 Python CSV／Decimal 复算日变化、分位和样本数通过。数据文件哈希、计算结果及核对标记见 `.runtime/volatility-ui/public-data-verification.json`；不把一次公开HTTPS下载说成新安装Android包已实测网络。

## 精确交互、状态与适配

- 鼠标悬停／点击查点；触屏长按350ms后拖动查点；读原始日记录，不读抽稀点。目标日期没有记录时吸附不晚于目标日的记录，并展示真实日期及吸附提示。单源缺失不借用邻日值。
- Tooltip 左右夹紧，纵向避让手指；选中点用固定屏幕大小圆点，不因SVG纵横缩放变为细椭圆。
- 触屏水平拖动平移、双指缩放；鼠标Shift拖动平移、Ctrl／Command滚轮缩放；主图变化反向更新导航器。
- 主图方向键逐日查点，Home／End到两端，＋／−缩放，Shift＋方向键平移；导航器滑块支持键盘、日期读数、最小区间及不可交叉。
- 长按拖动不会滚动页面；短竖滑仍交给页面。交互不重建页面、不回到顶部。
- 技术指标弹层纯白实体、响应内容尺寸、Tab循环、Esc／外部关闭／Android Back、回到触发按钮。开关有真实checked／disabled语义。
- 周期、查点配置与曲线显隐在窗口宽度改变或来源页返回时保留。没有日／周按钮，不伪造日内走势。
- Error／Stale保留最近成功数据及日期，显式重试；单源失败仅保留其余真实指标，双源失败显示空值，加载时不闪现示例数字。
- 已同步设置“功能审阅”，复用市场 → 波动环境，不增加常驻导航入口。

## 本轮实际验证与边界

| 层级 | 结果 | 证据／范围 |
|---|---|---|
| 核心行为 | PASS | `node --max-old-space-size=2048 --experimental-strip-types --test src/VolatilityHistory.contract.mjs`，9过／0败／0跳过 |
| 原Cboe适配回归 | PASS | `src/CboeMarket.contract.mjs`，原日收盘／身份／非法数值／不支持日内门禁保持 |
| 原公共行情回归 | PASS | `src/publicMarket.contract.mjs`，证券身份、报价、历史缺值与来源单位保持 |
| 功能审阅组件 | PASS | `src/FeatureReviewAccess.interaction.mjs`，2过／0败／0跳过 |
| 内外屏实际组件 | PASS | `src/VolatilityHistory.browser.mjs`，4个场景：内屏、外屏、单源缺失、双源失败；0页面异常 |
| 日期／手势 | PASS | 两屏均覆盖双手柄、选区平移、主图缩放／平移、实际触屏长按、双指缩放、原始历史日期读取及双向同步 |
| 统计／状态／返回 | PASS | 填充、SMA20、图例不全隐藏、技术指标焦点、来源返回、缓存与显式重试、同日比较／样本口径 |
| 字体／宽度 | PASS（浏览器） | 814×898内屏、413×947外屏；320宽分屏与放大控件文字无横向溢出；改变宽度保留所选期间 |
| TypeScript／Vite | PASS | `tsc --noEmit`及`vite build`；Vite保留当前整包>500kB的分包建议，不扩张本轮重构 |
| 公开数据独立复算 | PASS | 原始Cboe CSV＋独立Python Decimal；不使用图示数字当行情 |
| 旧公共功能审阅旅程 | FAIL，已确认原状 | `PublicFeatureReview.interaction.mjs`两项都找不到已移除的“打开个人中心”；用修改前备份模块做一次隔离对照，原状同样2败。本轮未改该导航；不以其他测试通过掩盖此失败 |
| Android／Windows Native | NOT RUN | 本轮无原生代码改动，未重建安装包、未安装；不等同于手机正式包验收 |
| 真机及安全区 | NOT RUN | 未连接或操作OPPO；442dpi／font scale 1.0仅用于推导浏览器逻辑视口，物理系统栏／字体／内外屏切换仍待真机核对 |
| 旋转与生命周期全矩阵 | PARTIAL | 浏览器宽度切换／分屏通过；设备旋转、后台恢复、辅助技术完整验证未做 |

浏览器测试使用实际 `MarketWorkspace`／组件及本次捕获的官方 CSV，经隔离传输注入；拒绝私人／写入命令。此层验证与真实行情HTTPS下载分开，不伪装成原生IPC、正式安装或真实券商连接。

删除两个市场入口后再次通过TypeScript、Vite及内/外屏4场景回归；额外断言仅保留三入口、两旧页不挂载。当前入口调整的源码哈希为 `.runtime/volatility-ui/navigation-source-hashes.json`，日志为 `navigation-browser.log`／`navigation-build.log`；较早的 `source-hashes.json` 保留上批历史。

完整日志及汇总为 `.runtime/volatility-ui/checks.json`、`final-checks.json`、`browser-verification.json`；源码哈希为 `source-hashes.json`。视觉先看 `contact-sheet.jpg`，再对疑点读原图；两屏原尺寸证据为 `inner.png`／`outer.png`，底部统计滚动可达性为 `inner-statistics.png`／`outer-statistics.png`；最终联系表为 `contact-sheet-final.jpg`。两屏滚到末尾后，四统计均可显示在底栏上方。这些是内部QA证据，不额外导出为产品图片。

## 修改位置、启动与回滚

- `apps/desktop-mobile/src/VolatilityPanel.tsx`、`volatility-panel.css`：八区块、响应布局、交互及诚实状态。
- `volatilityHistory.ts`：日历窗口、独立统计、SMA、缺值对齐、原始查点及绘图抽稀。
- `publicMarket.ts`：复用Cboe解析，保留完整日历史／明确日期语义；无新凭据或数据存储迁移。
- `MarketPageView.tsx`、`MarketWorkspace.tsx`：原市场入口接入完整历史组件；仍复用来源返回链。
- `MarketSourcesView.tsx`：来源页不展示虚构午夜报价时间，更新分位说明。
- `featureReviewCatalog.ts`、`featureReviewBrowse.ts`：新功能审阅与归属。
- `design/market.tsx`：改为当前真实组件；浏览器没有原生传输时显示不可用状态，不沿用旧虚构预览曲线。
- `VolatilityHistory.contract.mjs`、`VolatilityHistory.browser.mjs`：本轮行为验证。

当前源码启动复用项目根 `启动当前源码界面.bat`，实际调用 `scripts/start-ui-development.ps1`，指向当前项目Vite，不自动安装依赖、不复用未知1420端口服务。该浏览器入口不能提供原生行情或私人资产能力；完整公开行情在原生App连接中运行。

本轮修改前源文件备份位于 `.runtime/volatility-ui/backup`，是少量源码快照，不是编译缓存副本。回滚应先与当前文件逐项比对，仅撤销本轮改动；不得直接覆盖后续WIP或reset整个仓库。新组件与测试仅在确认没有后续依赖后移除。正式包、真实数据和密钥未改变。

## 用户追加询问：盈透隐含波动率API

用户询问价值与个人开发支持，尚未要求本轮接入。官方[TWS历史数据](https://www.interactivebrokers.com/docs/tws-api/doc/md/historical-bars)支持 `OPTION_IMPLIED_VOLATILITY`（股票／ETF／指数）；该数据口径不能直接替代Cboe VIX/VXN指数本身。当前页面已经从官方CSV读取原始数据并计算，并非仅展示图片。

建议当前环境页保留Cboe，盈透优先作为以后个股／ETF隐含波动率的可选来源评估。TWS API需要[TWS／IB Gateway](https://www.interactivebrokers.com/docs/tws-api/doc/trader-workstation-and-ib-gateway/download-tws-or-ib-gateway)及相应行情权限；现有Flex报表Token不能直接替代行情连接。本轮没有切换数据源、订阅服务、安装Gateway或触碰账户；账号资格、订阅与具体标的历史覆盖仍未实测。
