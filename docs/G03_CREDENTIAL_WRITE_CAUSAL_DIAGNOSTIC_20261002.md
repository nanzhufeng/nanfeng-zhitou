# G01/G03 新身份 Windows 安全存储写入阻断：有界因果诊断

2026-10-02；MC-00/06/09/12/13。Security 负责凭据与身份初始化。当前聊天 `01a0fb2b-0573-7aa2-9535-4062bbd1feae`；原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动与收口 SQLite 只读 actual 均为 gpt-6.1-sol / medium。起始 800 汇总 / 865-uall WIP 保留，HEAD53fa319；无子代理、worktree、reset、clean。

**G01/G03 正常新身份仍为 P0 未解决。Windows 凭据写入层错误已复现，内部原因待证；不是缺用户数据/密码，不是容量原因已经证明，也不是修复或 G03 放行。** 本轮只有独立诊断脚本与文档，没有产品源码、构建或 Native 登录变更。

## 三个假设与实际对照

1. 结构/参数/Blob 导致失败：核实际 `windows-native-keyring-store 1.1.0` 的 `cred.rs::set_secret`、`utils.rs::save_credential/decode_error`，Generic / Local / 32 字节 / Flags0，空 Comment/TargetAlias 与库一致。x64 CREDENTIALW 大小80；TargetName8、LastWritten24、BlobSize32、Blob40、Persist48、Attributes56、UserName72，符合字段布局。改为零字节仍错误8，不能归因32字节过大或原脚本的空字符串差异。
2. 当前会话/持久化策略/命名空间局部异常：`CredGetSessionTypes` 成功，Generic最大持久化3；应用 Local、应用 Session、独立合成命名空间 Local 均错误8。排除仅应用目标前缀或仅 Local 参数导致的解释；不使用 Session 作为产品替代。
3. 凭据集合限额或内部资源异常：目前922个目标，其中应用命名空间910。四种配置连零字节均无法新增，是当前用户凭据集合写入层的具体阻断；没有执行释放旧条目、服务重启或其他系统干预，因此**不能证明限额、具体容量阈值或资源内部根因**。VaultSvc Running、Build26200、可用物理37865220KiB/虚拟17220852KiB仅背景证据，不证明服务内部健康或充分资源。

系统事件读取最初返回49条历史2004；独立按事件UTC二次过滤后，本线程启动2026-10-02T05:51:36Z之后实际0条，最新为2026-09-28。不把查询返回数量当近期虚拟内存告警，也不宣称完全排除未记录的系统资源异常。

官方合同：[CredWriteW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew)、[CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)、[CredGetSessionTypes](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credgetsessiontypes)。错误码8为ERROR_NOT_ENOUGH_MEMORY；API返回码不自行等同凭据数量上限。API在成功时可能替换同目标，因此脚本先用随机目标并确认1168，不写已有目标。

## 证据与保护

`.runtime/g03-credential-causal-probe.ps1` 单次完整 exit0；结构收据 `.runtime/g03-credential-causal-probe.json`。四组 WriteSuccess=false/WriteError=8、AbsentAfter=true/AfterError=1168。每次错误在同一个C#方法内紧跟原生调用捕获，避免PowerShell后续调用覆盖last-error。未读取任何blob；成功分支只确认条目存在并CredFree，finally只精确删除本次唯一目标并清零随机数组与非托管内存。本次无目标创建成功，cleanup=null表示没有新条目可删，不表示删除成功。

前后922/910计数完全相同。正式默认目录只读文件路径/size/mtime，不读取数据库；330项与本次算法摘要4C045F688F140EAE67C3CAA2A0DA04506F5B04B07F8E9B9F0C24A70E60EBE06F完全相同。**该摘要算法与旧5526ca84不同，只作本次前后比较。** 不清库、换root/身份、改分页、明文fallback、降低加密或重激活B；没有启动候选或正式程序。

`.runtime/g03-candidate-key-reference-audit.ps1` 单次 exit0；收据 `.runtime/g03-candidate-key-reference-audit.json`。只核14个既有普通候选根的代际JSON（<=2048字节），111记录、37个存在目标有明确引用、873个归属未解析、拒绝记录0。不是全机/正式资料/所有测试根的引用审计；873个**不能称孤儿或删除候选**。所有未知和有引用条目均保留。数据根和引用只是保护证据，未获任何旧凭据回收授权。

当前8个storage平台凭据测试文件均有按具体KeyId或本fixture数据根清理的Drop/显式路径，managed数据库文件名使用head.key_id，未发现其当前文件名识别为vault_id的错误。这里只是定向源码检查，不能证明历史进程异常退出、其他Native验收或旧测试从未留下条目；不以910数量归因整个集合为测试孤儿。

## 后续真实产品缺口

正常新身份界面只有“系统凭据存储不可用”。`crates/storage/src/credentials.rs::map_error` 除NoEntry外全部压成Unavailable，而锁定依赖的utils.rs::PlatformError/ decode_error保留平台错误。**下一主要产品增量是G03失败反馈的安全、可定位回执及无损初始化恢复合同**：用户应能区分安全存储写入阻断与认证错误，看到未完成初始化而非假成功，并保留同目录/同KeyId。Windows内部写入故障仍独立留为P0。

负责点：凭据边界 `credentials.rs` → `managed.rs::create/open` → Native `identity_client.rs` 的正常错误回执 → Identity设置错误呈现。先核当前keyring公开API是否可稳定取得平台类别；不任意透传error文本/秘密，不为错误分类重写加密存储或引入弱回退。最小红→绿合同应覆盖真实类错误8、未知平台错误的安全兜底、NoEntry语义、失败初始化未产生DB/initialized且保留原KeyId；恢复验证用内存故障夹具，不操作旧凭据。产品修改后才普通Release，普通候选受控失败回执/原状态保护需独立验收；环境恢复前不得称正常新身份创建/安全读回成功。

只有诊断路径确证、具体错误反馈修复可在现边界内完成；若平台类别无法稳定暴露，先保留具体接口限制并选择另一真正主要产品缺口，不把脆弱字符串猜测当持久架构。不反复重跑本次四探针、不盲登录B或重激活、不清873条。G15/G20缺Endpoint、有效成交/基金/行情/FX来源仍暂跳，OS鼠键/多DPI/安装/生产身份/长期和G01–G24整体未放行。

市场工作区100/100零skip10994.4666ms为[前轮证据](G04_WORKSPACE_PUBLIC_CONTRACT_REGRESSION_RECEIPT_20261002.md)，未重跑；普通93FF05BB/资源530FA060沿用，未作本轮新验。阶段门禁44.16%OK、workflow hard_errors=[]；阶段变化允许唯一同actual模型串行接续，不因累计raw派发。动态文档修改前快照 `.runtime/g03-causal-before-doc`。回滚仅移除本轮诊断文件/本收据并从快照恢复入口，保留全部原WIP、A/B现场和红绿证据；不改全局规则/技能/记忆。

唯一串行后继 `01a0fb3a-5373-7760-be44-c01f7141c204` 已显式gpt-6.1-sol/medium创建；SQLite主线/本线程/后继actual一致，wait_threads确认active/inProgress且开始安全错误反馈与无损初始化合同核验。本线程停止源码/测试/构建，仅交接回核。阶段最终context54.26%OK；创建前801汇总/866-uall WIP全保；因主要业务阶段变化接续，无并行编码链。
