# G09 实际现金来源：认证 Native 与前端协议检查点

唯一串行后继 `01a10163-7a9a-7491-9c6c-5595978b1bba` 已创建；派发前动态 `gpt-6.1-sol / medium` 显式双参数，真实ID回读exit0/targetVerified=true，主动wait实见active/inProgress/error=null且已发启动核验说明。前任49.21%已停止全部产品操作，仅文档收口，派发前52.84%/OK；后继独占正常FundPanel实际来源UI与完整G01–G24。文档收口后当前WIP1053/deleted0；21新SHA与三入口旧suffix分别核验，25protected/330正式零差，workflow hard_errors=[]。

2026-10-03；唯一串行编码者 `01a10152-0f2b-7171-a94a-5ba9d30a7584`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动与阶段动态双方 `gpt-6.1-sol / medium`，exit0/targetVerified=true。MC-00/05/09/10/12/13，Import/FundSettlement/Journal 原所有权保持；[基本存储](G09_ACTUAL_SETTLEMENT_SOURCE_STORAGE_CHECKPOINT_20261003.md)、[认证恢复威胁边界](G09_ACTUAL_SETTLEMENT_SOURCE_RECOVERY_CHECKPOINT_20261003.md)、[存储 ADR](ADR_G09_ACTUAL_SETTLEMENT_SOURCE_STORAGE_20261003.md) 仍有效。**G09 与完整 G01–G24 未完成。**

## 本轮行为

`ledger.rs` 新增实际来源 prepare/confirm/page/ById/original/profiles 六个 serde Native 操作、五个精确响应字段，直接调用现有 Ledger，不重算金额。`identity_client.rs` 将六操作纳入当前本人财务会话，恢复 readonly 精确允许 page/ById/original/profiles，prepare/confirm 仍禁止恢复写入。

新增 `identity_fund_settlement_source_tests.rs` 使用真实 Runtime/Keys/Ledger 的合成本人账户、确认声明、赎回订单/确认、已审计实际98现金与独立原件97.75。公开 serde 入口的有效 red 是 Native 不识别 prepare，0/1、exit101；不是环境或夹具红灯。绿灯证明差额0.25、未知费用保持null、文本真实前缀、明确确认false拒绝、同内容确认幂等、完整精确ById和完整不存在、错会话/owner/account拒绝、数字化序列拒绝、lock/offline重开、旧配置发现、原件读取；现金仍1098.25且仅一结算。真实同Keys备份恢复/reopen readonly允许四读取并拒prepare/confirm。后增真实空金额/空截止预览保持Unknown/null。

`.runtime/g09-actual-source-native-dto.json` 是本轮真实合成 Native 输出，含 profile/active_profile/profiles/original/preview/unknown_preview/receipt/lookup/absent/page/restored 及真实 `settlement_view` / `order_view`，供正常父UI选择既有审计现金及DOM合同。不是本人金融资料或真人GUI证据。

新增前端 `actualSettlementProtocol.ts` 与 `actualSettlementProtocol.contract.mjs`。从真实DTO验证文本序列、精确现金/币种/截止/配置范围、未知fee/null、完整同内容确认、历史30条与游标进度。只做结构/范围验证，不复制核心比较算法。模块缺失的加载red exit1；最终6/6零skip；无DOM/父UI行为证明。前端格式校验/哈希不认证外部原件真伪。

| 本轮证据（`.runtime/`） | 实际结果 |
|---|---|
| `g09-actual-source-native-red.log` | 缺Native识别，0/1、0ignored、0.44s、exit101 |
| `g09-actual-source-native-green.log` | 第一完整合同1/1、0ignored、1.56s、exit0 |
| `g09-actual-source-native-final.log` | 扩展真实Unknown/null及订单结算DTO后1/1、0ignored、1.60s、exit0；本次最终源码 |
| `g09-actual-source-native-adjacent.log` | 旧赎回来源认证Native相邻1/1、0ignored、1.31s、exit0；最终扩展只改测试夹具未改产品 |
| `g09-actual-source-protocol-red.log` | 缺协议模块加载，exit1 |
| `g09-actual-source-protocol-green.log` / `g09-actual-source-protocol-final.log` | 首5/5，最终6/6、0skip、832.15ms、exit0 |
| `g09-actual-source-typescript.log` | node2048执行tsc --noEmit，exit0 |

Rust固定D:/CodexBuildCache/nanfeng-zhitou-target，scripts/cargo.ps1/taskArgs真数组/jobs1/stack8388608/testthreads1/LASTEXITCODE/finally恢复；Node每子进程2048单组concurrency1。启动C/D约55.82/400.86GiB可用，目标App进程0。无新App/Release/guest/本人金融GUI/外发。原存储与核心绿没有复跑，不冒本次实跑。

## 现场与唯一下一阶段

启动WIP1049/deleted0，产品收口1052/deleted0，全保留。25protected/四正式根330metadata零差。启动曾读到前任最终文档收口窗口：16SHA两处文档/收据差异，三入口完整旧块在末尾接续文字前；随后前任将派发说明放到顶部并final capture，实核16SHA零差与旧块完整suffix。独立startup审计记此事实，不把初始差异隐藏为一直零差。本轮另baseline当前三入口971118/142959/146974bytes，所有新说明只prepend，完整G01–G24表及历史suffix保持。

阶段context_gate49.21%/OK后停止全部产品操作，只文档与唯一串行接续。新manifest单独绑定Native/协议层；旧16SHA在本轮文档prepend后不再声称全部当前，未更改旧storage源码。workflow hard_errors=[]；完整现状由新检查点和三入口路由。

下一唯一串行编码者：

1. 动态核原始主线model/thinking与env真实自身ID，exit0且targetVerified=true；先bytes/lines读AGENTS/模型规则、新检查点及恢复ADR。新Native/protocol manifest verify与保护核验；显式真实checkout/UI workdir，禁父Git/并行coder/subagent/worktree/reset/clean/缓存复制，全部源码/测试/文档/临时脚本手工apply_patch。
2. **正常FundPanel实际来源父UI有效red优先**。现成真实DTO可喂DOM；用已有settlement_view/order_view列出精确profile/account的既有审计现金（merge共享事件只核对一次，split精确选腿），账户原件ID/SHA/本人定位理由/独立声明金额与截止→prepare→明确confirm。原件声明不从确认金额/申请/估算推导。Native仍最终核范围。复用protocol及同类赎回/申购低频折叠区，不新增常驻导航。
3. dirty父级草稿替换与相邻入口锁定；确认失联保存完整preview，只允许complete精确ById完整同内容或完整不存在解锁，不能同ID即成功/盲重试。旧配置profiles分页、30来源历史、原件读取及readonly恢复；当时冻结与当前独立显示；功能审阅同步建议/入口/理由。
4. UI必须保留“本地哈希/数据库认证不证明外部原件或整包历史真实性”的限制：同毫秒全自洽body+capsule替换仍实际接受，未解决。独立信任锚须另认证恢复ADR/用户需求决定，不加第三同库hash或扩大<=时间floor损害合法同毫秒发布。
5. UI与DOM/TS完成后才scripts/app.ps1 -Mode release，构建前核磁盘/actual缓存/目标EXE零进程；不重复旧guest冒新增UI运行。31不同来源配置跨页、未到账独立金额仍缺；真实许可/抄录OCR准确率、本人金融GUI、旧真实receipt/签名发布需具体授权。外部缺口分层记录后继续总审计完整G01–G24其他授权项，不无限停G09。

G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式金融数据/本人GUI/设备及所有环境connectedAndroidTest门禁全部保持。
