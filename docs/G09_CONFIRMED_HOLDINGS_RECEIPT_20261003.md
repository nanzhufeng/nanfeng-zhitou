# G09 精确账户基金确认持仓清单

2026-10-03；唯一编码者 `01a0ff11-f926-7561-9360-7d7d330d6848`。MC-05/08/09/10/12 V05/13；总审计 G09/G24。前一 [G11 跨页字段收口](G11_FIELD_PAGES_CLOSE_RECEIPT_20261003.md) 已完成。本增量完成源码、公开存储/Native、绑定 DOM、普通 Release 与隔离 guest 验证；不宣称 G09、G11 或 G01–G24 全部完成。

基金订单页原按订单重复显示同一份额投影。既有 `identity_fund_orders::fund_order_view` 现在额外输出只读 `holdings`，按 owner/account/catalog/fund 精确分组，一份持仓复用现有 `project_version` 输出；拒同组币种、投影、来源代码或平台不一致，未来业务截止订单不进入清单。Pending 只列申请数量，不增加份额、不推断在途现金。不同账户绝不合并。无新表、无 schema5 变化、无新金融写入口或前端金额算法。

标签来自原身份私有账户和冻结来源：真实账户别名、平台中文名、原基金代码；来源没有基金名称，显示“基金名称未提供”，不猜官方名称。账户/目录/基金 ID、精确订单及投影指纹在折叠来源详情内。旧历史逻辑槽明确“账户归属待核实”。

基金中心新增低频折叠清单，展开纯读既有 `fund_orders_view`，无新常驻导航或按键。确认份额、账面成本、已实现盈亏、历史订单确认净值分别展示，不冒实时估算/最新官方净值或组合总额。跨页离开、修订与确认变化撤下旧结果；迟到响应不恢复旧持仓，失败/缺 capability 保持 Unknown，关闭再展开可重读。身份锁定沿 Ledger 既有卸载边界。设置功能审阅已记录能力、入口建议与理由。

| 验证层 | 本轮证据（`.runtime/`） | 结果 |
|---|---|---|
| 存储红绿 | `g09-holdings-red-storage.log` → `green-storage.log` | 原 `holdings` 缺失导致业务断言红灯；新增后同基金两订单去重、赎回后9份绿 |
| 最终存储/标签/账户 | `g09-holdings-labelled-storage.log`、`accounts-storage.log`、`cutoff-storage.log` | 三次精确 filter 各1/1、零ignored；相同平台/基金 A与B各10份、别名精确；Pending Unknown、未来截止排除；原确认/现金不变、既有备份恢复视图精确。该恢复测试复用测试 Keys，不冒全新空Keys |
| 认证 Native | `g09-holdings-native.log` / `native-snapshot.json` | 1/1零ignored；公开身份 facade 只读工作区持仓1项/pending1/Unknown，仍拒发布。合成隔离身份，非真实平台/本人登录GUI |
| 存储 + Native 绑定 DOM | `g09-holdings-bound-final-dom.log` | 5/5零skip，1145.5904ms；9份精确字符串/18 CNY成本、双账户、Pending Unknown、迟到响应/跨页/修订/同步抛错/重开、缺读取能力不冒零值；真实Native只读输出绑定 |
| 相邻 DOM | `g09-holdings-neighbor-dom.log` | 基金草稿与结算恢复10/10零skip，7411.5731ms |
| 类型检查 | `g09-holdings-labelled-ts.log` | tsc --noEmit exit0 |
| 普通 Release | `g09-holdings-release.log` 与 `windows-release-build.json` | exit0，1m05s；固定D缓存，无运行中EXE覆盖 |
| 隔离 guest | `g09-holdings-guest-{window,page}.json` / `.log` | 普通真窗口标题/句柄/Responding、11导航、设置、960×760、Probe=false；helper隐藏、finally停止、两个监听0。未登录/激活，不冒持仓表本人WebView验收 |
| 源码/产物 | `g09-holdings-source-before-build.json` / `source-binding.json` | 493产品源码构建前→构建/实运行后SHA零差，EXE/resources真匹配 |
| 保护/工作流 | `g09-holdings-protection.json` / `workflow.log` | 25protected SHA/bytes、四正式根330metadata零差；tracked205/deleted0；workflow无硬错，既有全局软警告不扩张修改 |

当前普通 EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，SHA `D092159327BA37829825FEF29779C034D5E31678B054706C752F2A37F2DE9EF9`；resources SHA `2686079D3974294DD448B9322B679C795793FCA4BA2C5BA488FBFD14E2965DDF`。前阶段 G11 EXE 指纹是历史阶段绑定，当前收据已被正常新构建更新，不用旧 EXE 指纹判当前失败。

实现：`crates/storage/src/identity_fund_orders.rs`、`FundHoldingsPanel.tsx`、`FundOrderPanel.tsx` 类型、`Ledger.tsx` 正常身份/模块入口、`featureReviewCatalog.ts`；测试改动在 identity_workspace_contract、identity_client 与新 DOM 文件。本增量增加 API 只读输出，不写/改已持久化 Fact，旧回执指纹保持。回退关闭新增折叠入口即可；保留加密原件、来源、订单与全部日志，不删表、不降级、不清缓存整树。

## 当前未完成与唯一串行接续

唯一后继 `01a0ff2b-156a-7a13-bedd-23c919b3d804` 已创建：local、父软件开发保存项目、真实子checkout。派发前实时读取并显式传递 gpt-6.1-sol/medium；目标真实ID复核exit0/targetVerified=true。wait快照确认active/inProgress/error=null，已开始读取模型/执行合同/G09收据。前任先停止全部产品操作再创建，只继续文档；无并行编码。

上下文60%预警后不扩张新功能。本线程完成以上验证后停止全部产品源码/测试/构建/GUI，仅文档与串行交接。后继启动先实核自身模型：原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`，当前派发设置实时读取，不能固定默认。全WIP保留，无subagent/并行coder/worktree/reset/clean。

继续总审计 G01–G24。G09 五平台配置、订单/结算/期初/组合范围已经存在，不重写；下一主增量先核查真正缺失的高价值客户端来源闭环。`ManualFundTranscription.tsx` 仍只保存抄录JSON与原件描述，不保存或核验原对账单，FundPanel如实标“本人抄录，原对账单未归档”。优先推进原件可追踪与已声明确认输入，采用现有领域、加密归档、公开预览/确认/恢复；不猜官方CSV规范，不将configured/enabled冒connected/verified。缺真实Endpoint或平台样本只阻真实来源验收，不跳客户端；舍入/OCR导入校准沿G24继续，不扩已绿OCR多形态。

正式数据/凭据/设备/生产根、G01/G03 KeyP0/旧A禁复开/B不盲激活/G15首次GUI未证、四探针/910清凭据/明文fallback/provider外发/connectedAndroidTest/全局记忆修改门禁不变。每命令显式真实checkout，产品源码手工apply_patch；固定D缓存、jobs1/stack8388608/testthreads1、Node2048单组；任何内存限/超时停止排查，不加sleep或靠重复绿遮盖。阶段context_gate，70%前紧凑交接唯一接续。
