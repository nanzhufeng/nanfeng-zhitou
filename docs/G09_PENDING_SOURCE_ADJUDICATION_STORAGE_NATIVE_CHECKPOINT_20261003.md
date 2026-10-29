# G09 本人来源裁决存储、恢复与认证 Native 检查点

2026-10-03；唯一编码者 `01a10090-29d5-7a60-a97f-a54175494add`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/05/09/10/12/13；沿 [裁决ADR](ADR_G09_PENDING_SOURCE_ADJUDICATION_20261003.md) 和 [上一冲突读模型检查点](G09_PENDING_SOURCE_CONFLICT_READ_CHECKPOINT_20261003.md)。正常裁决UI、本人业务GUI、真实资料许可准确率、唯一当前采用/修订关联、G09和G01–G24均未完成。

## 实现及边界

Import `fund_pending_source::adjudication` 独立不可变审阅记录，通过已审计精确来源receipt选择已知申请量/业务截止，并绑定精确配置、FundAccount、币种、basis、原件ID/SHA、本人非空理由、全部同范围receipt/SHA列表与来源集合指纹。保存真实来源表/profile表rowid前缀及订单四类前缀、冻结事实指纹；不拿最多30金额代表冒全集。prepare→明确本人confirm事务复核→同ID完整内容幂等receipt→complete ById精确查及精确账户30条Page。时间/序列全部integer_text，非法极值先校验防溢出。

当前独立重算，新增同毫秒/同金额收据、新配置或缺金额来源、订单事实变化均不能让旧审阅冒当前证据。历史选择/理由/全集保真，`evidence_current`仅指仍绑定当前来源与知识前缀，不代表唯一权威；同范围99.5/101两种本人选择可同时绑定，独立来源冲突仍conflict。不自动采用最新、多数、相加或取代。未知金额/截止不能作为所选声明；选定明确范围内其他缺金额保留计数，缺截止不猜入范围。

新增独立表由既有事务惰性安装，Schema版本不变；旧Source/Preview/Receipt v1字节、订单、结算和现金不改。既有source-only金融审计字节在没有裁决记录时保持；有裁决则追加审计并复算当时真实前缀/完整来源/所选原件和金额。备份恢复沿既有金融语义审计，恢复只读禁止prepare/confirm。

Native在既有Ledger Finance认证通道增加prepare/confirm/Page/ById，不建立新通道。恢复白名单仅Page/ById，写入保持financial_writable与身份/会话门禁。真实DTO沿旧认证合同输出，不能手工模拟。

风险追加：来源前缀缩短、重算全部引用/SHA/ID仍漏掉审阅前已知来源的公开恢复red已复现；同类配置前缀red也复现。修复拒遗漏严格早于reviewed_ms已知来源及已审计配置；订单发布日期只用已审计身份事实recorded_ms/received_ms，拒隐藏facts rowid或对应精确规范orders/confirmations/terminations ID，不以业务日期推发布日期。合法同毫秒后来发布的记录仍保旧冻结prefix，当下事务max负责stale。缺身份发布收据的旧规范订单无可证明发布时间，仍保既有Unknown，不冒全部旧历史发布顺序已验证；跨表prefix不是独立本人签名。

## 验证收据

公开red `.runtime/g09-adjudication-storage-public-red.log` 为缺独立模块与方法的真实编译失败TEST_EXIT=101。最初误填不存在storage_contract目标的 `.runtime/g09-adjudication-storage-red.log` 只是命令错误；保留，不冒业务red。首实际单合同1/1零ignored0.42s。首16合同15绿1失败因新配置夹具改账户别名触发既有门禁，修合法夹具，不放宽产品；后16/16绿38.25s。随后增加相反选择公开合同、极值拒绝与新增证据后的失联幂等断言；最终收据以实际日志核验为准。

`.runtime/g09-adjudication-prefix-red.log`来源截短实际0绿1失败4.59s；`.runtime/g09-adjudication-knowledge-prefix-red.log`配置截短实际0绿1失败5.63s，均TEST_EXIT=101。修复后扩展恢复首次夹具误用工作区目录key作为领域owner而失败，改用真实preview.owner，不放宽产品；`.runtime/g09-adjudication-recovery-final-3.log`是该夹具错误，不冒产品red。最终`.runtime/g09-adjudication-recovery-final-4.log` **--lib实际1/1、零ignored、9.92s、RECOVERY_EXIT=0**，11类分别真实低层重新认证打包/VerifiedBackup通过crypto后金融语义prepare拒绝，保sentinel/无恢复workspace发布/暂存清理，三个字段与五类前缀的裁决Page/ById/backup拒读，现金哨兵保持。

`.runtime/g09-adjudication-storage-final-6.log` **17/17、零ignored、51.39s、STORAGE_EXIT=0**。新4公开裁决合同含本人明确确认/精确complete ById/丢响应旧收据幂等、未知选项及字段/时间极值拒绝、同毫秒同金额新来源和新配置缺值stale、发布订单四前缀变化、34裁决分页/同毫秒后来订单使旧选择可恢复但current stale/同Keys加密恢复只读重开、两种相反选择均evidence_current仍保持来源conflict与无唯一权威；旧13来源合同全部保持，旧receipt/订单及现金哨兵不改。

`.runtime/g09-adjudication-native-final-3.log` **--lib实际1/1、零ignored、4.25s、NATIVE_EXIT=0**，本人认证Offline Finance prepare/confirm/Page/ById真实旧配置99.5与新配置101选择、未确认/篡改/Number序列拒绝、完整不存在与旧receipt幂等、异身份/会话/锁定拒；两种本人选择同时evidence_current而独立来源conflict保持。真实新增同金额第三来源后未确认裁决拒、已确认裁决完整精确回读stale且原字节保真；同Keys实际加密恢复只读重开，旧裁决与来源全集指纹一致、Page/ById可读、prepare/confirm拒。既有Source原件/历史/身份合同保持。15条既有编译warnings不扩张处理。

独立`.runtime/g09-adjudication-native-dto.json`含preview/receipt/lookup/absent/page及真实stale_lookup/stale_page/stale_source_page、旧新profile和receipt绑定原件、来源page/lookup/profiles。前组是两来源时当时evidence_current快照，stale组是三来源时当前事实，不把两个阶段混称同一集合。旧三个pending/history/conflict DTO因同合同重跑已更新，仍是该合同对应旧阶段真实基线。前17/17 39.51s、43.09s及Native1/1 3.36s/3.52s不是最终全前缀修复源码绑定，保留日志，不替代本收据。

## 下一唯一主线与安全

下一同G09正常FundPanel低频裁决UI纵向闭环：沿真实Native DTO，本人从精确已审计receipt选择、理由、prepare预览、明确确认、草稿dirty/锁定/切配置保护、丢响应完整精确同内容才解锁且不自动重提、30分页/readonly历史与receipt绑定原件。UI严格校验全部范围/来源引用/SHA/数量/knowledge prefix/integer_text；错字段/Number/假当前/假唯一权威拒并保有效页。来源冲突在折叠外保持，历史选择与当时来源集合/当前证据各自显示；设置功能审阅同步，不新增导航或常驻按键。先公开正常父入口red再实现/DOM/TS，相邻风险后必要普通Release绑定实际新源码；旧740输入/AEC3889F/E69A9D47不绑定裁决WIP，勿重复旧guest基线。随后按完整总审计继续其他G项。

本轮未Release/guest/安装/签名/发布、真实业务操作或设备测试。固定D:/CodexBuildCache/nanfeng-zhitou-target经cargo.ps1，启动C57.23GB/D405.51GB；Rust jobs1/8MiB/testthreads1/taskArgs真数组/finally恢复，无缓存复制。Node后续每进程2048、单组串行、内存超限/超时停止排查。25protected/四正式根330metadata已实核零差；最终状态及证据另核。全部WIP保留，所有源码/测试/文档/临时脚本手工apply_patch。

最终产品范围已经关闭；context_gate真实rollout于59.36%只收正在运行Native及文档证据，不新增产品操作。25protected/四正式根330metadata再核零差，status1022/deleted0。三入口前置前已由`.runtime/g09-adjudication-evidence.py entries-before`保存完整旧suffix SHA；capture/verify与entries-after完成后记录实际数量和零差。旧冲突26、历史32/15/12manifest因源码/DTO重跑只能作旧基线，不称当前verify。

最终context_gate **60.52% WARN**后停止全部产品操作，只做证据/文档。独立`.runtime/g09-adjudication-evidence.py capture/verify`实际 **20文件SHA零差**；三动态入口原959855/132047/137285字节suffix均SHA保留。首轮无上下文patch把摘要追加到末尾，导致suffix检测失败但原prefix SHA全同；已手工apply_patch移至顶部，旧suffix最终全部true，无旧字节丢失。后继真实ID、动态模型回读和主动wait写动态入口，不改本轮源码或复跑旧任务；本检查点冻结后再次capture/verify。

阶段切换前动态model/thinking与context_gate真实rollout路径重核；唯一串行后继真实ID回读通过后本线程停止产品操作。真实checkout每命令显式workdir（UI apps/desktop-mobile），禁父Git/subagent/并行coder/worktree/reset/clean。旧A禁复开B不盲激活；G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式金融数据/本人GUI与真实格式许可门禁，以及所有环境永久connectedAndroidTest禁令保持。
