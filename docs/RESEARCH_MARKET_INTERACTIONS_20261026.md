# 研究切换、公司选择与波动事件 — 2026-10-26

## 本轮裁决与实现

- 研究四个同级页统一“研究”顶栏、页签宽高、页面横向边距与顶部起点；同级页保留主导航，估值工作页、机会详情、日志工作页按二级页面隐藏底栏。
- 估值删除独立“切换公司”和“从自选选择公司”。“未选择公司”或当前公司名称是唯一选股入口；打开现有标准弹窗列出当前全部自选，点选立即应用并读取对应估值。旧研究声明中的非自选公司不混入列表。空列表保持禁用空项；失败显示可重试错误，不显示成功提示。原未保存草稿保护保留，不静默丢弃。
- 波动时间范围外框和选项统一圆角胶囊，保留八档与蓝色选中样式。
- 事件开关真正控制标注：当前接入 6 个逐条核对官方来源的历史事件；不是实时或完整新闻流。精确按事件自然日定位，非交易日不吸附到错误交易日；不把时间相邻解释为行情因果。
- 细虚线标注具体日期，44px 点击区放时间轴下方；小于48px间距的事件合并，点开列出全部事件的日期、标题、事实摘要与官方原文。缩放／拖动／期间切换同步筛选；没有已收录事件的区间不绘制占位或提示。
- 弹窗支持关闭、Esc、Android返回与焦点恢复；系统浏览器打开来源，失败可重试。Native opener 仅增加六条精确官方地址，不增加任意网址通配。
- 去掉旧“事件标注暂无已核验数据”占位与均线常驻解释；均线算法说明仍在用户主动打开的技术指标弹窗内。

## 验证

- `ResearchShellCompanyPicker.browser.mjs`：413×947、814×898、1280×900、320×740 四种尺寸通过。实际 InvestmentWorkspace 的四页页签矩形逐项一致；估值、日志深入页面隐藏底栏且返回恢复。隔离 ValuationPanel 验证只列自选、点击直接请求、响应范围不符拒收、重试、空列表与取消焦点。
- `VolatilityHistory.browser.mjs`：内屏／外屏、单源缺失／双源失败共4场景通过；使用冻结官方 Cboe CSV。事件筛选、聚合、真实日期、来源调用和失败重试、精确Native白名单通过；原查点、手柄、平移、双指缩放、SMA、填充、分位与大字体回归通过。
- `VolatilityHistory.contract.mjs`：9过0败。
- `BottomNavigation.browser.mjs`：2种尺寸通过；原首页、市场、自选、研究、资产及个股详情／管理／搜索返回保持正确。
- 浏览器视觉检查仅代表对应逻辑尺寸；未做真机内外屏、系统返回和TalkBack验收，未读取或改动真实金融资料。

证据：`.runtime/research-market-ui/research-picker-verification.json`、`.runtime/volatility-ui/browser-verification.json`、`.runtime/bottom-navigation/browser.json`。最终正式包以 `.runtime/research-market-ui/package-verification.json` 为准。

正式包：`C:\Users\Administrator\Documents\软件开发\nanfeng-zhitou\artifacts\android\南枫智投-Android-arm64-v8a-92b314a14793.apk`；SHA-256 `92b314a1479351fbe354b7739c681bb73d11fa92cdd8ba8530849d9b86bcdc3b`。固定证书、不可调试、16KB对齐及同版前端／Native核验通过；未安装。
