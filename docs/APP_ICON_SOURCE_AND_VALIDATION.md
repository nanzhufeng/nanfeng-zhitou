# 南枫智投图标原件与验收

## 2026-10-21 用户明确修订：Android主体放大25%

本修订仅覆盖旧“不得改变主体比例”对Android API26+前景展示的约束。原始PNG和分层PNG像素不改；drawable与drawable-v24前景wrapper四边inset=-12.5%，计算显示尺寸1.25倍，导出脚本同步保留。资源/Manifest/adaptive静态审计通过，QA包已包含；legacy PNG、桌面图标未改变，OPPO启动器实际观感仍待核对。证据见.runtime/public-market-20261021/launcher-foreground-125.json，不能冒称全部平台/真机完成。

## 锁定来源（2026-09-10，ADR094）

用户指定 `C:/Users/Administrator/Pictures/QQ图片20260910205107.png`。永久原件为 [app-icon-original.png](../assets/brand/app-icon-original.png)，1254×1254 RGB、无透明通道，SHA-256 `ad3d855805b5128207276e03b27ebc4f2757fbfab30f229d7cf2eb70d556f37f`。橙色完整方形背景、白猫头鹰、金单片镜与走势图、原有留白和阴影均属于原稿，不裁剪、改色、重绘或任意改变主体占画布比例。本次只锁定产品图标视觉，不改变信息架构、金融逻辑或其他页面设计。原始 Bible 未修改。

## 资源与复现

[export_app_icon.py](../scripts/export_app_icon.py) 从该原件直接生成，每个尺寸独立采样。使用带 Pillow 的开发 Python 执行；没有新运行时依赖。

- `apps/desktop-mobile/src-tauri/icons/`：14个PNG、10尺寸ICO（16/20/24/32/40/48/64/96/128/256），以及ICNS。保持原画布比例、完整背景，不加白黑底或外框。现行 tauri.conf.json 图标引用均落到更新文件。
- `build.rs` 明确声明 `icons/icon.ico` 的 rerun-if-changed，使Windows资源随ICO变更重生成。首次关联图标提取仍显示旧Tauri图标；补齐依赖并重建后，直接从最终EXE提取大小图标均通过原图对照。不通过清空共享构建目录修复。
- Android Manifest 同时绑定 icon 与 roundIcon，五种密度的legacy/round/foreground均更新；两个anydpi-v26 XML引用同一对背景/前景，兼容drawable/v24引用无旧默认矢量图。
- Android原件为扁平RGB，无法声称恢复猫头鹰后方不可见纹理。资源采用原图像素分区：前景保留主体及宽幅原背景边距，背景隐藏区沿原行边缘延展；静态重合后原图像素完全还原。108dp画布/72dp名义视口只补偿平台包装比例。每个输出尺寸先从原件采样，再分层；不从较小衍生图放大。

## 已验证与未验证

`.runtime/validation/app-icon/`：全部Windows PNG/ICO与直接原图采样逐像素一致；最终EXE直接提取的32×32和16×16图标逐像素一致。Android标准视口合成与原件等比例采样逐像素一致，官方技能静态脚本确认Manifest、两个adaptive XML及所有声明图层存在。

最终固定EXE构建通过，SHA-256 `9b3d30d547c77e502ca1acd4705ed285e72fb00cc9ba95df4bb4dcdae80028bf`。真实Windows窗口 `南枫智投 · 工程验证` 已启动、响应并显示猫头鹰标题栏图标；原件/标题栏/EXE大小图标等尺寸联系表已审阅。`windows-native-final.capture.jpg` 是工具原始JPEG截图，PNG是格式转换；截图压缩使16px图标与原件有像素差，因此实际截图只作视觉对照，不能把它写成逐像素无损证据。逐像素结论仅针对资源和EXE直接提取结果。验收窗口已退出。

本轮未构建/安装Windows安装包，未验证开始菜单、已固定任务栏快捷方式或Explorer缓存；ICNS只有资源导出，无macOS实机；Android仅资源与静态检查，无APK/设备部署、无OPPO或其他启动器实机，遮罩与动效仍待验证。没有清理图标缓存、安装软件、发布或触碰正式数据。

564源文件与图标/导出器指纹 `fa8f9c6dd4afbfc5a4444e4dfc781b40e330ccf935d88cffe8d9314080b75397`，其中包含永久原件与导出脚本；53原始Bible文件原字节保持。最终提交/工作区/EXE/交接由final-binding.json绑定。回滚只需从前一提交 `f9a664e` 恢复图标相关资源并重建，不回退M39数据库。

图标是新增已授权小增量，不替代MASTER目标；后续继续完整总收益计算。
