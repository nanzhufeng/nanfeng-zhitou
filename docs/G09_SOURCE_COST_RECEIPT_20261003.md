# G09 来源成本阶段收据

2026-10-03；唯一编码者 `01a0ffbb-3e7d-7f21-8eab-6c7bacaf8d79`；MC-00/04/05/09/10/12/13。权威决定见 [ADR](ADR_G09_SOURCE_COST_20261003.md)。**仅来源剩余账面成本纵向增量完成有限工程闭环；G09、现金／在途导入校准及 G01–G24 未完成。**

## 真实失败与改动

公开成本资料红灯 `.runtime/g09-cost-red-contract.log`：unknown `book_cost` 阻止来源预览。此前 `g09-cost-red.log` 是测试方法签名错误，不算业务失败。补录／更正合同编写期间的泛型与返回值编译失败、无效版本资料归档被提前拒绝的测试假设失败均保留，不冒产品修复。

本人抄录 v4 明确剩余账面成本与同币种口径，旧 v1–v3 无新字段。快照 optional/default/skip_none 冻结来源成本；当前 Rust 独立核对精确差额，原 matched 文案仅指份额／净值／净值日期，成本差异独立突出。保存前修改成本撤销审阅，失败保留输入，成功清空本表单。本人补录／更正仍经既有唯一事件入口，无新表/schema/现金写入。功能审阅列出去留和低频入口建议。

## 分层证据（均在 `.runtime/`）

| 范围 | 证据与结果 |
|---|---|
| 当前身份公开存储成本链 | `g09-cost-storage-final.log` 1/1 零 ignored，0.98s；来源 17.5／本地期初18，差额-0.5；既有成本更正事件后0。原来源收据字节保持，重开及实际加密备份／恢复只读／恢复工作区重开一致。恢复沿同 TestKeys 克隆，不是空凭据恢复。独立现金哨兵1000.25和全部现金事件／成交字节在确认、更正、重开及恢复后零差；错版本、负成本、错口径拒绝。 |
| 精确成本与旧对账 | `g09-cost-reconciliation-final.log` 10/10 零 ignored，1.23s；缺失、估算、币种／截止门禁、最小差额1e-27、份额不符、同截止成本冲突、旧快照无新字段。后追加极值精度损失样例 `g09-cost-overflow.log` 1/1，0.05s，返回cost_numeric_overflow而非舍入。 |
| 既有期初／输入相邻 | `g09-cost-final-reviewed_fund_opening_position_values_only_its_explicit_scope_without_cash_flow.log` 1/1，0.50s；`g09-cost-final-fund_input_precision_tests.log` 2/2，2.29s。 |
| 认证 Native 成本链 | `g09-cost-native.log` 1/1 零 ignored，0.39s；当前授权配置、归档→预览→明确确认→锁定拒读→离线重新核验→精确原文／收据读取；响应 `g09-cost-native-snapshot.json`。是隔离 Runtime 合同，不是本人 WebView。 |
| 正常父面板 | `g09-cost-dom-final.log` 中成本3/3、原件抄录3/3及对账文案1/1通过；成本包括Native响应绑定、-0.5独立alert、指纹、失败保输入、成功清审阅。该组合日志总7/8仍红，不能称全绿：其持仓验收传了旧无标签快照。 |
| 当前来源重新绑定的持仓相邻 | `g09-cost-holdings-current-storage.log` 1/1，1.30s；`g09-cost-holdings-current-native.log` 1/1，0.42s；两份当前源码生成快照绑定 `g09-cost-holdings-current-dom.log` 5/5零skip，2065.1061ms。关闭前述快照／缺Native环境配置失败，未放松断言。 |
| TypeScript | `g09-cost-ts.log` exit0；随后当前普通Release又完整执行前端构建。 |

旧实际发行版本 receipt 字节样本仍缺。这里旧形状、现有存储合同和本轮先生成后读取的不可变收据只证明相应范围，不能冒所有旧版全兼容。真实平台格式、许可、准确率及本人基金操作仍待授权原件与真实验收。

## 当前普通候选与保护

`scripts/app.ps1 -Mode release` 实际exit0，2m08s；当前权威 `.runtime/windows-release-build.json`。EXE `FB1D77B1C02659FADA12A0FF27A30AD01DD2D5A7EA5DD6C7309C315FC5F55428`，resources `FC5F0546D02AF97C87E69ED445781A643C3930001F784CEA21810E1E563E7F09`，EXE 61,342,720字节，构建修改时间2026-10-03T03:29:52.7861933Z。固定D盘缓存，无第二缓存。链接器既有OpenSSL调试PDB警告不影响本轮exit0，不据此声称警告已修。

`g09-cost-source-before-build.json` 与最终 `g09-cost-source-binding.json` 的730项本地源码／配置含全部crates、market-data、frontend/public、Tauri/capabilities/icons、identity、脚本及锁文件，从构建前到实际启动后零差，当前EXE与收据一致。这不是全部第三方工具链来源证明。构建仍运行时的一次after只绑定旧history EXE，不能作为本阶段证据；最终after在本轮release exit0后及guest结束后重核，已指向上述FB1D77B1新EXE。

新Native自行创建 `.runtime/g09-cost-guest-01a0ffbb/data`，不预建data。不登录或激活本人身份。`g09-cost-guest-window.json`／`g09-cost-guest-page.json`：真实标题“南枫智投 · 普通候选”、handle非0、Responding=true，11导航、设置、960×760、Probe=false。访客没有本人功能审阅面板，不冒该GUI已验证。PID117936/helper162340已回收，5967／14594监听0。不是安装升级或本人基金GUI证明。

`g09-cost-protection-before.json`／`after.json`：25个保护文件SHA/bytes、四正式根330元信息零差。阶段末tracked改动210，删除0，status995，全部既有WIP保留。新增后继交接材料会增加untracked数量，不代表删除或恢复代码。

三入口字节检查最初全部oldSuffixMatches=false且Python实际exit1；当次外层PowerShell随后运行其他命令、整体exit0不能冒核验通过。实查原因是无上下文的apply_patch把新段落追加到末尾，三份旧正文的完整prefix SHA均与基线一致，未发生换行损失。通过手工apply_patch移除本轮追加段、以实际首行作上下文将紧凑入口放到顶部；独立末次检查三份oldSuffixMatches=true，旧完整字节分别949943／121624／128245，与 `g09-cost-entry-baseline.json` 的SHA一致，记录 `g09-cost-entry-final.json`。没有重置WIP或丢历史。

`g09-cost-workflow-after.log`：HARD_ERRORS none；保留既有全局软警告，不修改全局规则或记忆。context_gate60.96% WARN后已停止产品源码／测试／构建／GUI，仅文档和唯一串行接续。后继需继续总目标，不能把当前阶段标为G09完成。

## 唯一下一主能力

唯一local串行后继 `01a0ffd8-11ef-73e1-805e-4e28ea6aace4` 已创建，父软件开发项目保存、每命令指定真实checkout。派发前从原主线实时读取dispatchArguments并显式传model/thinking；真实目标脚本exit0/targetVerified=true，主动wait显示active/inProgress/error=null并已开始现金与在途门禁和失败合同。本线程不再做产品操作。此记录不固定未来模型，后继启动和阶段仍需重核。

继续 G09 账户来源现金与在途差异解释、本人审阅校准及 confirmed snapshot／历史误差；先按MC-05、既有现金账本与基金订单／结算负责人建立公开失败合同。单基金成本不能代表平台现金；基金申请、确认和实际结算要分别绑定截止与来源，不自动抵销未知差额或生成现金。随后继续总审计 G01–G24及G24逐模块分层证据。

启动、阶段及接续重新读取原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 的当前动态模型／强度并核实目标；不硬编码本轮值。保持真实checkout显式workdir、单编码者、手工apply_patch、全WIP和正式数据／凭据／设备门禁。旧A禁复开、B不盲激活、schema5禁降级删表、connectedAndroidTest永久禁令保持。
