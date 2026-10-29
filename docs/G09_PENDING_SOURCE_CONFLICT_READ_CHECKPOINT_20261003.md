# G09 跨来源冲突公开读模型与正常界面检查点

2026-10-03；唯一编码者 `01a1007d-f6ba-75d2-a61e-d39bcbc6e8cd`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/05/09/10/12/13，沿 [本轮ADR](ADR_G09_PENDING_SOURCE_CONFLICT_20261003.md) 与 [上一历史及恢复检查点](G09_PENDING_SOURCE_HISTORY_RISK_CHECKPOINT_20261003.md)。**本人裁决持久化、本人业务GUI、实际来源格式许可/准确率、G09及G01–G24均未完成。**

## 当前实现与领域边界

Import 的公开 Page/ById Item 新增独立 `current_agreement`。以本人精确 FundAccount、currency、pending_subscribe_requested_amount、业务cutoff汇集全部已审计且recorded_ms≤now来源，跨同账户profile版本，不限当前30条页。不同已知金额 conflict；十进制规范化等价重复 consistent；缺金额或截止 unknown，不补零；已知金额存在冲突时保持 conflict 并另报缺值数量。缺截止只保该条未知范围，不把多个缺截止猜成同一业务时点。一致仅指声明一致，不等于外部可信或订单确认。

全集合 SHA 指纹绑定审计后的实际收据内容；source_count、amount_count、missing_amount_count是完整数量。最多30个金额代表按规范十进制文本字典序（不是数值大小）排列，显式omitted_amount_count；每个代表附精确profile/receipt/original/SHA、该金额来源数量，最小receiptID仅为确定性代表，不是权威。所有时间integer_text。原冻结 Draft/Preview/Receipt/比较原字节、Schema、订单/结算与唯一现金负责人不变。

沿既有认证 Native Page/ById、Offline/恢复只读门禁返回字段，无新通道。正常 FundPanel 子组件在收据折叠外展示当前来源冲突；当时核对、当前订单核对及当前来源一致性独立。正常低频同范围声明区读取相反来源的receipt绑定精确原件，校验账户、profile、原件ID/SHA，不更改当前写入profile或历史选择，不自动裁决。UI完整验证新字段，缺字段/错范围/Number时间/假consistent/错数量/重复代表拒绝并保有效页。功能审阅同步入口/建议和裁决未完成，不新增导航或常驻按键。

## 实际验证与失败记录

- 启动与阶段模型脚本exit0/targetVerified=true，主线及本线程当时实际gpt-6.1-sol/medium；下一仍须动态重核。
- `.runtime/g09-pending-conflict-storage-red.log` 真实公开业务red：旧API不存在current_agreement，1/1失败、TEST_EXIT=101。旧已Matched收据与当前订单均100，但第二原件101必须有独立来源冲突；不是把订单比较改成冲突。
- `.runtime/g09-pending-conflict-storage-final.log` **13/13、零ignored、26.87s、TEST_EXIT=0**。新3合同及既有10合同：当时一致→当前冲突且旧matched字节保持；35来源首30条不含冲突源仍全报冲突/第二页5条同集合指纹；100和100.00等价；66来源/33种金额仅30代表并显式省略3，重开指纹一致；同账户跨profile冲突、缺金额Unknown及已知冲突不被未知覆盖、跨币种/截止不混；另一合法同平台FundAccount同币种同截止888来源完整独立，不用错现金账户拒绝替代合法账户隔离。旧回执、同Keys只读恢复、same-ms staleness、迟录早截止、篡改拒读/备份合同保持。
- `.runtime/g09-pending-conflict-native.log` **--lib实际1/1、零ignored、1.37s、TEST_EXIT=0**。在既有本人认证合同中加入真实新旧配置99.5/101两来源，旧receipt不变；Page/ById指纹一致、integer_text；同Keys实际加密恢复只读及重开后仍conflict、集合指纹不变，prepare/confirm仍拒绝。旧身份/异会话/锁定/Offline门禁保持。
- `.runtime/g09-pending-conflict-native-dto.json` 是本轮独立真实 Native 事实源（profiles/current_profile/old_profile/page/lookup/original/opposing_original）。旧pending/history两个DTO也因合同重跑更新，新字段已在单来源consistent基线；旧32/15/12SHA manifest不能称当前零差。未伪造DTO。
- `.runtime/g09-pending-conflict-ui-red.log` 正常父入口实际失败（找不到冲突alert，TEST_EXIT=1），随后 `.runtime/g09-pending-conflict-ui.log` **12/12、零skip、5.78s、TEST_EXIT=0**：真实Native跨profile冲突折叠外alert、两种金额与独立指纹、精确相反原件；缺/错agreement、Number时间、假一致、数量及重复代表拒并保页；既有历史/草稿/锁定/失联核对/只读父入口保持。原件按钮在低频声明区；不是本人真实GUI。
- `.runtime/g09-pending-conflict-ts.log` TypeScript exit0无诊断。相邻六组最终 **28/28、零skip**：现金5、草稿6、结算4、原件5、成本3、历史5。成本初次误用不存在snapshot路径/错误env而失败；第二次在根目录运行导致Vite找不到`/src/FundPanel.tsx`，均为验收命令错误，未改产品/删断言。最后正确 apps/desktop-mobile workdir、`NANFENG_FUND_COST_SNAPSHOT=.runtime/g09-cost-native-snapshot.json`，finally恢复env，`...FundSourceCost-final.log`实际3/3绿。其余日志`g09-pending-conflict-adjacent-*.log`，Node每子进程2048，单组串行，无内存超限/超时。

## 产物、保护与下一唯一主线

本轮未运行Release/guest/安装/签名/发布；前轮AEC3889F/E69A9D47及740输入freeze仅绑定前轮源码，不绑定新增current_agreement WIP。固定D:/CodexBuildCache/nanfeng-zhitou-target经cargo.ps1，启动时C61.94GB/D436.01GB可用；Rust jobs1/8MiB/testthreads1、真实taskArgs数组和finally环境恢复，不复制缓存。25protected SHA/bytes与四正式根330metadata仍零差；现场status1017/deleted0，全WIP。本轮独立证据manifest由`.runtime/g09-pending-conflict-evidence.py` capture/verify，三入口前置后必须校验全部旧suffix保留。

下一继续同G09 **本人裁决纵向闭环**：Import独立不可变审阅记录，绑定精确账户/币种/申请basis/cutoff、本人选择的已审计receipt及理由、完整来源集合和真实知识发布前缀；新增来源（包括同毫秒/同金额新收据/新配置缺值）不得使旧裁决继续冒当前有效。保旧选择与当时集合，current另算。预览→明确本人确认→幂等receipt/丢响应精确查/分页/加密备份恢复语义审计，拒未确认、错身份、篡改、stale，恢复只读禁止裁决写入。没有自动最新/多数/相加/权威，不直接写订单、结算或现金。先补裁决冻结边界ADR及独立公开red，再存储→认证Native真实DTO→正常父UI/功能审阅，必要风险合同后再考虑新普通Release绑定；不能只因本轮绿停或称G09/G01–G24完成。随后按总审计其他G项继续。

当前读模型阶段完整收口，切换新增裁决写入/恢复证据面按固定阶段线程卫生建立唯一串行后继；旧编码者停止产品操作，只维护本检查点与前置入口。实际后继ID及回读写于动态入口，不用主线发来的消息授权回复。下一启动先AGENTS/模型策略bytes/lines，env真实CODEX_THREAD_ID验证targetVerified，读取本小检查点与ADR；所有命令真实checkout或apps/desktop-mobile显式workdir，禁父Git/subagent/并行coder/worktree/reset/clean/缓存复制，全部源码/测试/文档/临时脚本手工apply_patch。

旧A禁复开、B不盲激活；G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式金融数据/真实来源许可、本人GUI、旧发行receipt字节及所有环境永久connectedAndroidTest禁令保持。无记忆/全局规则/插件修改；工作流审计硬错误none，既有AGENTS软超限及技能UI元数据提示保留，不扩张整理。
