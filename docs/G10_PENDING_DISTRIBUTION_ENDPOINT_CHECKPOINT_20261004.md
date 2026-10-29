# G10 独立未到账分红端点与PNL检查点

2026-10-04；唯一串行编码者01a10471-16ab-73f0-8c63-5f8b0a4f315d，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready后自身真实env门禁两次exit0/targetVerified=true、双方gpt-6.1-sol/medium。MC-00/04/05/12/13。完整G01–G24继续，本轮不是总目标或完整G10完成。

## 当前生产源码

新增core/storage fund_distribution_entitlements领域。独立账户原件必须明确v1 JSON，精确account_reference/catalog/fund及rights（金额、币种、编号、权益日、已实际发生费税及独立日期、来源）；日期跨JSON用字符串。原件完全重解析/SHA/精确profile与基金声明核对。人工prepare/confirm只发布不可变权益来源，不写订单/现金/份额。拒取消、来源冲突、过期、时间倒退、错原件或身份；readonly拒写。审核actual file.received_ms和receipt.confirmed_ms均不得晚于prepared时点。funds审计/恢复纳入新来源，旧无来源审计bytes不增加内容。

新增FundEntitlementsV4与Prefix.distribution_entitlements可省略字段，旧V3捕获None、Row.pending_distribution=None省略；旧v1/v2/v3计算保持。新端点计入已生效、当时已知、完整来源前缀内的独立权益；按实际费税发生时间净额估值。相同经济字段但不同source说明的原件合并计一次，supporting_publications保每份证据。确认消费必须独立权益与原确认Wire经济字段完全一致、同owner/account/catalog/fund/currency/ref，且订单/确认canonical rowid与身份出版前缀全部允许。消费恰一次后金额0，实际份额只沿旧唯一投影增加。缺独立来源或确认冲突清金额并给具体issue；加法overflow显式issue。既有v5同区间归因生产未改。

## 实际验证

check01四个Decimal比较运算编译错误，修正沿既有is_positive接口；check02嵌套SQL/String错误转换编译失败，修正嵌套Result。red01Release2m24s/业务.24s因fixture at230>known220参数拒绝，未执行到目标金额，不算业务red；修正为old220/220及知识未发布227/227，不放宽生产校验。red02有效：Release12.42s/业务.27s/0passed1failed，旧V3总值1200及冻结bytes、生效前/知识发布前断言先通过，目标pending1225实际1200精准失败。

green01适配代码String推断编译失败保留；green02Release1m14s/业务.28s/1passed0failed0ignored，首独立pending端点1225。storage01测试恢复API拼写错误导致编译失败，改用既有backup_finance/reveal_recovery/financial_recovery prepare-confirm-open；不算业务red。storage02Release32.21s/业务.32s/0passed1failed，late-anchor使用完全相同raw被既有dedup返回旧file，非生产截止门禁失效。只改独立晚到原件source文案使raw不同，先核received242/confirmed243再断言prepared240拒；dedup和拒绝不弱化。

最终storage03Release12.56s/业务2.11s/1passed0failed0ignored：现金1000+100份NAV2+独立权益25=1225，没有再投请求或未来确认倒算；生效前及知识发布前1200。两个不同说明的同经济来源只计25，保两份原件；金额26冲突拒。250实际确认10份NAV2.5后总1275、权益0/消费一次；to240即使已知未来确认仍1225。独立公开收益(from,to]：200→240 PNL25、230→250 PNL50、200→250 PNL75，均无外部流。旧V3与新V4Frozen原bytes、完整收益history，在正常重开和独立readonly恢复/重开一致；readonly新来源prepare拒写。各轮不重复累计。没有Native/原UI/tsc/新普通App证据，当前普通EXE仍前任v5的7EE78843/resourcesD416E0E6，不能绑定为本轮新增源码。

## 必须继续同一主能力

本轮只完成有限端点/PNL金标。下一继续独立实际成本事件生命周期：毛28在225独立披露，230实际费1、240实际税2、250确认净25；历史known225/235/245应按当时资料，不能从未来确认倒算。当前Rights要求成本日期<=原件published，且同编号经济字段变化被当冲突，因此初始毛权益原件到后续实际扣除还未支持。须不可变成本来源事件或明确审阅版本/链合同，不能永久把合法后续扣除冒冲突；保每份原件和旧Frozen。

跨端点完整归因须新版本，不能修改旧v5严格区间或把新V4端点总value直接当份额*NAV。独立公式方向：NAV以两端份额*NAV差减区间确认消费净额（再减既有外部本金）；dividend只计区间新毛权益，fee/tax只计区间实际扣除；opening pending是期初资产，期内确认不再产生第二次dividend。FX期初基金价值包括期初未消费权益，区间毛权益/费用/税各独立时点携带到末FX，确认仅是权益转份额的内部转换。先独立同币和EUR金标原端点PNL成立，再v6因子精确闭合、core篡改清额、prefix与缺来源/错身份/重复消费金标及恢复。现有mixed_factors/core仍只v1–v5，不冒已验。

之后实际Native actions/DTO/锁定重开、原UI新增权益与来源展示及篡改拒、功能审阅无新常驻按键、旧相邻版本/tsc、新源码普通App绑定完整纵向继续。不得1225或PNL一绿就转设置小边角。canonical确认前缀排除而出版前缀允许的独立拒绝测试、各错owner/account/catalog/fund/currency、缺原件及重复消费篡改尚须补；代码实核不冒这些行为已验。费用、税、原件发布时间/知识时间与from/to所有边界保留。

## 保护与接续

当前context59.79%准备静态收口；不因累计rawTokens派发。起始1189 WIP保留，当前1193。新增3入口基线1001101/169398/167927及全部更早suffix保。前任v5 32manifest仍零差，新范围源码未覆盖旧32证据；25protected/330正式仍零差，旧唯一历史日志失损false/限定授权true不冒恢复、不重采旧manifest。新临时脚本/源码/测试/文档均手工apply_patch。无父Git/子代理/并行coder/worktree/reset/clean/复制缓存。固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally。源码测试已停，无ownedApp/helper。

完整原24行、双端转移、定存实际本金到账利息、既有证券fund_contribution_legs/allocate及additive/general mixed均继续；房产私募保险Bible第一版不做。G03新KeyWindows8仍P0，禁旧A-B/旧B/清910/明文Sessionfallback；922/910和873未归属不作容量满/可删证据。真实资料许可准确率/独立可信锚/本人GUI/新Key/凭据/安装签名发布需具体安全输入，只暂跳缺层。所有环境禁止connectedAndroidTest。后继先等本轮ready，真实env实时模型门禁与新证据manifest/entries/保护通过后继续唯一编码。
