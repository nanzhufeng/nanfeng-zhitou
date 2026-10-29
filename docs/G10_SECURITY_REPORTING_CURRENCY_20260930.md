# G10 证券报告币与完整旧结构冻结兼容：限定收据

2026-09-30，MC-03/04/12/13，同 checkout 保留全部 WIP。ADR见 ADR_G10_SECURITY_REPORTING_CURRENCY_20260930.md。用户查看 Debug 窗口期间仅推进源码和本地定向验证，不导航、重启或覆盖程序。

新增只读贡献 security_reporting：证券原币净盈亏按同冻结账户期末汇率换算，已实现/未实现精确核对净额；使用已有账户 FX 来源、观察和上下文证明。账户FX拆分读取结果新增可省略的区间端点元数据；证券报告币层必须匹配同冻结、期间、账户和币种，并重算原币端点及FX证明，不以相同ID代替端点校验。缺证据全层保持未知。前台严格匹配来源并展示期末汇率口径/已含成交费税，功能审阅同步，无新增常驻入口。该层不是独立价格贡献或完整可加总归因。

证券冻结存储合同的公司行为应用已改为同本人正常 Ledger 来源归档→prepare/finish/read，不再用 ManagedVault 直接应用；分红接既有本人两阶段到账关联后完整冻结2090，证券报告币同币仍1990，未重复加分红。报价确认和事后应用冲销仍通过受管理库领域API；不是GUI点击证据。

已验（最终本轮源码）：

- `.runtime/g10-security-reporting-core.log` 4/4：拆股/卖出原币黄金、清仓、来源不足，以及跨币395+802=1197 USD→2765+5614=8379 CNY，账户FX另10000。绑定错误期间、端点及来源保持未知。
- `.runtime/g10-security-reporting-storage.log` 5/5：新开仓、清仓、正常档案拆股应用、正常档案分红应用→精确到账→完整冻结、证券报告币跨币冻结与重开。跨币20,000 USD×6→21,990 USD×7，收益33,930 CNY，证券13,930与账户FX20,000分开；后续回溯成交/冲销及重开保留冻结与贡献原字节。
- `.runtime/g10-security-reporting-legacy.log` 1/1：完整历史结构收益Frozen，不仅Cursor；历史字段corporate_actions/security_positions确实省略，零收益完整认证，晚到现金后audit、原body及贡献重开不变，新证券报告币证据缺失保持未知。此为合成历史结构兼容夹具，不是授权真实旧库验收。
- `.runtime/g10-security-reporting-read.log` 9/9，精确读取/区间/证券/冻结FX绑定；`.runtime/g10-security-reporting-view.log` 呈现合同通过；`.runtime/g10-security-reporting-ts.log` TypeScript exit0。

真实红灯与修正：改正常应用后拆股事后冲销夹具仍引用旧固定应用ID，3/4；改用实际 Saved.record.id 后5/5。历史兼容首次误用工程库缺financial_identity，0/1；改为同本人身份库后1/1。未放松领域门禁。

普通原生check：`.runtime/g10-security-reporting-native-check.log` exit101，tauri-build复制身份资源遇到运行占用 os error32，**未通过**。不改跑release、不停窗口、不省略资源冒称普通检查通过；当前运行EXE仍为前轮源码。本轮没有构建新EXE。下一需要安全解决资源复制或明确隔离配置验证，先核完整指纹，相同才可跳过，差异仍应拒绝占用。

GUI现场：Debug PID136736/SHA94E64A4798B61B862A4CA04E52E7282EC1C5018EAFEFAF73E24BB24ADEC44FB1，正常合成登录→首次创建身份账本→账户10000 USD确认→规范成交文件归档1行→选择本人账户→打开G10GUI证券定义表单；证券未确认、成交未入账。详见 `.runtime/g10-gui-inspection-checkpoint-20260930.md`；当前窗口置前供查看，不自动导航。原始无分节前缀CSV诚实拒绝0行，修正为规范Trades/Header/Data后归档1行；保留无效原来源，不删除。合成凭据不输出。

下一主线：完整价格/净分红/成交和现金费税/报告币可加总归因，必须限定完整来源并核对无重叠，不把当前独立小计直接相加。正常GUI尚未完成定义证券/成交/档案应用/到账/冻结贡献/重登；需要页面操作时先给进度消息。报价业务时点与has_action已知未来记录仍待独立核实，无事实不改语义。G10和G01–G24均未放行。

普通Release PID129372/SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA响应正常且受保护。无真实资料/凭据/设备/外部发布操作。固定D盘缓存；Node2048MiB单并发、Rust临时栈并保存退出码后恢复环境。文档编辑前副本 `.runtime/g10-security-reporting-doc-backup`；源码回滚按ADR只撤新增报告币计算/呈现，不恢复整棵WIP。
