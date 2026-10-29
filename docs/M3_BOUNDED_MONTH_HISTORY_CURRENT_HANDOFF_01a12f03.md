# M3 正常共享月档历史有界浏览

> 最新：ROOT发现分页回包期间新增草稿及resume/cancel互斥竞态，源码已确认，尚未修复/新测；当前App构建延期。原47组件与55/349绑定保持其既有范围，不能覆盖此竞态。原预算门禁CONTEXT_AUDIT_FAILED，最短续接见末节。

2026-10-12；ROOT01a08ba0只读协调，本writer01a12f03。完整MASTER MC00–18/11模块/G01–24/M0–M5仍Active；只放行当前生产源码、Windows共享Runtime窄合同和正常组件，未App/设备/真实IBKR/正式交付。

## 用户结果与唯一链

原资产/设置共享月档只能展示最近100任务。现在折叠区明确“查看更早月档／返回最近月档”，同一实例跨设置与资产保留输入及当前页；每页至多100任务及去重关联Raw，不累计全历史。Query与券商账户输入保留，不按本地账户ID猜券商映射，不称Query数据完整。

Storage broker_month_jobs_page在当前Ledger owner下解析稳定task ID游标，用内部rowid作keyset排序但不暴露；最多101条仅一条lookahead，未知/外owner/非法游标明确InvalidCursor，不退首屏。旧broker_month_jobs与status首屏顺序/响应形状保持；新Native History仅取cursor/source，沿原local_ai前后asset lease/key/access/身份守卫，Runtime核当前source前后并保持readonly恢复拒绝。没有迁移、Provider请求或金融写入口变化。

原task.raw_id绑定不可变Raw版本/Hash；旧解析沿原raw_id/source读取，不用latest替代。翻页不download/resume/cancel/rebuild/file_confirm；原人工请求、候选和FileFlow本人确认复用。Ledger既有fundDrafts是唯一草稿登记，JournalDraftSnapshotContext仅提供其读投影，hook返回原登记ID；分页排除月档自身Query/account登记，其余未决候选/解析确认/经济事件登记阻挡替换Raw页。没有假称普通navigate已有守卫，也没有第二套金融draft。真正scope/owner变化清页，late reply不覆盖；收到不同source的历史回包清页并要求重读。

功能审阅沿ibkr_token_private_store同步入口、分页范围、阻挡与理由。无新一级按钮、导航或弹窗；白+正常橙、手机5底导航与11入口不改。

## 验收与失败保留

- 原正常Ledger入口red精确缺“查看更早月档”。Storage/Runtime实参由public_source_fixture正常身份/账本/Token引用建立，205个同毫秒、合法同值但不同task ID，经公开begin/callback归档3 Raw版本；无SQL或手写journal注入。
- 新可追踪src/bin/mobile-broker-history-contract.rs仅11生产模块/基础身份OS fixture/公开bootstrap和本历史场景，未混入旧mixed/EUR场景。runtime-contracts及App两处Cargo target均显式foundation-probe保护，metadata offline核实，避免自动发现新bin进入普通App。App声明保护在Native绿轮后加入，只经metadata核，不称App编译。
- 最终原Job/资源guard exit0/**13.1827343秒**，Rust9.77秒，100/100/5/空末页；未知/外owner游标、wrong grant/key、stale source、logout锁定、冷重开以及原金融全响应保真通过。仅snapshot.as_of_ms及recent_receipt(now)重新投影的receipt.result.as_of_ms归一化；两字段均检查整数，其余字段精确。原件3版本/Hash/解析逐项相同，合法同Hash任务共享Raw不重复。
- 6.5GiB三采样启动12083908608/12104785920/12117467136B；运行最低9298632704B。原3.5GiB停止、600秒、jobs1、Node2048/8MiB、实际WindowsJob归属算法保留；ownership完整、uncertain=false，excluded/residual/Win32/cleanup为空。complete仅Job完整，失败轮exit101没有算测试通过。
- 真正新Native DTO驱动正常Ledger6用例，加必要单月20/解析14/原共享7，最终**47不同用例/0skip、TS exit0**；声明直接输入before/after一致。先前相邻轮两旧解析DTO缺环境skip，最终按既有绑定核3旧DTO后执行，未重新运行旧Native。不是完整Vite/compiler图；未决成交候选/解析确认登记有实际组件阻挡，经济事件仍使用原登记/checkpoint，未另造经济预览矩阵。
- Native首失败为遗漏recent_receipt投影时钟，第二失败为夹具未先drop旧Runtime而目录锁正确拒绝；修正夹具不弱化产品锁。UI首失败选到版本说明内节点，改查实际解析父组件。日志全部保留。一次TS调用前置文件读取路径重复desktop前缀报错，后续正确路径补读；最终绑定TS独立exit0。

## 当前绑定与未覆盖

绑定 `.runtime/android-identity-qa/m3-bounded-history-final-binding-01a12f03.json`；Native EXE **856503be2e2e05d6e0289e71d963b83f0314dcca2f525f490f0eea65a221c40d**，DTO **097ff28f8f9bb0bbbf2dfd39df82961f3037c3aa8083e860f59e5db57aff5ac8**。含当前生产/测试/UI输入、Native声明输入/monitor/log、真实349项depfile当前回读；depfile哈希是构建后观测，不冒称跨crate完整compiler图或未记录输入的build-time before。

HEAD53fa319+DIRTY。Native只测Windows共享Runtime；Android History/status/mutable分支仅源码核对，未App编译/IPC实测。Windows普通Identity的month通道仍仅android提供；恢复readonly拒绝谓词保留，组件禁live历史，未新跑恢复库Native矩阵。

旧35cf APK与其SO/Debug证书保留，但不含本历史增量；旧23 Native/current mapping因broker_months/mobile_broker_month/broker_flex_http等实际源变化仅历史，不能为新App删检查或假称全current。后续App阶段须以本新Native+DTO绑定更新必要映射再编译验收；不自起App/AVD/ADB或手机资格采样。原AVD资源阻断不降阈值、不反复采样，不关用户app或扩pagefile。真实Query/Fund XML/生产身份/官方原件完整对账与正式签名交付仍缺；不擅起M4。

状态修改前快照 `.runtime/android-identity-qa/m3-history-before-doc-01a12f03`。开始1803WIP全保，新增可追踪Native entry/assertions/UI测试及2验证runner，最终加本交接1809；无reset/clean/worktree/agent。回滚只逐块撤本次history/登记读投影/catalog/新target，不从HEAD覆盖原WIP；状态可恢复快照。原canonical忽略.runtime监控依赖保留，新增Rust target已在可追踪src，不新增忽略target债。

阶段完成后停止源码/测试/构建，官方terminal交ROOT独立回核；不自起下一阶段，MASTER/M3不完成。

## ROOT有界复核与下一主线（2026-10-12）

本次仅回核既有产物绑定，没有重跑组件、TypeScript、Native或App验证。最终绑定 `.runtime/android-identity-qa/m3-bounded-history-final-binding-01a12f03.json` 当前SHA仍为 **fdff26987785dd994a6cae11569f9d007bd5b1f9575a1bd0e6055d8772f1f27e**；55个已记录的生产源、Native源、监控、保留红证据和关键产物指纹均匹配，真实Native depfile所列349项输入全部匹配。绑定记录仍为47通过、0skip、TypeScript exit0；Native既有Job记录exit0、ownership complete、13.18秒。这里是收据复核，不是新测试结果。

主控MC-15是2026-10-05基线，列出M0手机信息架构/首页/个股与手机端到端为高优先级，之后是M2连续性、M3 IBKR手动月。当前更具体的PROJECT_STATUS/最近x86 App交接把App产物回核放在手机阶段前；本次生产源码又增加了有界历史，所以35cf x86 APK及旧23项Native映射不能代表本次源码已进入App。按这两个当前证据，下一项可执行主线选为：更新Android x86_64 QA App的必要Native/API映射并构建一次当前包，确认普通资产/设置共用入口能够经现有只读History IPC浏览，并核实历史读取不触发可变命令；随后再复核包、manifest和QA签名绑定。此选择是当前排程判断，不代表MC-15的M0手机界面缺口已经完成。

新包/IPC阶段须保留既有owner、scope、source、asset lease和恢复只读边界。旧35cf包、旧映射、当前Native与组件收据分别保留为对应版本证据；不得借此声称完整M3、真实IBKR或正式交付已完成。此次复核未构建App、未运行设备/AVD/ADB，也未接触真实券商数据。

## 当前App续接前预算结果（2026-10-12）

ROOT最新明确派发当前history x86 QA App阶段后，原 `context_gate_exec.js`／CLI返回 **CONTEXT_AUDIT_FAILED / failClosed=true / requires_user_approval=false**。底层原审计在 `codex_fork_budget_audit.py:62` 拒绝 `Inconsistent or negative token counters`；没有有效预算百分比，不能冒称OK或HANDOFF阈值。准确轻收据：`.runtime/android-identity-qa/m3-history-app-preflight-budget-01a12f03.json`。未改计数算法、阈值或权限，未开始映射修改/构建/测试/设备，当前55/349绑定与旧35cf包保留。

串行续接只需：在有效原预算门禁下回读本交接与新history Native/DTO绑定，核History正常App参数/Android注册及前后lease/source守卫，更新必要严格映射，执行一次x86 QA App构建和APK/SO/manifest实际QA签名绑定；不声称Android IPC实测，不重跑既有Native/组件，不启AVD/ADB或真实IBKR。此writer停止源码与构建，ROOT自行同模型续派，无需用户确认。

## 最新优先级：先修分页中的草稿竞态

ROOT随后发现未覆盖竞态，本writer有界源码复核确认：browse只在请求前检查historyBlocked，await后直接adopt；refresh也未在回包前复核最新草稿。execute/resume及cancel函数没有reading守卫，任务行对应按钮也未禁reading。故既有47通过不能证明分页途中新增草稿不会被卸载，也不能证明读取与可变请求互斥。前述“App下一项”已被本项取代，当前包构建延期。

下一writer方案：正常Ledger消费当前真实Native DTO，延迟History回包，在旧Raw成交/解析/经济表单建立新未决登记，先产生旧页/草稿丢失红灯；同时证明读取中resume/cancel不得发出。最小修复沿Ledger唯一登记投影保存最新只读引用，在browse和返回最近/refresh的采纳点重核最新dirty/uncertain，保留旧页/草稿并提示；给execute/cancel函数入口及相应按钮加reading互斥，不能只靠disabled/CSS。Query/account继续保留，不建第二草稿状态。仅新竞态与必要现47/TS一次，更新生产/证据绑定后再App阶段。

当前预算仍是上述CONTEXT_AUDIT_FAILED，未得到有效预算；本writer只确认源码并更新本续接，没有新红灯、修复或测试，不冒称竞态已解决。ROOT按串行有效门禁续派即可，无需用户确认。
