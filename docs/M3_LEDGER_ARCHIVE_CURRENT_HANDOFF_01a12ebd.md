# M3 正常资产与设置共享月档入口

2026-10-12；ROOT01a08ba0只读，本writer01a12ebd。仅前台生产增量与组件验收限定通过，完整MASTER MC00–18/11模块/G01–24/M0–M5继续Active；不转M4、不自建接续。

## 用户结果与最小差异

原Ledger资产portfolio只有官方PDF归档，Flex任务/原件解析/候选审阅只能从设置进入。现在正常Ledger在设置与资产共用同一个低频“IBKR数据归档”折叠入口，包含共享月档与原PDF；Token管理仍settings-only。BrokerTokenSettings新增BrokerMonthWorkspace纯适配器，独立使用的Token设置默认仍兼容原月档接口；正常Ledger明确includeMonth=false，避免两套同时存活。

原dividend/economic/readParsed/rebuildParsed/reviewTrades/onOpenSource渠道完整移到唯一共享实例，未改金融计算、认证、Native命令或库。设置↔资产沿WorkspacePanel原hide/mount语义保留同实例、Raw/source/解析与输入，不额外下载/续取/取消；实际scope改变仍沿原取消与迟到隔离规则。identity/unlocked/!readonly限制月档，原只读PDF查看保留，不赋恢复库新下载/重解析/提交许可。

明确券商账户字符串与本地账户ID不是同一对象，不按当前选中账户猜映射或汇总。PDF仍由本人选择本地账户、券商账户和月份；未建立关系不声称同月双源匹配。API仍只覆盖最近100任务关联Raw，不称全历史。来源打开沿原FileFlow映射/预览/本人确认/回执，无自动入账。未新增一级按钮、导航、弹窗、后台请求或调度，未改手机五底导航/颜色。已有ibkr_token_private_store功能审阅同步实际入口与边界。

## 红绿、输入和证据

首次Vite从仓库根执行导致ERR_LOAD_URL，保留驱动失败；更正为apps/desktop-mobile后真实red精确失败于“normal asset Ledger must provide the shared IBKR archive entry”，不是环境red。第一次生产提取漏PDF被新入口断言拒绝，修正拼接；生命周期矩阵中两处测试选择器错误也如实保留并按实际Token折叠入口/FileFlow语义修正，未弱化来源确认规则。

最终正常Ledger **6/6、0skip、6478.6056ms**，声明直接4输入before/after稳定。证明同实例切路由、原请求续取、真正scope变化取消/迟到隔离、owner变化迟到隔离、只读权限与精确Raw/source传参；候选实际打开正常FileFlow并查询原file_receipt，未自动file_prepare/file_confirm。

相邻回归：资产5、Token5、单月20、PDF4、解析14、经济事件2、分红9、FileFlow36，全部0skip；合计101个不同通过用例，TS noEmit exit0。每个Node2048、test-concurrency=1、串行，在前端目录执行。既有标准/月档混合/分红/PDF真实Native DTO仅作为输入复用，没有重新运行Native或金融golden。

小绑定 `.runtime/android-identity-qa/m3-ledger-archive-final-binding-01a12ebd.json`，SHA **e08204dccba020f7c8e6cf076c694456b7957f1f8d5112129360c86b3f8b6f5b**。含最终4直接输入before/after、当前相邻seam与测试hash、5既有DTO hash、9组green/TS及原red日志hash。相邻输入仅验证后观测，无相邻矩阵pre-run清单；不是完整compiler/Vite图。

当前生产Ledger SHA0f299c22…、BrokerTokenSettings8ea16d73…、catalog6947ca1e…；新LedgerBrokerArchive测试067f1382…，完整hash以绑定为准。HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY；不能仅凭提交重建本源码。

## 保留与交ROOT

未Cargo/App/AVD/ADB/资格采样/真实IBKR/外发。原8d703b APK与4f7993 SO保留，但它们不包含本增量；Debug cert0f89不是正式发行签名。手机两屏/8owner/折叠、真实Query与官方原件对账、完整归档及正式交付仍未验，不能称M3完成。

fullguard同sol/medium/never/disabled；实际turn同sol/medium/never/danger-full-access。历史G03仅稳定fork父，不复活旧目标或折扣继承账。原JS官方父terminal+真实UTC+整份归档hash刷新既有proof，权限/阈值不改；本阶段最近OK50.91%/effective247805。服务端Selected model is at capacity的failed/systemError是平台终态，已同聊天同模型恢复，不算产品失败。

开始1800WIP全保；最终1802（新测试和本短交接各1），无reset/clean/worktree/代理/新线程。动态状态改前快照 `.runtime/android-identity-qa/m3-ledger-archive-before-doc-01a12ebd`。回滚仅撤共享入口/适配器/includeMonth/catalog及新测试增量，恢复状态快照；原1800WIP、包和证据保留。此阶段完成后停止源码/测试/构建，官方terminal交ROOT独立复核，再决定必要当前App/手机或下一生产缺口，不自派微案例。
