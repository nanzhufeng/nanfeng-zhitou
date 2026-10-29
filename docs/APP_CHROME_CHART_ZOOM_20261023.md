# 全局顶部与图表缩放实施核查 — 2026-10-23

本轮依据本人最新截图和明确要求：顶部完整白底，状态栏黑色文字/图标，适用于所有App页面；放大只针对走势图。属于MC-19界面增量，沿既有原生窗口/安全区与公开行情组件实施，不新增业务写者或常驻导航。原波动环境、入口删除和搜索修改全部保留。

## 实现

- `MainActivity.kt`统一浅色状态栏样式及白色窗口、内容父容器和WebView背景；恢复前台、配置变化、重获焦点时恢复深色状态栏图标。日夜两份主题均明确白底与浅色状态栏标志，关闭系统强制深色。原WebView安全区/键盘避让算法及返回、锁定逻辑不变，不新增CSS顶部垫高或伪状态栏。
- WebView关闭整页缩放和缩放按钮；根触摸规则保留横/纵向滚动，不启用页面双指缩放。系统`configuration.fontScale`→`textZoom`保持；没有设置`user-scalable=no`或限制浏览器键盘缩放。
- `StockOverviewView.tsx`复用`useChartViewport.ts`和局部CSS：双指缩放图窗、横拖平移、按可见OHLC调整纵轴和日期，放大后出现重置；周期/时段改变恢复全图。支持键盘加减、方向键、0/Home及图内Ctrl/Meta滚轮；图内纵向手势仍滚动页面。重置按钮不被父级指针捕获吞掉。
- `featureReviewCatalog.ts`在既有“界面与图标”项记录本轮行为；未新增常驻按键。

## 最小充分验证

| 验证面 | 结果与边界 |
| --- | --- |
| 实际个股图与共享布局，隔离OHLC | `StockChartViewport.browser.mjs`内屏814×898、外屏413×947两场景通过。CDP真实触摸输入验证双指图窗缩小、蜡烛数量减少、横拖、重置、切换周期复位；App视口缩放比仍1、标题/报价/底部导航几何和字体保持，图外双指不放大、图内纵向可滚动。两张实际组件图已分别查看。 |
| 相邻波动环境 | `VolatilityHistory.browser.mjs`4过/0败，包含原图内手势，未被全局触摸规则破坏。 |
| TypeScript/Vite | 通过；保留原大于500kB分块提示。 |
| Android源码/资源 | 复用项目ASCII临时构建盘符、既有Gradle缓存和JVM socket目录，离线`:app:compileArm64DebugKotlin :app:processArm64DebugResources`通过，跳过Rust构建；48任务（11执行/37最新）。仅编译检查，没有执行assemble、打包、签名或设备操作。 |
| 正式发行与真机 | 未验证。直接Release编译因当前进程未载入正式签名配置而被既有门禁拒绝，没有修改门禁/签名身份。实际手机状态栏颜色、系统模式、内外屏安全区及生命周期视觉仍需后续获授权的正式包覆盖验收。 |

浏览器逻辑视口不等于Find N5实际WebView安全区。未使用模拟状态栏或页面截图冒充原生状态栏验证。无安装、卸载、清数据、真实账户/金融资料或外部发布操作；未运行任何connected Android测试。

## 证据与回滚

`.runtime/app-chrome-chart/verification.json`汇总本轮源码SHA与分层结果；`browser-verification.json`保存两屏手势收据，`kotlin-compile-debug.log`为通过日志，`kotlin-compile.log`为Release签名门禁拒绝日志，`vite-build.log`为构建日志。修改前备份在同目录`backup/`；只对比或恢复本轮文件对应片段，保留其他WIP。全局编译别名盘符已按所有权回收。

当前源码入口仍为根目录`启动当前源码界面.bat`，可查看前端修改；浏览器入口不提供Android原生状态栏或真实原生服务验收证明。
