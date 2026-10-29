# 手机首页、导航与设置增量交接

2026-10-13，LOCAL ONLY。当前事实见 [PROJECT_STATUS](PROJECT_STATUS.md)，完整 MASTER Active。ROOT 01a08ba0-6c5c-7be1-939c-23b22d970eac 只读；writer 01a13419-966a-7513-b03f-a7d701dc345f，sol/medium/never/disabled 已核。无 commit/push/PR/发布。

## 本轮真实成果

生产 `MobileHome.tsx` 加入紧凑今日概览、白色市场卡片、普通关注证券行与明确空态；关注行进入自选列表，不代表已实现同证券详情。首页无总资产、价格、金额或模拟曲线；行情仍待接入。`mobile-investment.css` 覆盖旧全局 section 的整块白底与间距，412 单列、842 两列，同五底不变。

`PersonalMenu.tsx` 的全部功能/设置并列，原11模块保留；切换全部功能后关闭失去头像焦点的缺陷已获浏览器红灯并修复。`InvestmentWorkspace.tsx` 设置分组定位复用既有组件，不卸载编辑器；访客也有隐私与 AI 能力说明，私人偏好与系统资产保护沿原所有者。既有 `featureReviewCatalog.ts` 条目已同步建议入口，条目内“新包未验”是构建前阶段文字；包内运行证据以本次收据为准，不为更新动态描述再重建。

## 当前包与验证范围

- `.runtime/android-identity-qa/m3-bound-mobile-workbench-01a13419.json`：完整单次 x86 QA 构建 39.69s、exit0；源码/监控稳定、APK/SO精确、kernel-job 无残留。APK `8014d8e362cdd4ceb039644a2ee23bcc89e754160aa06d416594183ada57e733`，Android Debug issuer `0f89bc92…`，不是正式发行。当前生成路径 `apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk`；旧 c42e 原包与收据保留。
- `tests/MobileWorkbench.browser.mjs` 是生产 guest Workspace 的浏览器入口，包含 main 的基础样式，不是平行产品壳；412/842 无横溢出、白卡、同五底、全部11项、Esc焦点返回、五个设置目标/关于返回通过，零 pageerror。收据 `mobile-workbench-01a13419/receipt.json`；TS通过。
- 原手机6项组最后3P/3F；两项因同一 happy-dom 导航存储沿前案例保留而失败，独立当前公开路径2P/0F；导航/全部功能/草稿挂载选定3P/0F。另一个资产分析旧文案断言仍红，未改，不能称整组/整仓全绿。旧107相邻红灯未重跑。
- 新包同签名 `adb install -r` 到原 AVD；firstInstallTime 保持。启动前65个所选文件哈希逐字一致（加密所有者、普通资料、WebView Local Storage），不等于其他7owner新的语义授权验收。访客 PID3367，842首页/菜单全部11项/设置 AI 分组真实触摸/首页返回，折至412同PID，外屏头像菜单用 Android Back 关闭。AI组焦点未单独采集；浏览器已核具体目标。
- 7KV 对照原8字段重建检查点，仅一个 version1/view 导航变化，其余逐字一致；无金融/业务保存、AI或发布。CDP只读，输入由ADB执行；保护原资料，不造新零基线。
- 原生 `screencap` 黑屏，实际窗口 SECURE；未修改安全策略。原生像素视觉 **未证实**，浏览器截图不充当原生像素证据。多显示器未绑定采集保留为失败，显示0绑定后仍黑，不继续循环截图。

## 安全终态与下一项

原 `NanfengZhitou_Fold_API35` / 5580 / D原userdata、RAM4096/heap576/swiftshader/no-snapshot-load/save。新guardian持qemu44168原HANDLE；preclose访客无私人树、弹窗或IME，7KV保护后 sync+正常关闭，`normalClose=true/originalHandleTerminal=true`，exec84665 exit0。旧restore非请求退出 UNKNOWN保持，不被本次覆盖。最终总收据 `.runtime/android-identity-qa/mobile-ui-final-01a13419.json`。

下一主成果沿 **已有** `AssetOverview.tsx`、`AssetPositionsPanel`、`AssetVisualizations` 与 `AssetAnalysisPanel`，完善手机资产数字/账户/持仓层次及独立分析下钻、412/842适配。已有数字与分析分离和四类/时间范围基础，不重新造同功能，不改金融计算装饰 UI；范围资产估算不冒完整个人总资产，缺价/FX保持未知。

旧M2退出Native、原报告/UTC/选区/实际附件/完整保存、publication unknown/问题/日志、ARM/真实IBKR/正式issuer与全M0–M5/G01–24缺层见 [历史M2收口](M2_SELECT_DEVICE_CURRENT_HANDOFF_01a133a4.md)。不重跑旧research驱动或107全集、不复建8014来刷验证；无已知自有活跃操作。保持全部WIP，branch `codex/v00-foundation`，HEAD `53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY`，Rollback UNKNOWN；不创建第二writer。
