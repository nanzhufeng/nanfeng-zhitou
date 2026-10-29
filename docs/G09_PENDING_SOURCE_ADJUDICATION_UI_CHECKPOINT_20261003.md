# G09 本人申购来源选择正常父界面检查点

2026-10-03；唯一编码者 `01a100b6-c90e-7c82-a8b9-8c1a952b871c`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/05/09/10/12/13；Import 负责来源审阅，FundOrder 仍独占订单事实。沿 [存储/恢复/认证 Native 检查点](G09_PENDING_SOURCE_ADJUDICATION_STORAGE_NATIVE_CHECKPOINT_20261003.md) 和 [裁决 ADR](ADR_G09_PENDING_SOURCE_ADJUDICATION_20261003.md)。本轮只贯通正常 FundPanel 来源选择 UI，不能宣称完整 G09 或 G01–G24 完成。

## 实现范围

正常 FundPanel → 低频申购申请来源历史 → 精确已审计来源行 → 本人选择审阅。旧配置收据可选择，但不切换当前写入配置；缺金额或截止不能选为本人声明。先按该 receipt 的精确 profile/account/source ID 读取绑定原件，核对原件 ID、SHA 与账户，再写本人理由、prepare 预览、独立勾选明确确认、confirm。当前来源及选择草稿聚合到正常父面板的 useJournalDraft、dirty/locked 和配置替换保护；有选择草稿时不得另选来源，有失联确认时不允许父配置替换或其他写入。

`FundPendingAdjudication.tsx` 复用既有 Ledger Finance Native action；`pendingAdjudicationProtocol.ts` 验证精确范围、所选 receipt/原件绑定、完整来源引用 ID/SHA 的形状与唯一性、非空理由、integer_text、真实发布前缀、当前来源数量及 evidence_current/stale 与指纹/前缀的一致关系。选择预览同来源集合指纹时额外核对已读完整 source_count，不从最多30金额代表推断全集。所有返回仍由既有认证 Native/存储语义审计拥有真实性与 SHA 计算；前端协议验证不是独立签名，也不声称能脱离后端证明每个来源内容。

失联确认保存整个原预览并锁定。仅 complete=true、精确本人账户/ID、完整同内容 frozen receipt 才解除不确定；合法当前 stale 不妨碍核实已保存旧收据，展示证据已变化。缺 complete、错 scope/SHA/前缀/理由/内容继续锁定。完整不存在则保留选择、原件及理由，撤销旧预览，不自动重提。历史按精确账户每页30条，可前后分页、完整 ById、receipt 绑定原件；无效页或精确错 ID 保留有效旧页。恢复 readonly 只读历史和原件，无 prepare/confirm 表单。

当时选择、本人理由、全部来源 receipt/SHA、当时集合/事实指纹与六类发布前缀保持可查看。当前来源冲突与 evidence_current/stale 提示在每条历史记录折叠外；明确写“此历史选择的证据仍一致；不代表唯一当前采用权威”。两种相反选择保持独立来源 conflict；不自动最新、取代、多数、相加或消差。唯一采用与修订关联仍未实现，改变须独立 ADR 及明确本人确认。设置现有 `fund_pending_source` 功能审阅同步入口建议和理由，不新增导航、常驻按键或第二套偏好键。

## 分层验证

- `.runtime/g09-adjudication-ui-public-red.log`：正常父 FundPanel 公开业务 red，实际 **0/4、4 fail、0 skip、exit1**，缺“审阅采用此申购来源”和本人历史入口；不是命令、目录或环境错误。
- `.runtime/g09-adjudication-ui-final.log`：实际 **9/9、0 skip、6.03s、exit0**。真实 `.runtime/g09-adjudication-native-dto.json` 两来源阶段的 preview/receipt/lookup/page、三来源阶段的 stale_lookup/stale_page 分开使用。覆盖正常父旧配置选择/原件/理由/明确确认、父 dirty 和替换保护、失联锁定/错完整内容拒/精确 stale 回读/完整不存在、相反选择 evidence_current 仍 conflict、只读恢复形态、原件 SHA/账户拒、理由编辑撤预览、数值 Number/缺引用/重复/错范围/未知字段拒、错误历史页保留、精确错 ID/不存在与功能审阅。
- 30条分页合同只对真实 Native 语义记录构造 ID 变化的合成分页信封，用于前台游标与有界 DOM 验证；不是34条真实存储记录或加密恢复的替代证据。真实34条存储和恢复证据仍在上一检查点。
- 相邻七组 `.runtime/g09-adjudication-adjacent-*.log`：PendingSource **12/12**、FundDraftLifecycle **6/6**、FundAccountCash **5/5**、FundHistory **5/5**、FundOriginalArchive **5/5**、FundManualOriginal **3/3**、JournalDraftLifecycle **1/1**，合计 **37/37、0 skip**；每组 node 2048、单组串行。`.runtime/g09-adjudication-ui-ts-final.log` tsc --noEmit **exit0**。
- 上一存储/Native/恢复20文件 SHA manifest 本轮实际 verify 零差；本轮没有改 Rust 或重跑旧 Native/storage 合同，不将旧数据冒本轮新金融运行。
- 普通 `scripts/app.ps1 -Mode release` **exit0**，Rust release 编译日志 **1m03s**。`.runtime/g09-adjudication-ui-before-build.json` 冻结 **747** 源码/配置输入，`.runtime/g09-adjudication-ui-binding.json` 实核 sourceDifferences=[]、EXE SHA 一致。普通 GUI EXE **8E6004221997A310B25F606E853539EBC1CA0C13920EAC72EE06E316CE0F07FD**，资源 **60E9EEDAF7E97617139FB4575ED275F13302117BA2AC58670D1530B24FF6B475**。既有15编译 warnings 和 OpenSSL 缺 PDB linker warning 不扩张处理；未生成安装包、未签名或发布。
- `.runtime/g09-adjudication-ui-guest-window.json`、guest-page：全新隔离候选，真实窗口标题“南枫智投 · 普通候选”、handle/Responding，11导航、设置、**960×760**、FoundationProbe=false、访客不暴露本人功能偏好均通过。应用 PID **115284**、隐藏 helper **140768** 已精确回收，5969/14596监听 **0**。此为新源码绑定普通窗口访客 smoke，不是本人金融业务 GUI。
- `.runtime/g09-pending-storage-protection.json` 本轮前后实核 **25 protected 文件/四正式根330 metadata 零差**。三动态入口先捕获整个旧字节，后续只前置摘要并验证 suffix SHA；所有 WIP 保留，不复开旧A、不盲激活B。

## 后续完整主线

本轮阶段门禁实际 **52.56% OK** 后停止全部产品操作，仅文档证据收口。UI新 **31 文件 SHA verify 零差**；三入口旧 **961335/133738/138609** 字节 suffix 均 preserved=true，status **1026/deleted0**。阶段变化创建唯一串行后继 **01a100c9-1f7e-7ed3-88d9-f28200ee2361**；派发前动态原主线实际 gpt-6.1-sol/medium 并显式双参数，创建后返回真实 ID 的门禁 exit0/targetVerified=true；主动 wait_threads 实见 active/inProgress/error=null 和启动核验说明。该后继继续完整 G01–G24，本线程不再产品操作。未来模型仍须动态核，不固定本轮值；没有 subagent、并行 coder 或第二编码链。

本轮来源裁决 UI 工程闭环已验证；本人实际来源格式许可/抄录准确率、本人业务 GUI、旧发行 receipt 字节、唯一采用修订关联与完整在途仍未验。下一继续 [完整 G01–G24 总审计](MASTER_PLAN_IMPLEMENTATION_GAP_AUDIT_20260919.md) 的未闭合项：先核对 G09 五平台/已声明支持输入矩阵与原件/份额/成本/现金/在途的实际证据缺口，选择一个未闭合的本地纵向合同，不把上述本人资料与权限缺口伪造完成，也不擅自实现唯一采用取代。若某项只剩本人或外部授权，记具体边界并继续其他已授权 G 项，不缩为裁决任务。

每命令显式真实 checkout 或 UI 子目录 workdir；禁父 Git、subagent/并行 coder/worktree/reset/clean/整树缓存复制。所有源码/测试/文档/临时脚本手工 apply_patch；启动/阶段/接续用 env CODEX_THREAD_ID 实际 ID 对原始主线动态 model/thinking 重核，exit0且targetVerified=true。60%仅收口当前，70%前紧凑唯一串行接续；Node每子进程2048单组串行，超限或超时立即停止排查。Rust固定 D 缓存经 cargo.ps1/jobs1/8MiB/testthreads1，App用 app.ps1 release；真实金融数据/凭据/provider外发/设备/所有环境永久 connected*AndroidTest/G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback等既有门禁保持。
