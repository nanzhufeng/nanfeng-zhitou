# G09 待确认申购来源正常界面检查点

2026-10-03；唯一编码者 `01a10044-f060-7d72-8fde-e6a79bd5d809`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。对应 MC-00/05/09/10/12/13，范围沿 [来源 ADR](ADR_G09_PENDING_APPLICATION_SOURCE_20261003.md) 与 [存储/Native 检查点](G09_PENDING_SOURCE_STORAGE_NATIVE_CHECKPOINT_20261003.md)。本阶段完成正常前台接入与隔离 DOM 合同；**本人资料、业务 GUI、完整在途、G09 和 G01–G24 均未完成**。

## 唯一业务链与入口

Import 仍拥有来源声明，FundOrder 拥有请求/正式确认/撤单，FundSettlement 和唯一现金负责人拥有实际到账。`FundPendingSource.tsx` 进入原有 FundPanel 当前独立账户的低频折叠区，没有新导航或常驻按键；设置 `featureReviewCatalog.ts` 增加入口、去留建议及理由。原件抄录不证明平台真实性或本人准确率。

本人选择精确原件、显式账户、三位大写币种、定位与对应理由；申请金额和业务截止缺失可送 null，Unknown 不补零。仅 `pending_subscribe_requested_amount`，不把估算、赎回份额、结算或现金当申请。预览展示原件 ID/SHA、双截止、请求 ID、当时配置/事实/输入指纹及精确差额；当时和当前比较分别消费 Native DTO，不在页面另算金融结果。时间/发布序列按整数文本保存并以 BigInt 校验 i64 范围，不经过 JS Number。业务截止表单按 UTC 毫秒精确填写。

复用 useJournalDraft 及 FundPanel dirty/lock/替换确认；保存期间阻断原件及其他来源写入。取消更换保留稿，明确丢弃后只重建本面板对应草稿。确认前修改输入撤销预览与复选；成功只清来源草稿。丢失响应锁定精确 preview ID；ById 必须带原 preview 的 profile_id/account/id，complete=true 且完整同内容 receipt 才清稿。缺 complete、缺 item、错内容继续锁定；明确 item=null 撤预览、保输入、不自动重提。Page/精确查询带当前精确 profile_id/account，不接受错配置版本、错 ID、过大页或重复游标。每页30条，保留前后游标；readonly 正常父面板仅读历史，没有写表单。

Ledger 父入口展开、聚焦同一 FundOrderPanel，标出本人账户；身份或资料库改变清目标。订单来源列表只选对应账户声明，金额/理由/来源 ID 不自动填写，既有订单与独立确认历史保持原入口审阅。补录、撤单及正式确认仍由本人独立填写，不写订单候选或现金。来源历史纯读动作加入 Ledger 背景读取白名单，认证与恢复权限仍归 Native。

## 本轮真实验证

- 首个业务 red：正常 FundPanel 没有来源审阅 aria 入口；父入口第二 red：正常 Ledger 缺既有订单审阅回调。随后最小实现通过。
- `.runtime/g09-pending-ui-final.log` exit0：7/7，零 skipped，5710.109ms。正常父面板以真实 `.runtime/g09-pending-native-dto.json` preview/receipt/lookup/page/original/profile 消费，覆盖改字段撤预览、失败保稿、同 ID 错内容/不完整/缺 item 继续锁定、完整不存在、正常成功、替换继续/丢弃、readonly 游标与精确查询、错配置/过大页/重复游标、真实 Ledger 父入口及空金额/依据。只断言 callback 的例子不是唯一父入口证据。
- JS 合同验证 JSON string round-trip 的 9007199254740993/9223372036854775807，Number DTO、非整数、指数、负数、前导零、i64 越界拒绝；无效表单不向 Native prepare 发送。缺值/错误 DTO 为单独协议变体 fixture，不冒实际 Native 金融预期。Unknown 映射按 core 的实际四 reason 中文解释，未实现来源冲突策略不宣称已验。
- TypeScript `node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit` exit0。Windows 文件大小写不敏感曾使组件/helper 同名解析成 undefined，helper 已改为 `pendingSourceProtocol.ts`；这不是业务 red。
- 相邻 DOM 28/28 零 skipped：现金5、基金草稿6、结算恢复4、原件5、来源成本3、历史5。最终 Ledger 变动后现金5和草稿6再次通过。成本第三项首次因未设置 `NANFENG_FUND_COST_SNAPSHOT` 失败，随后用现有真实 `g09-cost-native-snapshot.json`，finally 恢复环境后3/3；未改断言、未跳过。
- 上阶段12文件存储/Native SHA manifest 本轮 verify 零差；没有重跑旧 Rust 6/6 冒新结果。`.runtime/g09-pending-ui-evidence.json` 绑定7源码/合同、实际 Native DTO、最新 UI 日志与6组相邻日志，需 capture 后 verify。
- `.runtime/g09-pending-storage-protection.json` 当前25文件 SHA/bytes、四正式根330元信息零差；所有 WIP 保留，阶段实核 status1013/deleted0（数量后续以现场为准）。本人业务 GUI 未验；此前现金 8F60D3D8/FF98840C 不绑定当前申购来源源码。

## 本轮正常 Windows 程序

构建前实核 C盘约62.94GB、D盘438.02GB可用，未设置冲突的 CARGO_TARGET_DIR，app.ps1 的真实 plan 使用唯一 `D:/CodexBuildCache/nanfeng-zhitou-target`；运行产品 EXE 为0。jobs1/8MiB，Node 临时2048上限，finally 恢复环境，未复制缓存。`.runtime/g09-pending-source-before-build.json` 冻结739项源码/配置（沿既有冻结清单，包含 src 下相关合同）；显式核对8个 pending core/storage/Native/UI/protocol/canonical入口。它不是全部外部依赖或完整测试树冻结。

首次 Release 日志 Tee 相对路径在 app.ps1 Push-Location 后指到错误目录，命令 exit1；当时 Cargo 仍存在，未立即重复构建。核实旧进程全结束、新EXE/receipt尚未生成后，改绝对日志路径再经同一 `scripts/app.ps1 -Mode release`，`.runtime/g09-pending-release-build.log` 和原 exec session62353 completion 均最终 exit0/BUILD_EXIT=0，2m08s。先前过早 after 生成的 binding 仍是旧现金收据，不能作本轮证据；脚本增加 receipt mtime 大于 freeze 的门禁，真正 exit0后已重新 after 覆盖，739输入零差。现有 bin/lib同名、unused/dead_code与OpenSSL缺PDB warning未阻断构建，未扩张修复。

普通GUI EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe` SHA256 `A5B5B889D50870655F84B747E78FA961DC2EEA8B73C1786CB92E78DDA2C9EA3D`，资源指纹 `7E84FB6E0F82B8C335071E84A9EDD728936E679C2710B268E394D34CF7976594`。`.runtime/windows-release-build.json` 与 `.runtime/g09-pending-source-binding.json` 实核 EXE SHA一致、新鲜receipt与739文件零差；没有打包、签名、安装升级或外部发布。

`.runtime/g09-pending-guest-run.log` exit0，全新先确认不存在的 `.runtime/g09-pending-guest-01a10044/data`。真实标题“南枫智投 · 普通候选”、窗口handle122496028、Responding=true，960×760、11导航、设置、Probe=false；guest不暴露本人功能审阅。`.runtime/g09-pending-guest-page.json` 与 `guest-window.json` 保留实际收据。PID147524与所属隐藏身份helper147872（helperWindow0）均在finally回收，5968/14595监听0。普通guest不是本人登录申购来源业务验收，未授权使用正式资料。

## 下一唯一闭环与未验边界

继续同一 G09 来源专项：重复/冲突来源、同账户跨配置版本、晚录早业务截止的30条分页及持久化/加密恢复包语义风险。当前 storage 逐条保存来源，比较由单 Source 与冻结订单事实产生；不得仅凭同 ID 幂等或34条同金额分页宣称“不同来源冲突已处理”。跨配置范围返回不完整 Unknown 的实现须独立业务样例验证；旧配置的来源历史查询仍要求精确旧 profile，当前正常父面板仅暴露 fund_view 账户的当前 profile，这个历史版本入口限制须按实际能力处理，不能隐藏旧记录或补零。

本轮正常UI软件已构建并实际普通guest启动；不要重复本轮构建/guest。继续公开行为合同与独立样例收敛上述风险，必要的冻结来源口径变化先 ADR，沿唯一领域所有者实现；新产品改动后再绑定其实际构建，真实资料仍须本人授权。损坏包完整性不等于重新认证恶意包的语义恢复验证；原件实际格式许可/准确率与旧发行 receipt 字节仍待，不以局部合同冒完整 G09。

本轮61.49%门禁后仅完成已在运行的Release/当前普通guest闭环，没有新增产品源码/测试分支；62.86%停止全部产品操作，只做证据和唯一串行接续。三动态入口前置本检查点，旧全部字节须以 `.runtime/g09-pending-ui-entry-before/after.json` 整suffix核验保留。下位重新读主线动态模型，不能用本轮gpt-6.1-sol/medium永久固定。原主线只读协调，无需回复。

64.44%文档收口后创建唯一后继 `01a1005e-1ab6-7390-9deb-bea10cdc731c`；创建前动态读取原主线 gpt-6.1-sol/medium 并显式传 model/thinking，返回真实ID后门禁 exit0/targetVerified=true。主动 wait_threads 快照确认该后继 active/inProgress，已开始核验门禁与最新交接。此前编码者不再产品操作；无第二编码者、无 subagent。三入口整个旧suffix956699/128660/134290B均 preserved=true，UI15SHA继续verify零差。

每命令显式真实 checkout 或 apps/desktop-mobile workdir；禁止父 Git、subagent、并行 coder、worktree/reset/clean、整树缓存复制。所有源码/测试/文档/临时脚本手工 apply_patch。开始/阶段/接续以 env CODEX_THREAD_ID 真实 ID 重核原主线当前 model/thinking，exit0且 targetVerified=true。60%收口当前，70%前紧凑唯一串行接续；不降级或重复编码链。Rust cargo.ps1 固定 D 盘缓存/jobs1/8MiB/testthreads1；大型构建先空间/实际缓存/EXE进程，App仅 app.ps1 -Mode release；Node每子进程2048单组串行。旧A/B/G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式数据/设备及永久 connected*AndroidTest 禁令保持。
