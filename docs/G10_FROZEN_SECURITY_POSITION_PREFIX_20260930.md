# G10 证券冻结来源与原币盈亏：阶段收据

2026-09-30；实现边界见 [ADR](ADR_G10_FROZEN_SECURITY_POSITION_PREFIX_20260930.md)。同 checkout 保留全部 WIP；当前只是本轮最小工程阶段，G10 尚未闭环放行。

新 summary Cursor 保存公司行为前缀，Row 保存 typed 成本/公司行为报告与报价口径证明。新汇总复用现有公司行为投影，旧 None 游标不补当前记录。冻结 contribution 只从两端已保存的证券来源计算原币已实现变化、未实现变化和证券子账本盈亏；复用正常 FrozenContribution 展示，并校验精确冻结 ID/端点/证券绑定。

通过证据：

- core `security_pnl_contract` **3/3**：拆股后卖出独立已实现395、未实现变化802、合计1197；缺价/外来身份 Unknown；清仓无需期末价格且保留累计已实现1987、未实现变化10。`.runtime/g10-security-pnl-core.log`。
- storage `financial_action_prefix_contract` **4/4**：拆股160股/成本8008/已实现395；后来撤销、成交纠错、重开不改变旧前缀结果；越界/外来范围拒绝；现金分红权益100不虚构现金；旧 Cursor 原字节轮转不新增字段；真实前缀投影的买前零仓位、清仓零成本与已实现1987。`.runtime/g10-financial-action-prefix.log`。这是前缀 API 合同，尚不是完整收益冻结存储纵向样例。
- 身份冻结收益相邻合同 **1/1**、报告币汇总只读冻结相邻 **1/1**。`.runtime/g10-action-prefix-scoped-return.log`、`g10-action-prefix-summary.log`。前者在本轮最新源码前已通过；最终追加的权益不完整门禁只在后者/普通 native check 覆盖编译，并未跑含权益的冻结路径。
- 读取前台 **8/8**、FrozenContribution 静态渲染合同通过；保留原币十进制文本、错冻结/端点绑定拒绝、旧来源 Unknown，提示该子集不可与账户贡献/分红/费用相加。TypeScript/Vite 与普通 native check --tests 通过；Vite 既有大 chunk 警告、native 既有 unused mut 警告保留。`.runtime/g10-security-pnl-vite.log`、`g10-security-pnl-native-check.log`；前台命令输出在本线程，尚未另存专用日志。

待验证与下一步：必须继续 G10，新增完整身份库正常来源→新收益冻结→证券贡献→关库重开独立存储样例，覆盖期间新开仓、清仓、拆股、分红应收/已入账与应用冲销；验证旧完整冻结原字节/audit仍可重放，而不只 Cursor 单测。再补本人正常页面功能审阅、同币/报告币与可加总边界、完整证券价格归因、普通配置 debug 构建及隔离原生页面链。缺内部来源字段是开发工作，不转 G16 替代。

交接前已在既有“组合与收益”功能审阅条目同步新增证券子账本能力、Unknown与不可加总边界，沿既有入口且无新增按钮；工作台定向合同10/10与TypeScript通过。`.runtime/g10-feature-review-contract.log`。功能审阅正常原生页面操作仍随下一纵向验收。

本轮没有构建新 EXE 或原生页面测试。现有 debug C6C8DE71...不含此次 G10；普通运行 Release PID129372、SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA、标题南枫智投/响应正常，禁止关闭覆盖。固定 D:/CodexBuildCache/nanfeng-zhitou-target。每 Node2048MiB、test-concurrency=1，Rust测试临时RUST_MIN_STACK=8388608并finally恢复。未触真实账户/凭据/主设备/发布，禁止 connected*AndroidTest。
