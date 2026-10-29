# G10 本人公司行为应用与到账关联：接续收据

2026-09-30，MC-03/04/12/13，同 checkout 保留全部 WIP。领域所有者是 Ledger、action_application、events 与冻结收益；无新增现金真相源、数据表或历史迁移。应用入口语义见 ADR_G10_CORPORATE_APPLICATION_ENTRY_20260930.md。

新增 corporate_application_workflow：从本人档案 ID／事件键／账户生成应用请求，支持规范现金分红与拆并股。本人明确零仓起点、历史截止／依据、分红税款／审阅说明；领域生成指纹、审阅、一次许可和命令。预览绑定 FinancialPrefix，确认事务内复核；精确 token 读取不可变应用，失回执／重登不重复应用。其余公司行为仍不支持此入口。

dividend_cash_receipts 新增本人读取／prepare／finish／read。候选来自已应用权益与明确现有正现金 root；本人显式选择业务截止，知识时间用本次实际 now。FinancialPosition 恢复后的规范 request（含 ActionHistory）进入 Receipt，防止 history=None 破坏后续汇总。确认记录时间用实际确认时刻，token 绑定准备请求及权益／现金／依据，不把预览时刻当已提交。来源前缀在 prepare 前后、finish／写事务复核；精确重试与重开恢复复用不可变 cash_source_bindings，不新增现金。

真实时间推进暴露红灯：若自动把读取时刻 now 当业务截止，则毫秒前确认的 ActionHistory 覆盖立即不足。现在页面单列“权益与现金核对截止（UTC）”，超出覆盖在 View.issues 显示，保持 Unknown；禁止 future history 或从交易推断覆盖。

Tauri 身份路径接入两类 prepare／finish／read，读请求不销毁预览，其他写请求失效预览。两处恢复只读白名单均仅开放读取，prepare／finish 保持拒绝。CorporateApplicationPanel 嵌已确认公司行为档案详情；DividendReceiptPanel 嵌同来源折叠区域。当前 CorporateSourcePanel 的真实调用方是 SellFollowupPanel（投资日志与会议／卖出后跟踪读取视图后），尚需正常 GUI 核对可达性与入口文案，不虚称已经在投资终端。设置 featureReviewCatalog 同步，不新增常驻导航。

已验：

- `.runtime/g10-dividend-ui-storage-test.log` 4/4：新开仓／清仓／拆股／分红完整冻结；分红改走真实 Ledger view→prepare→finish，错 token／未确认／精确重试，收益2090而证券1990，后来现金冲销及重开旧冻结／贡献不变。
- `.runtime/g10-corporate-application-native-test.log` 1/1：原生 Runtime 身份请求，正常 Ledger 来源归档→Tauri应用预览／确认（未确认不写、精确重试）→明确业务截止权益读取→到账预览／确认→锁定重登取回两类回执→恢复只读读取允许、写入拒绝。此为原生请求合同，尚不是 GUI 点击验收。
- `.runtime/g10-dividend-ui-interaction.log` 3/3：正常 React 两类表单，明确选择、税款／历史输入、未复选门禁、回包未知保留原预览／回执恢复、外来到账预览拒绝与恢复只读。
- `.runtime/g10-dividend-ui-ts.log` TypeScript exit0；`.runtime/g10-corporate-application-check.log` storage check --tests exit0；`.runtime/g10-corporate-application-debug-build.log` Tauri debug foundation-probe 构建成功（包含最新应用／业务截止源码）。最终普通无探针 check 仍待复跑。

独立 GUI 已启动，SHA94E64A4798B61B862A4CA04E52E7282EC1C5018EAFEFAF73E24BB24ADEC44FB1，PID136736，南枫智投／RespondingTrue。隔离根 `D:/CodexBuildCache/nanfeng-zhitou-tmp/g10-corporate-entry-20260930`，身份服务17379，WebView CDP9239，独立 `webview` 数据目录。首次未隔离 WebView 的临时 PID144548 已按精确 PID／路径退出；普通 Release PID129372 保持响应且未覆盖。

GUI 当前停在设置，合成邀请已激活，需点“返回登录”，用根目录 synthetic-fixture.json 中的合成 email／password 登录（不要输出这些值），再走正常账户／证券／成交／公司行为来源文件归档／本人应用／现金／到账关联／收益冻结／贡献／关窗重登。驱动 `.runtime/g10-corporate-native-cdp.mjs` snapshot／eval／file／activate；只控制本次原生 WebView，不启动浏览器。`.runtime/g10-corporate-native-process.json` 保存 PID 与路径。合成服务资料不可当真实账户证明，不发布、不上传。

未完：正常 GUI 完整链；正常来源应用→到账→完整收益冻结的同一身份纵向（现有 storage冻结合同应用来源仍用ManagedVault领域API）；净额／币种／早于付款／未来到账／跨权益复用／冲销后新绑定专项；wrong quote basis／错目标／冲突／市场前缀；旧完整冻结原字节／audit兼容；has_action 已知未来应用的业务时点独立复核；报告币／价格与完整可加总归因。G10、G01–G24 均不放行，缺真实资料／凭据的分支继续暂跳。
