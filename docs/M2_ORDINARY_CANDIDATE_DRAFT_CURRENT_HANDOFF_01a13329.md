# M2 普通研究候选：未保存正文与未知保存的重建连续性

2026-10-13 11:26 +08:00；唯一writer `01a13329-5219-7e02-a2ec-4e0a578459c0`，ROOT `01a08ba0-6c5c-7be1-939c-23b22d970eac`只读协调。完整MC00–18／11模块／G01–24／M0–M5仍Active。本阶段只完成普通研究候选的源码、实际页面消费者与有界存储合同；不是全部草稿、折叠设备或MASTER完成。短状态见[PROJECT_STATUS](PROJECT_STATUS.md)，旧设备与位置证据分别沿[M2设备交接](M2_DEVICE_RESEARCH_RECOVERY_CURRENT_HANDOFF_01a13309.md)和[研究位置交接](M2_ORDINARY_RESEARCH_POSITION_CURRENT_HANDOFF_01a132f4.md)。

## 实际问题、所有者与闭环

普通ResearchPanel原来只恢复locator/query/source。ResearchCandidateForm已有私有编辑检查点，但普通消费者没有对应上下文，正文随组件重建丢失。真实OrdinaryResearch消费者在恢复同证券/研究后，候选标题从明确输入变为空，m2-ordinary-draft-behavior-red-01a13329.log真实失败。另发现候选pendingFact没有进入onUncertainChange，导航/生命周期只收到false；m2-ordinary-draft-unknown-red-01a13329.log真实失败。

MC03/12/13/14/15/18、M2/G04：Research拥有候选/证据/已保存与冻结事实，OrdinaryResearchDraft拥有普通未提交编辑状态。普通页面沿原研究证券、研究分支、候选、人工JSON、明确授权保存及读取报告，使用独立OrdinaryResearchDraftContext；不会向PrivateDraftContext供给普通正文。共享检查点只复用排队、世代和回执核对机制，private默认上下文及原恢复顺序保留。

本机WebView普通localStorage键nanfeng.ordinary-research-drafts.v1加编码namespace，仅存普通候选typed input、范围、revision及typed candidate pending identity。普通内容不宣称加密；私人加密档案、金融资料、凭据、access_id、预览/确认令牌均不进入该协议。正式业务事实仍由原ordinary_research_action/Research领域校验保存，不把编辑存储当业务写授权；本轮没有Rust或数据库变更。

编辑即通过公开适配器写入并精确读回后报告保存；读取/写入失败保留正文并明确失败，低频“重读普通候选草稿”沿原编辑器。候选输入恢复后仍需重新准备、勾选授权并人工保存；生成的未提交JSON、预览和授权不恢复。旧研究位置不存在时可从当前namespace候选范围重读原证券；新研究尚未有事实的分支须由同owner草稿范围核实，不伪造正式研究。

未知保存先持久化原候选身份，再走唯一research_save。检查点写入失败时业务未发送，仍作为待核对保守处理；人工原ID核对后，只有重新读回本机同scope/revision及原snapshot（或核实本次目标状态）才解除失败标记，保留新输入，不清别人的正文、不自动重发。重建只恢复原ID和输入，先读取原scope全部事实：精确已保存→清除该编辑检查点；同ID内容不符→保留并拒绝清除；确实未找到→仅清pending身份，保留正文和同ID，仍需人工审阅重试或明确丢弃。candidate/publication/question的unknown一起通知原导航消费者，不自动重发业务、AI或发布。

原有本人审阅人工候选JSON也先严格转换到同typed输入、核scope/author/全部字段和证据映射，再沿同检查点保存；不新设任意命令接口。其成功后按实际候选ID重建编辑器，避免把已保存JSON正文重新存成未提交草稿。

## 协议和生命周期

- namespace/字段集合/version/owner/catalog/entity/thesis/branch、输入字符串/链接/重复ID及typed pending字段严格核验；base_publication与created_ms必须类型合法。pending正文/各行/证据立场与原input一致；恢复还核基础正式版本存在以及当前证据ID与领域指纹精确。坏数据保留，不静默迁移或覆盖。
- 每份snapshot≤192KiB、整个namespace≤1MiB，最多32个活跃正文/未决候选；只核对成功或本人明确丢弃的范围被删除。未决时禁丢弃，须先原ID读回。
- namespace-wide单调clock为不存在范围也提供版本。清除释放槽位且提高clock，旧scope revision不能再写回，其他namespace独立。40个历史创建/清除循环后仍可正常保存32个活跃草稿；第33个拒绝且原bytes保持。不会为腾槽位删除仍有正文或未决候选。
- 此CAS证明限同WebView串行公开适配器和已测旧writer/revision边界；没有验证不同进程/WebView同时竞争localStorage或物理断电持久性，不冒称跨进程原子事务。
- 迟到Native读回不能覆盖新选择/编辑或跨namespace。存储失败后重读不会以旧保存输入替换本次新输入。readonly普通消费者不供给可写草稿上下文。

原research功能审阅mobile_research_evidence_publication已更新本机普通候选恢复、未知核对及低频重读/丢弃；无新常驻导航或手机视觉稿，五底/头像全11模块/白卡正常橙保持。

## 最后生产修改后的证据

- **9/9、0skip**：m2-ordinary-draft-recovery-final-01a13329.log，总7.5450487秒。真正OrdinaryResearch页面：既有候选编辑→重建→原输入→明确丢弃；新研究未保存输入和证据立场重建→重新准备/本人授权→丢回执后的原ID恢复→同ID不符保留→精确核对清除，完整已发布Frozen publications保持；未提交保存的原ID读取后保留输入再明确丢弃；原人工候选JSON一次明确保存→精确读回→检查点清除。另覆盖namespace、40历史/32活跃/旧写拒绝、格式/损坏/上限、存储读写失败保真、迟到新输入，以及未决检查点写失败不发业务→人工精确未保存核对→保留正文可丢弃。
- **1/1、0skip**：m2-ordinary-draft-recovery-private-adjacent-01a13329.log，总5.2240194秒；最后共享hook失败恢复修复后的原私人候选未知读回。
- 当时 **7/7、0skip**：m2-ordinary-draft-accepted-adjacent-01a13329.log，总16.087623秒。原普通阅读/冻结发布/位置边界2、原私人候选未知恢复1、原publication正常/外owner/丢回执/未提交4。
- TS最终exit0：m2-ordinary-draft-final-current-ts-01a13329.log。Node每个进程2048MiB、test-concurrency=1、串行，未运行全套矩阵；Vite正常重新优化提示无EPERM/端口诊断。
- 较早15/15与6/6分别在adjacent及adjacent-final日志，只用于当时版本，不覆盖随后新增人工JSON兼容修复。其后普通失败恢复helper新增后主矩阵9/9、私人1/1及最终TS为最新；其余7项结果只按未变逻辑范围引用，不冒称重新运行。最后仅同步两处普通恢复反馈，避免仍称候选正文不会恢复。

真实Native边界由既有隔离原生研究响应fixture与有界invoke适配替代；DOM、React消费者、草稿localStorage与共享编辑/核对生产逻辑实际运行。不是本轮真实Android用户输入。所有runtime证据位于.runtime/android-identity-qa。

## 保留的红灯与命令事实

初次red夹具误引用actual.publication，随后改为既有fixture真实preview路径才得到原标题空的目标RED；不冒称初次环境错误为产品红灯。unknown传播红是真正consumer断言false不符true。人工JSON补测曾实际失败于保存后编辑标题仍非空，修正仅按实际候选ID清除后转绿。未决检查点失败恢复又真实RED于人工核对后unknown仍true，m2-ordinary-draft-pending-storage-red-01a13329.log，按同scope/revision/原snapshot重读后GREEN。相关red/behavior-red/unknown-red/all-final及最新recovery-final矩阵全部保留。

起始门禁误猜session文件名失败，按只读SQLite实际rollout_path后通过原JS/CLI，未改阈值/权限。两次相邻测试误从repo根执行，首错误在原任务输出、后者m2-ordinary-draft-publication-wrong-cwd-01a13329.log；随后明确apps/desktop-mobile执行最终7/7，不称误命令通过。一次只读文本定位辅助StopIteration/JSON解析在编辑前停止，未改源码或弱化消费者断言。

## 构建、设备与剩余缺口

本轮没有启动App/Android构建、AVD、安装、PIN/设备输入、DB注入或业务AVD写入；没有live handle。上一1ccd APK／Android Debug signer及8owner/4KV/Appcold只代表前一源码，不能外推这批生产修改。没有为重复已失败select/PIN/boot路径重打包；下一如准备真实QA，先按现有生产绑定/Job门禁一次普通构建，再找新的安全真实原生输入证据路径。当前设备候选正文/折叠/重建恢复 **NOT RUN**，前轮select选项a11y缺口保留。

普通原件附件/证据输入/问题/日志等其他未保存正文、publication未知检查点、全草稿、真实折叠/外屏IME/完整视觉、ARM当前包/长期使用、生产IBKR材料和正式issuer仍按相应层待核验。不得把本候选增量当M2/G04或整个MASTER放行。旧Trichrome SIGSEGV及两个Job PARTIAL保留。

## 收口与下一步

开始1830all WIP全保；新增ordinary草稿模块/消费者测试2项，收尾1833（原1830加普通草稿模块/测试/本交接3项）。HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY/codex/v00-foundation；无commit/push/外发/reset/clean/stash/DB回退/主设备/connected测试/全局规则或记忆修改。

最后阶段原JS/CLI：OK/context48.08%/effective174029；起止check-codex-task-model与ROOT modelMatched/permissionsMatched/targetVerified全部true，gpt-6.1-sol/medium/never/disabled。官方父状态、真UTC和完整archivehash按原门禁刷新，security_settings_changed=false；累计raw仅诊断，不改计数/时间/阈值。

动态快照m2-ordinary-draft-before-status-01a13329。回滚仅逐项撤本轮普通草稿模块/消费者provider、共享hook的ordinary扩展、scope恢复、unknown通知、人工JSON兼容、原research说明及本轮测试，保全部旧WIP/业务和证据，不整文件Git还原。本机草稿新键属未提交输入，回滚不可自动删除正文。

本阶段完成后停止源码/测试/构建/设备，交ROOT唯一串行续派，不自建后继或子代理。下一按MC15/18选择普通原件/证据未保存输入或publication unknown的一个完整连续性主能力；如安全设备输入路径具备，可把当前候选增量与一次新QA构建/设备恢复合并验证。不重复已绿候选矩阵/旧安装/PIN/boot。
