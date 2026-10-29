# M3 单月八对象来源审阅接续（2026-10-09）

本轮唯一业务 owner `01a11f22-1eb2-7db0-9c5f-8d76d4ec049a`，ROOT 只读，前 ef6 已完成。完整 MASTER MC00–18 / 11模块 / G01–24 / M0–M5 / MC17 与完整 M3 后 M4 保持。ROOT 已独立核验诊断并移交业务权；未改安全配置或真实数据，不 self-fork、不消息 ROOT。当前阶段收口，后续 owner 由 ROOT 独立核验派发。

## 本轮用户结果及实际证据

对应 MC14.6/14.7/14.9、12/13/18。现有 Core/Storage/原 Native 已能从不可变 Raw 归档完整 Trade/Position/CashFlow/Dividend/Fee/Interest/CorporateAction/NAVSnapshot；原 UI 主要只显示八项计数，公司行为及 NAV 等具体值不便本人核对。本轮只补原 `BrokerMonthParsedSource` 内的只读审阅，不另建账本、parser 或金融算法。

- 新 `BrokerMonthSourceAudit`：八类来源可展开，每类最多同时显示20行，有更多记录才出现页选择；换 Raw 后撤下旧视图并重置页。保留原币、原小数位与正负号，缺项显示“未提供”，跨账户或数值类型错误显示未知。合法可选证券标识 null 不导致整条金额消失。公司行为不推比例/权益，NAV 不校准余额，负普通股息不绕原权益、更正及确认链；PIL 保持独立说明。仅来源审阅，无新增金融写按钮或常驻导航。布局复用原白卡/详情样式，窄屏单列、宽屏按可用宽度排列；未做设备视觉验收。
- 原设置功能审阅新增该低频入口项，说明保留理由和未确认账务边界。
- 原组件缺来源行审阅的独立 red：`m3-standard-ui-01a11f22-red.json`，2个实际行为失败。最小实现后原6项 green；可选证券标识误判再独立 red，修正后最终原脚本 **8pass/0fail**，含有界分页/Raw切换、可选合法null、foreign-account及numeric-type拒绝。每个 Node2048，串行，无内存/超时重试。
- 原 Native 合同进程完整执行八对象、Raw/元数据保真、未勾/取消、Trade/Fee确认、冷读和只读恢复等既有断言。只加测试环境可选私有 fixture 输出，未改 Native 生产操作：`m3-final-source-standard-native-probe-01a11f22.json` complete/sourceStable，22.78秒/min6329761792B，固定Dtarget/jobs1。完整DTO仅 `service/m3-standard-native-01a11f22.json`；Raw/parsed/hash绑定、八类均非空、来源解析前后金融整对象仅外层as_of排除后精确。
- `m3-standard-ui-01a11f22-native-green.json` 原组件消费上述**实际 Native 全输出**，不是靠手写DTO冒完整链；UI桥仍模拟，不称手机IPC。最终 tsc `m3-standard-ui-01a11f22-types.json` exit0。输入全部当前核对，汇总 `m3-standard-source-audit-closure-01a11f22.json`；清单是所消费源码，不是完整依赖图。

## 失败与保留边界

首个 lib-test runner编译失败 `m3-final-source-standard-native-01a11f22.json`，真实原因是既有 `identity_client.rs:4294` 的 Runtime 夹具缺 `private_economic_pending_result`，未进入当前业务断言。改用已存在的 `mobile-broker-source-contract` 独立进程，不修旁支、不弱化原断言；全lib编译问题仍未修，不冒业务红灯或全工作区绿。

Core/Storage/Native生产行为未改，旧 d073 QA、原 Native/PDF/Kotlin/ARM/PNG/嵌入等 ef6 证据保护不动。新UI尚未编译到APK，**d073不能冒成本轮新UI包**；本轮无重包/安装/AVD/真实IBKR/正式发行。当前仍原AVD closed，资源低于13420441600B及fresh17owner未核只阻设备层。设备允许时先原包17owner完整基线、同cert保数据覆盖；原RAM4096/heap576/Duserdata/noSnapshots，不注合成金融Raw，所有connected*AndroidTest与OPPO debug/部署/清数据禁令保持。Debug QA不是formal issuer/userdelivery。

## 预算与下一主线

最终项目门禁 `m3-standard-budget-final-01a11f22.json` 为 WARN/68.22%/thread effective325981/2turns；此前66.79%是过程。父证明由官方终态与只读归档全SHA自动刷新，无审批、安全未改。收口当前用户结果，不扩新金融分支或为小改动重复APK；全部WIP/key/真实资料保持，无reset/stash/commit/push/release/DB-config-memory写。工作流审计无HARD_ERRORS，原全局AGENTS软超限等既有警告保留。

完整 M3 仍需八对象规范化后的原候选/本人确认与资产设置审阅全面覆盖、负普通股息更正、crossRaw历史改版/重解析、实钟expiry；未提前M4。下一先核现有公开来源审计与最重要剩余缺口，用原Ledger链做一个纵向红绿，不无限重跑PDF/PNG细节。新UI在必要的综合M3源码绑定包中合并，资源允许再实际外/内屏、17owner及系统选择器/原页服务验收。前继PDF现场入口 `M3_PDF_CURRENT_HANDOFF_01a11ef6.md`；其d073实际绑定仍有效于对应输入，设备UID/FD/结束/lease运行及本人真实官方PDF仍未验，不索用户材料补假绿。M3及MASTER未完成。
