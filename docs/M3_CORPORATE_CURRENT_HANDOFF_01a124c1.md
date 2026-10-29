# M3 月档公司行为 FS/RS：原链限定通过，完整 M3 未完成

2026-10-10；唯一writer01a124c1，ROOT只读；本阶段收口后源码/构建/测试停止，idle交ROOT，不自建聊天或消息ROOT。旧fork G03不执行。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17保持，完整M3前不跳M4。

## 当前已接通

依据[来源接入ADR](ADR_M3_CORPORATE_SOURCE_BRIDGE_20261010.md)，原月档Parsed CorporateAction → 原CorporateSourcePrepare（Native重建来源候选） → 本人归档确认 → 原CorporateApplication完整历史/条款预览 → 本人应用确认 → 原ActionRecord/提案/授权/持仓成本投影。普通月档原低频折叠入口已接，现有设置ibkr_month_parsed_source功能审阅同步，无新常驻导航；访客壳与11模块不改变。

真正FS/RS代码及字段按本轮实际打开的IBKR官方Corporate Actions Flex页面，更新2025-03-20。单一股票拆/并股，明确原账户/币种/Conid→稳定listing、日期偏移、顺序、有证据的比率；源Quantity保留且不猜比率。已有原成交/现金确认的账户关系不可被UI声明取代。正常支持的源amount/proceeds/value只缺失或零，其它性质不变普通买卖/现金事实。

独立两股/100单价/费用1：FS2:1 → 四股、RS1:2 → 一股，原总成本201保持，现金799.25与原成交/现金事件精确不变。来源与实际应用都有人工确认，归档不是应用。另一同币账户、错误owner/access、错误Conid/Raw hash、未审阅、预览后Raw变版拒绝。多来源腿和SO拒绝；来源改版再审阅同事件亦被原应用记录核验拒绝，不因换Raw/备注重复应用。相同token只读/重复确认、稳定来源归档、冷读、旧来源Frozen及应用回执、原备份恢复精确一致；恢复工作区预览/应用拒绝写入。新表/Schema迁移为零，仍原Schema69。

结果未知：来源归档只查询原ID，原应用确认只查询原token；未知时禁再确认/改草稿，明确读回未找到后必须重新核对及勾选。同token回执属于本人且候选内容精确匹配才显示成功。普通组件展示原领域数量与总成本，无前台金融计算。

## 最新证据

最终受监控Native **33.54秒、exit0/sourceStable**，`.runtime/android-identity-qa/m3-corporate-01a124c1-final4-native.json`。minimumFreeCommit **10904600576**；原start6979321856/stop3758096384/jobs1/600秒及固定D缓存不变，无资源stop。17份声明输入不是完整依赖图，绿后声明生产Rust变化0；随后仅UI/文案/证据更新，不为文案重跑Native。

实际Native DTO消费者 **5/5**、原月档入口 **11/11**、原分红/应用相邻 **4/4**，合并 **20/20、0skip**，`m3-corporate-01a124c1-final4-frontend.log`；当前TS exit0，`final4-ts.log`。消费者5项为FS/RS完整来源与原应用，以及owner/hash/ratio篡改拒绝；不是手机App IPC。两轮结果丢失都只调用一次确认，随后读同标识回执。

实际开发合同EXE SHA **3563f72ef454de1590c31e6cc9d23a64112ef0a77ffc08ce8e0de43241a3bfb0**；DTO **9976fadc0273c4e67f8fa5bf4574574ea690a247d4f3162e076841062ce79ebd**。普通App/ARM/手机/正式签名验签未运行，不把foundation-probe开发合同EXE当交付软件。Raw/Frozen/私钥只有既有隔离夹具，未触及真实资料、设备或凭据。

红灯均保留：behavior-red真实缺普通来源审阅入口（原10绿/新增1红）；初次Native测试代码部分move编译错误；初次TS channel窄返回类型不匹配；final-Native只读错误断言误用英文READONLY，实际原Native准确中文拒绝，按事实改驱动而非产品权限。second正常FS/RS绿；final2恢复绿；final3补原应用重复核验绿；final4补Raw改版再归档仍拒再次应用。未原样循环重跑、扩heap/分页或降低门禁。

## 未放行与下一步

单一股票FS/RS是部分支持，不是公司行为全覆盖。SO/SD/其它类型、多来源腿的分组/修订、非零相关现金、缺数量/比率/映射、其它资产/基金及复杂权益仍待原能力与来源语义逐项接通。旧来源可只读，不允许盲目改账；独立组合Portfolio Frozen新增前后矩阵未另验，仅明确本次来源Frozen/应用回执与恢复层。

完整持仓/成本、基金与额外资产NAV对应、歧义非零组成项、完整账户覆盖、实际IBKR原件及Provider、异常已认证恢复包独立负例、正常手机App/ARM/正式发行身份验签及长期试用仍未完成。不得把本轮限定股票调整/成本保持称完整M3；沿此前NAV交接保留全部余项。

ROOT下一从真正剩余M3缺口选择一个主要结果：优先按原已支持公司行为能力扩明确矩阵或处理真正来源分组/修订，不重复普通FS/RS小边角，不跳M4，不问缺真实材料用户。继续原guard+本轮turn_context与JS适配门禁；WARN完成最小阶段后准确交idle。

本轮实际turn_context `01a124c9-3441-79e0-bd50-08564de41328`，模型/权限guard与真实轮均gpt-6.1-sol/medium/never/danger-full-access。原JS使用官方父终态+UTC+只读归档SHA刷新600秒证明，不是审批；首请求/当前继承上下文不扣，70%/100万/25轮不降。收口前原门禁 **OK55.04% / 有效306139 / 2轮**，非官方idle终态。workflow HARD_ERRORS none，AGENTS软长度警告保留。

开始1711项WIP全保；收口加新代码/ADR/此交接共1717项，运行合同/cargo/rustc/AVD残留0。无reset/clean/stash/commit/push/release、无新线程/外发、无connected测试、无黑窗/editor/browser/分页/安全设置改变。回滚仅撤ADR列出的本增量；保留所有原WIP、Raw/Frozen/回执、密钥与红灯证据。closure `.runtime/android-identity-qa/m3-corporate-01a124c1-closure.json` 为当前收口。
