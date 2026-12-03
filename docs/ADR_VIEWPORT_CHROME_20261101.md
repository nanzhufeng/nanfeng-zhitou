# Android 顶部安全区与共享栏所有权

对应 MC-19。用户报告研究栏与安卓状态栏重叠，要求全应用检查并统一架构。

## 原因

研究四个同级页面的 CSS 直接重写顶栏高度和上间距，覆盖共享安全区；原生 WebView 又由页面/皮肤选择是否顶边延伸，跨页面切换存在异步几何切换。固定全屏页和锚定弹层还各用窗口 0 坐标，不能统一避开状态栏/刘海。

## 单一合同

- Android 只测量当前父窗口尚未消费的系统边缘；保持同一个顶边绘制画布，原生仅消费侧边、底部/IME。顶部像素按当前 density 转 CSS 值，通过只读 cosmetic bridge 发布，不依赖页面/皮肤。
- `--native-header-top` 是原生实测值；`--workspace-safe-top` 是布局语义值。`workspace-chrome.css` 的 `data-chrome-layout="safe-viewport"` 根壳只消费一次顶部安全区，将滚动内容裁在安全区以下。主栏、二级标题不重复加状态栏高度。
- 安全区尚未取得时不绘制交互内容；首次测量、尺寸/配置变化和前台恢复重读。原生 inset 事件先同步发布 CSS，再让导航及弹层消费者重算，不能先用旧值布局。
- 主栏几何归共享 chrome；研究可声明密度令牌，页面 CSS 不写顶栏高度/上间距。旧独立原型的几何规则必须排除 `data-topbar-kind`。普通页面标题居中且为右侧两个图标对称留位；资产账号标题沿用户确认保持左侧。
- 状态栏区与 sticky 栏用同一皮肤画布令牌/图案尺寸/裁切原点；内容滚动时标题背板保持不透明，不把正文透到标题下。图案仅用于已打开的资产页；普通研究/市场/自选页面和资产入口保持既有连续白底，避免顶部图案与白色正文产生硬边。
- 固定全屏消费者声明 `data-viewport-surface="page"`：个人中心、自选管理（含加载分支）、资产分析、基金收益订单来源。其 top/height 归共享壳，不自行重复 padding。
- `safeViewportBounds()` 统一锚定菜单/ResearchSelect/研究筛选的可用区域，包含 visualViewport 和实际顶部安全区；常规弹窗也限定在安全区以下。窗口变化继续保留原表单、焦点、返回和身份/数据 scope。

## 回归与边界

`pnpm --filter @nanfeng/desktop-mobile test:workspace-chrome` 包含 CSS 所有权门禁、主/二级页面与滚动/字体/六皮肤检查、固定页和弹层检查；Chrome/Playwright 路径可由 `CHROME_BIN` / `PLAYWRIGHT_PACKAGE` 指定。原生几何另用 `scripts/verify-android-viewport-insets.py`，MainActivity 用普通正式构建验证。

本轮具体收据、模拟器/真机边界和候选版本由 PROJECT_STATUS.md 及 `.runtime/mac-continuation/viewport-chrome-20261101/` 维护；不把浏览器模拟 inset 当成真实设备验收，不改金融数据、认证或迁移版本。
