# G09 申购来源历史发现、只读原件与恢复语义风险检查点

2026-10-03；唯一编码者 `01a1005e-1ab6-7390-9deb-bea10cdc731c`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/05/09/10/12/13，沿 [历史发现ADR](ADR_G09_PENDING_SOURCE_HISTORY_DISCOVERY_20261003.md)、[来源口径ADR](ADR_G09_PENDING_APPLICATION_SOURCE_20261003.md) 和 [上一正常界面检查点](G09_PENDING_SOURCE_UI_CHECKPOINT_20261003.md)。**完整跨来源冲突提示与本人裁决、本人业务 GUI、实际资料准确率、G09 和 G01–G24 均未完成。**

## 本轮用户结果与领域边界

旧 fund_view 只暴露当前 profile，旧收据不能靠用户另查32位 ID 才找回。新增存储 `fund_pending_source_profiles` 从精确本人 FundAccount 的已审计且知识截止内收据汇集实际配置版本；每页30，显示配置日期、最新来源确认日期与数量，精确 profile ID 游标。版本按不可变 configured_ms 与 ID 排序，后来的同配置来源确认不重排。正常 FundPanel 原低频区读取真实列表后本人选择版本，再调用精确 Page/ById；历史范围、当前写入 profile 和失联预览核对独立。换历史范围清页、精确ID、原件和游标， readonly 无写表单。额外手填精确ID只作精确查询能力，不冒可发现性完成。

旧原件普通入口受 current_scope 拒绝。新 `fund_pending_source_original` 仅以精确 profile/account/receipt ID 读取该已确认、已审计收据绑定的原件；重新审计冻结输入、原文/SHA，禁止任意 original ID、异账户与未来收据。Native 两个新只读动作沿 narrow_finance 身份/会话/Offline和恢复白名单，正常 Ledger 父背景读白名单同步；原件新增与修改仍用原 current_scope，旧配置不能晚录新来源。正常旧版本→旧收据→读原件→展开 ResearchDocumentPreview 正文已接通；设置功能审阅同步入口、去留理由与未验范围，无新导航/常驻操作。

Import 持有来源，FundOrder 持有请求/确认/撤单，结算及唯一现金负责人继续独立。两个独立原件声明99.5与101，本地同一100请求分别产生 +0.5 和 -1，收据各自保持，不相加、不覆盖、不多数决、不自动写订单/现金。此合同**只证明独立保留**，没有实现跨来源冲突读模型/界面提示/本人裁决；下一必须继续该真实缺口。另配置同账户范围不完整保持 Unknown，不把旧请求过滤成零。

## 本轮实际证据

- 启动/阶段动态模型门禁 exit0、targetVerified=true，实际本线程与原主线当时均 gpt-6.1-sol/medium；下一必须重读，不能永久固定。
- 首公开 DOM red：旧配置精确查询字段不存在；最小输入实现8/8后识别仍隐藏版本，补真正配置发现 API。公开 API-red 缺 `fund_pending_source_profiles`。随后真实同账户两版存储例证明新配置 Unknown、旧收据重开仍可查、异profile/账户/游标拒绝；不修改旧冻结comparison。
- `.runtime/g09-pending-history-storage-final.log` 最终 exit0，**10/10、零ignored、15.15s**：新独立相反来源、两版同账户、34真实配置30/4分页/重复页/返回/后加当前版本来源不漏重/旧配置晚录写拒绝；35来源30/5跨页，后来发布业务175确认，全部旧receipt仍100/+0.5，current0/-99.5，重开/无现金写入。请求 now210而完整当前前缀含250事实时显式拒绝，不宣称支持旧知识时点的current分页。首次该新增断言错误假定允许旧now，发现现有拒绝边界后改为明确拒绝合同；不是跳过、不能冒已实现历史知识分页。
- `.runtime/g09-pending-history-native-final.log` **--lib实际1/1、零ignored、1.15s、exit0**，8MiB子线程：真实新旧profile，发现列表时间integer_text，异会话/异身份/异账户与锁定拒绝、Offline重开可读；普通旧原件拒绝，新receipt绑定返回精确原文/SHA，错profile拒绝；同Keys实际加密恢复只读与重开后列表、旧原件仍一致，prepare/confirm仍拒绝。新增原件断言曾因 Value/Original 类型比较编译失败，已用真实序列化值修正，不冒产品业务红。
- `.runtime/g09-pending-history-native-dto.json` 为真实 Native 新旧profile、profiles/page/lookup/original 独立事实源；前一 `g09-pending-native-dto.json` 也因真实合同重跑更新，旧15/12 manifest仅保留历史基线，不能再称当前零差。本轮新manifest覆盖改动/DTO/最终日志。
- `.runtime/g09-pending-history-ui-final.log` **10/10、零skip、6.73s、exit0**：正常父面板读取真实新旧配置列表，不手填ID选择旧版→收据→原件SHA并展开实际正文；错账户/Number时间/重复版本/过大页拒绝且保既有有效列表；历史选择不变当前写入，失联核对始终用原preview profile且历史输入锁定；相邻原有草稿/readonly/整数极值/父Ledger入口合同保持。首次正文断言未展开折叠，修正为实际toggle后读正文，未删断言。日期显示可读UTC日期，超出Date范围保精确原整数。
- TypeScript exit0，`.runtime/g09-pending-history-ts.log` 无诊断。相邻DOM六组实际 **28/28、零skip**，`.runtime/g09-pending-history-adjacent-*.log`：现金5、草稿6、结算4、原件5、成本3、历史5。成本沿既有真实snapshot环境且finally恢复；Node每子进程2048/单组串行。
- 新 unit合同 `.runtime/g09-pending-malicious-package.log` **--lib实际1/1、零ignored、1.54s、exit0**：仅测试代码中的隔离数据与内存Keys，分别改comparison和facts_fingerprint，重算previewID、receiptID、bodySHA后低层生成真正新加密包与恢复材料；公开 VerifiedBackup 成功通过加密/Schema/关系/manifest完整性，再调用真实 financial_recovery::prepare。两次尝试均被金融语义审计拒绝、无工作区发布、既有sentinel字节保留、临时文件清理、原现金事件不变。不是仅损坏/截断字节；范围仅这两个字段，不冒所有恶意语义攻击或真实凭据恢复。

## 新普通Windows程序与保护

构建前C盘约61.96GB、D盘436.06GB可用，CARGO_TARGET_DIR无冲突，app.ps1真实Plan使用唯一D:/CodexBuildCache/nanfeng-zhitou-target，目标EXE进程0。jobs1/8MiB，Node临时2048，finally恢复环境；不复制缓存。`.runtime/g09-pending-history-before-build.json` 冻结**740**源码/配置（含新增cfg(test)恢复合同）；不是全部外部依赖或完整测试树冻结。唯一 `scripts/app.ps1 -Mode release`、真实session38656最终exit0/BUILD_EXIT=0，Cargo release1m02s；日志 `.runtime/g09-pending-history-release-build.log`，已有unused与OpenSSL缺PDB warning，未扩张修复。

新 EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe` SHA256 **AEC3889F844369501D2FC56991B7A1DF39350969881857C34FEECE3A1FC86C5B**；资源 **E69A9D475C69D0E62EDA68A3C83E42CB44B8899575A86A41C4B57C10E7384E9E**。`.runtime/g09-pending-history-binding.json` 保存新鲜receipt副本，740输入零差、EXE实读SHA一致；旧A5B5/7E84只绑定上阶段，不绑定当前源码。没有打包、签名、安装升级或外部发布。

全新先核不存在的 `.runtime/g09-pending-history-guest-01a1005e/data` 普通guest，真实标题“南枫智投 · 普通候选”、handle69935314/Responding=true、960×760、11导航/设置/Probe=false。`.runtime/g09-pending-history-guest-run.log/page.json/window.json` 保留真实结果；PID119712/隐藏所属helper58736精确finally回收，5969/14596监听0。不是本人登录来源业务UI或完整业务验收。25protected SHA/bytes、四正式根330元信息零差，status1015/deleted0（下一现场重新核），全部WIP保留。

## 下一唯一主线

本编码者61.27%后停止全部产品操作，66.20%动态核主线gpt-6.1-sol/medium并显式传参，创建唯一 local 后继 **01a1007d-f6ba-75d2-a61e-d39bcbc6e8cd**。真实目标回读exit0/targetVerified=true；主动wait快照见active/inProgress，已经开始真实checkout、模型门禁与本检查点核验。旧编码者仅完成文档证据收口，不再产品操作，无第二编码者或subagent。三入口整旧suffix957932/129825/135364B均preserved=true；前置补丁一度追加末尾，已修正为真实首行锚点，旧字节未损。两个短诊断命令分别遇终端GBK与括号错误，改手工apply_patch只读检查脚本定位后修正，未触碰产品或正式数据。

继续同一G09跨来源冲突闭环：同精确账户/币种/申请basis/业务截止但不同原件金额不一致，应有公开当前冲突读模型和正常UI提示；缺金额为未知、等价重复不虚假冲突、跨截止/币种/账户不混算。旧冻结comparison/receipt原字节不改，当时与current分开，不自动裁决权威或写订单/结算/现金；冻结来源语义变化先ADR。先独立公开业务red，沿Import唯一负责者贯通存储→认证Native→真实DTO→正常父UI/功能审阅。然后按完整总审计继续其他G项，不以本轮绿/guest绿停或宣称G09/G01–G24完成。

已验的34配置/35来源分页和上述两字段恶意认证包风险可沿当前25+产物新manifest证据，不无理由重跑；正常软件已经重新绑定当前源码并普通guest实际启动，不重复当前Release/guest。本人实际来源格式许可/准确率、本人业务GUI、旧发行receipt字节仍待授权。旧A禁复开、B不盲激活；G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式金融数据/设备与永久connectedAndroidTest禁令均保持。

每命令显式真实checkout或apps/desktop-mobile workdir，禁父Git、subagent/并行coder/worktree/reset/clean/整树缓存复制；源码/测试/文档/临时脚本统一手工apply_patch。60%收当前闭环不扩张、70%前紧凑唯一串行接续；启动/阶段/接续用env CODEX_THREAD_ID真实ID重核原主线当前model/thinking，exit0且targetVerified=true才能继续，不固定默认或降级。后继启动后本编码者不再产品操作，原主线只读协调无需回复。
