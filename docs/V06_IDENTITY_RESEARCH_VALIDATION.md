# V06 身份研究证据链验收

状态：本地合成增量已实现并完成 Windows 闭环；完整 V06 / V00–V10 未关闭。基线 0e9ad42，MC-06/12/13，ADR-066。范围见 [Scope](V06_IDENTITY_RESEARCH_SCOPE.md)。

## 实现与边界

research 继续唯一拥有原报告、证据、候选、正式发布与决策事实及报告算法。identity_research 绑定当前 owner/规范证券实体，拒绝越权、AI 输入及绕过专用发布的事实；原报告/人工摘录限本地 archive 和16KiB。人工候选与证据精确指纹关联，正式发布冻结完整候选、证据集及全部审阅输入。Native 内存预览绑定身份/随机 token/5分钟，必须独立勾选；新证据使旧审阅指纹失效。取消只丢弃内存，不发布、不写取消审阅事实。

catalog21 仅追加既有 research_facts，不创建研究报告缓存；研究读取不写库。研究发布与计划/决策均不调用普通现金、成交、基金或估值写入。决策必须引用正式发布的精确 ID/指纹并冻结当时理由与上下文，拒绝 ExecutionFact。研究 JSON 输入与原始细节为本轮最小可审阅入口，完整视觉/表单设计未验收。

恢复审计拒绝异身份与损坏研究事实；active 指纹非空时追加研究证据、空时保持原算法。恢复 Ledger 标记 recovery_readonly，并在研究 save/prepare/publish/decision 做存储门禁；Native 恢复 allowlist 仅允许 ResearchView，连取消入口也拒绝。主库代次的正常 finish_open 保持可写，未扩展其他领域门禁。

## 验证证据

- 存储身份契约10、既有研究契约5、跨进程崩溃回滚1通过；新恢复门禁与新身份纯读另定向复跑通过。纯读断言同一连接 total_changes 前后相等，research_report_cache 不存在。
- 身份新增用例覆盖授权、SHA篡改、异身份原文/发布、AI候选、未发布决策、未勾选/时钟倒退/过期、新证据失效、重复发布幂等/重复候选冲突、发布后证据待重评与不可变历史、备份恢复直接只读拒绝。
- research_process_contract 在证据/发布/决策/缓存写入中止进程，验证重启没有半写历史；既有研究契约验证即使重算伪造哈希，元数据/冻结锚点/缓存篡改仍被拒绝。
- Native25通过：真实 token、错误token、未勾选、取消零发布、正式发布、实际待确认预览锁定清理、恢复5个写/取消入口拒绝。大研究 IPC 值采用 Box，修复首次全量测试因枚举/响应增大导致的 debug 栈溢出；未通过增大线程栈掩盖。
- TypeScript与前端构建、固定 Windows EXE 构建通过。最终真实 WebView2 合成 QA11组通过：UI原报告/证据/人工候选保存、复选要求、新证据失效且错误可见、取消零发布、不可变人工正式版本、计划快照、发布后待重评历史不变、重启、备份恢复/只读UI和5写入口拒绝、原金融值不变。
- 三账户现金仍1093 USD/799 USD/6995 HKD，成交数2/1/1；基金订单事实、声明冻结回执和FX冻结历史逐值相同。
- Bible 清单53项 SHA匹配。context_gate 依旧因全局缺失 codex_thread_token_audit.py 无法运行，原错误日志保留；未修改全局配置。测试曾输出 SQLCipher VirtualLock 1453警告，不据此宣称系统内存锁定已验证。

## 程序与可追溯材料

实际验收 EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`。

SHA-256：`b3926176d55efe071e4cbc3cbbe229deae1c4004d4bd0b87c92006ba17a8bebf`。

源码481文件清单摘要：`af4ef74cf4f10d011832e25622c9e2d8b92409e727919aa576f187cf99c79685`。构建后捕获全部源码字节，最终提交再次核对源码集合/每文件SHA与实际验收EXE，不把不同程序的测试证据混用。

本地材料目录：`.runtime/validation/identity-research/`。包含 storage.log、identity-test.log、native-test.log、frontend.log、build.log、build-source.json、result.json、final-binding.json、bible.json、context-gate.log、ui.cjs、publication-decision.png、recovered-readonly.png。前一遍QA暴露错误被自动刷新清除，修正后重新构建和完整复跑，最终result绑定上述EXE。

最终恢复工作区：`C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\33ff210a727fa5a6e5278ad830da8dea`。不替换原主库。全部合成研究事实18条保留，包括一次失败QA与两次完整QA的独立Thesis；最终报告只引用其指定Thesis。没有删除重试历史。测试程序与owned本地服务均关闭，17365/9349监听0。

## 回退与剩余范围

迁移只追加，原金融事实未改。保留本次备份/恢复目录；代码回退用Git，仅在兼容副本验证后运行旧版，禁止用旧程序覆盖/删除已迁移主库。本轮不发布安装包，不做真实材料/账号/API/网络数据源、AI链、估值或交易执行；Windows合成证据不代表Android或真实投资业务验收。
