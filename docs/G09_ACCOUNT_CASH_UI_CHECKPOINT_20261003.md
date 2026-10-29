# G09 账户现金正常界面与认证 Native 检查点

2026-10-03；唯一编码者 `01a0fff3-7365-7ba3-aa1b-54c85c2dbb9a`。继承 [存储检查点](G09_ACCOUNT_CASH_CHECKPOINT_20261003.md) 与 [账户现金 ADR](ADR_G09_ACCOUNT_CASH_20261003.md)，对应 MC-00/05/09/10/12/13。**现金有限工程链继续推进；G09、在途及完整 G01–G24 未完成。**

## 本轮实际能力

存储新增 `fund_account_cash_by_id(account,id,now)`，返回明确 `complete` 和经审计的精确记录或完整不存在；已知记录的异身份/账户/币种/来源/知识截止拒绝。复用分页的同一事实审计和当前差异重算，未新增现金余额或记账路径。Native 新增 ById 请求、响应和身份/恢复只读读路由。

正常 FundPanel 新增低频账户原件现金折叠区：读取本人已归档原件、精确 ID/SHA/账户校验并查阅原文；明确选择本地现金账户，不默认映射；输入已结算金额、UTC 截止、定位和账户对应理由；原件/输入修改撤销预览与核对。来源确认只保存声明，不产生现金事件。确认收据逐项核对完整预览、精确 ID、身份/账户/币种/金额/截止、来源协议及原始预览字节。失败保输入；丢响应保留冻结预览并锁住父账户切换、配置及其他写入；只有完整精确重读且全部一致才清表单，完整不存在仅解锁、撤旧预览、保输入，不自动重提。失败、缺 complete、同 ID 不一致继续锁定。

历史显示固定游标每页至多30条、较新/更早页、当时与当前差异/指纹/算法、原件 SHA/定位和对应理由。恢复只读正常父面板保留历史读取，隐藏写表单。现金草稿接入既有 JournalDraftState 和 FundDraftReplacement，父替换明确丢弃时回收本表单 dirty。

“进入既有现金事实审阅”实际由正常 Ledger 父入口选择精确现金账户并进入 holdings 的既有现金事件表单；父层草稿、忙碌、恢复只读、未知账户拒绝跳转。金额和依据留空，不从差额填单，独立本人输入仍经唯一 Input::Cash 预览/确认。功能审阅已登记去留、低频入口与小字理由。

## 当前证据（`.runtime/`）

- `g09-account-cash-native.log`：初始8MiB仍栈溢出，不能冒业务断言失败。`native-second/lookup`在临时32MiB合同线程通过，只是诊断过渡，不作为修复结案。
- `g09-cash-stack-summary.json` 从真实调试 EXE 的 unwind streaming 提取；最大未命名帧 RVA005C1760 分配6793656字节。定向反汇编确认是旧 `Runtime::act_general`；Request88字节、finance Request440字节、Runtime8400字节、Response52504字节。早期 parser 未重置未命名函数的累加结果已纠正，不能引用旧12MB或74KiB最大值解释溢出。163MB原始诊断输出已仅删除本轮生成的精确文件，保留轻量摘要/脚本，不复制缓存。
- 普通 Read/Receipt/Preview/Confirm 接入既有窄分发器，仍沿同一身份key/access_id、在线check/离线许可、恢复只读门禁及 execute_context；不改金融语义。`g09-account-cash-native-stack-fixed.log`8MiB阶段1–14、1/1零跳过通过。仅关闭本合同绕入大通用帧的路径，未宣称所有 act_general 旧分支栈风险已消。
- 最新 `g09-account-cash-native-ledger-dto.log`：8MiB、阶段1–24、1/1零跳过0.92s。认证来源prepare/false确认拒绝/明确确认/历史/精确存在与完整不存在/锁定与离线重开；foreign session/profile拒绝；本人独立 Input::Cash -0.5 后当前 Matched999.75，旧 receipt/frozen 不变；同Keys实际加密备份恢复、恢复工作区来源read通过、来源prepare/confirm与通用Preview/Confirm拒绝、工作区重开再读通过。真实DTO在 `g09-account-cash-native.json`，含 `finance.snapshot` 供正常 Ledger DOM，全部为隔离合成身份。
- 两个相邻Native公开合同各1/1零跳过：`g09-account-cash-adjacent-explicit_fund_account_configuration_invalidates_preview_and_recovery_is_readonly.log` 0.43s；`...fund_identity_confirmation_lifecycle_and_readonly_are_enforced.log` 0.47s。
- `g09-account-cash-dom-red.log`为夹具路径错误，不冒产品红灯；`dom-red-final.log`为正常父面板缺现金入口真实失败。`dom-first.log`为断言引用已卸载旧checkbox的测试错误，已改为检查预览移除及重建未勾选，不放松修改撤审阅。
- `g09-account-cash-dom-ledger-final.log`5/5零跳过，6.50s：正常FundPanel真实Native DTO、修改撤审阅、丢确认响应精确一致/缺complete/错内容、prepare失败保输入、成功清本表单、替换保护、完整不存在不重试、readonly正常历史往返，以及**真实正常Ledger父入口**导航/精确账户/现金事件类型/金额与依据空/无自动preview或confirm。
- `g09-account-cash-dom-adjacent.log`23项中1项成本Native夹具环境遗漏，不冒产品回归；明确传已有 `g09-cost-native-snapshot.json` 后 `dom-adjacent-final.log`23/23零跳过，27.65s（现金4项，加原成本/草稿/历史/订单/结算相邻）。新Ledger第5项单独由上述最新5/5验证。
- `g09-account-cash-ts-final.log` exit0。固定D盘缓存、jobs1、Rust8MiB、testthreads1；全部Node子进程2048、单组concurrency1。
- 末尾共享存储公开合同回归 `g09-account-cash-ui-storage-final.log` exit0，1/1零跳过1.80s，编译1m06s；覆盖既有现金来源/独立记账/旧快照/实际恢复/34条分页/same-ms现金/组合篡改历史与备份拒绝。新by-id seam由上述Native公开合同另验。

## 接续与未完成

唯一 local 串行后继 `01a1000f-a9e3-7ae0-9d59-e7227e5c0eff` 已创建：派发前实时读取原主线 dispatchArguments 并显式传 model/thinking；派发后脚本回读 exit0/targetVerified=true，双方实际gpt-6.1-sol/medium；主动 wait 确认 active/inProgress/error=null，已开始真实项目/模型/最新现金检查点核验。前任本线程保持停止产品操作，仅此文档收束，不创建第二编码链。当前三入口旧完整suffix952376/123832/130307字节SHA全部preserved true；阶段末status1002/deleted0，211修改/791未跟踪。workflow audit HARD_ERRORS none，保留既有AGENTS软体积提示，不借此变更固定规则或记忆。

下一仍为现金/在途同一主能力：先核对上述最后存储日志及新源码保护/入口收据，再补与当前能力相关的损坏包恢复公开拒绝、same-ms成交、晚录早effective跨页、分字段持久化篡改（前存储已证组合篡改历史/备份拒绝）。不无谓重做已绿成本/旧guest。新普通 Release 与新guest **未做**；之前FB1D77B1/FC5F0546及730源码清单仍是旧成本阶段，不能绑定当前现金源码。新构建须先冻结当前全部本地crates含market-data、frontend/public、Tauri、identity/config/scripts/locks，再按唯一app.ps1构建并实际验新guest，无登录/激活。

随后在途沿既有 FundOrder/FundSettlement/现金账本负责人，先公开失败合同、来源/币种/截止/缺失差异、本人审阅、不变confirmed snapshot/历史误差。不把未确认申请量冒实际到账或结算，不自动写账/抵销/覆盖。真实来源格式/许可/准确率、本人GUI、历史实际发行receipt字节仍待授权资料。继续总审计G01–G24/G24分层证据，不冒总体完成。

保护当前 `g09-account-cash-protection-after.json` protected/formal差异均空，沿25protected SHA/bytes与四正式根330元信息。全WIP保留；正式数据/凭据/旧A/B/G01/G03/G15/schema5/设备及永久connectedAndroidTest门禁保持。本轮动态主线与自身模型已多次实核gpt-6.1-sol/medium、exit0/targetVerified=true，未来仍动态读取，禁止默认继承或降级。context_gate60.38% WARN后等待已启动存储回归exit0，已停止全部产品源码/测试/构建/GUI；本线程仅文档及唯一串行接续，接续启动必须真实ID再验。
