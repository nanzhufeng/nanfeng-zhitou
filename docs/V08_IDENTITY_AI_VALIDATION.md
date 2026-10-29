# V08 身份本地 AI 主判断链验收

状态：本地合成增量已实现并完成定向与实际 Windows 闭环；完整 V08 / V00–V10 未关闭。基线 a9699cb，MC-07/06/12/13，ADR-068。范围见 [Scope](V08_IDENTITY_AI_SCOPE.md)，模型职责以 AI_ROUTING_OVERRIDE_20260902 为唯一正文。

## 行为与边界

复用既有 ai_routing / ai_workflow：当前身份正式估值、精确Thesis和证据生成冻结任务，保留计划模式、风险、角色、输入锚点/指纹、schema/prompt/privacy/budget/price版本。AUTO快速Pro、标准Pro→Sol、高风险Sol→Opus；手动快速Pro、标准Sol、深度Sol→Opus、极致Opus→Fable；P0 Flash和Grok仅证据，Fable不自动。Sol/Opus不可用保留初判/待独立复核，不降级。

实际provider固定local-synthetic，endpoint/model_id未配置、实际模型和usage/token未知，合成费用不是真实API账单。私有研究/估值输入须明确授权，资料仅本地。报告formal_write_allowed和real_api_called均false，结果仅候选，不生成正式研究、估值、决策、订单或现金事实。

创建、Begin、Finish、费用明确、重试授权、候选审阅和任务取消均有冻结预览token与独立复选。Native只持有一个AI预览，错误token/锁定/切换/过期/新事实变化失效；取消预览零写。确认事务重验owner、全量研究/估值/任务审阅指纹、规范输入和核心append规则，原子追加Finished与Stage。未知费用不当零且remaining_budget为空；结果未知须明确接受重复费用并授权同阶段重试，明确费用不能替代授权。

2026-09-11 增量：已持久化但没有 Finished 的 attempt 重开后仍为 `ResultUnknown`，但此前没有独立的审计恢复命令。`reconcile_unknown` 只接受未完成 attempt、`process_interrupted` 或 `timed_out` 及非空理由，并冻结既有 `ResultUnknown + Unknown` 费用 Finished 事实；它不发 Provider 请求、不捏造 usage/费用，也不允许跳过费用核实或重复收费授权。身份合同与实际隔离 Windows WebView2 均覆盖“Begin → 精确进程中断 → 重开 → 登记未知 → estimated 费用 `0.1` → 明确重试 → 第二 attempt → 备份只读恢复拒写”。这只是 local-synthetic 的执行恢复语义，不是实际 Provider 调用或生产模型验收。

catalog23只追加ai_workflow_facts；active/recovery纳入规范事实，空历史兼容。纯读无报告缓存；恢复Ledger/Native双层拒绝全部AI动作及取消预览。Native独立领域分发与Box预览/响应保持，实际Windows未发生栈溢出。

## 验证

- 核心工作流8、存储路由1/路由进程1/工作流5/工作流进程1，共16项通过；覆盖计划职责、schema/引用、失败、篡改与重算哈希、未完成attempt、费用、跨进程中断与幂等。
- 身份工作区12项通过。新增AI合同覆盖隐私、精确路由与actual model未知、复选/过期/竞争预览、未知费用和结果、Sol/Opus失败、预算、手动极致、候选审阅、异身份、新研究失效、备份恢复/只读；有效Task后追加非法owner事实的事务回滚至零AI事实。
- Native27项通过，覆盖真实token、错token/复选/取消、推进、实际pending锁定清理及恢复读允许/prepare/confirm/cancel拒绝。纯读1项通过，total_changes不增且ai_workflow_report_cache不存在。
- TypeScript、前端与固定EXE构建通过。Native测试存在一个未使用导入和一个不必要mut警告；构建有MSVC链接提示。SQLCipher测试出现VirtualLock1453警告，系统内存锁定不据此宣称通过。
- Windows实际EXE12组通过：创建预览复选和取消零写、冻结Pro→Sol/实际模型未知、未知费用暂停、Sol不可用仅初判、显式重试/未知结果门禁、本人接受候选、风险Sol→Opus不可用待复核、手动极致Fable预览、预算暂停、重启与备份恢复事实相等、只读UI/3写取消入口拒绝、原现金/成交/基金/FX/研究/估值逐值不变。
- 首轮QA误将result_unknown+未知费用期望为cost_unknown；核心状态优先级正确。脚本改为result_unknown，同时断言unknown_cost_attempts非空和remaining_budget=null，完整复跑通过，产品代码未改；首轮事实保留。QA结束后一次诊断CDP连接被拒绝，对应owned程序已退出。
- Bible53项SHA匹配；源文件集合/逐文件SHA及QA EXE一致。context_gate仍缺全局codex_thread_token_audit.py，未改全局工具。git diff --check通过。

## 程序与材料

固定EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`。

SHA-256：`a8c43d742913a68373311712c16574f5242b3b2f850284540dea6e9ef56b7db1`。

485源码清单摘要：`64fd3d45b367ce59fad808d1dc40f5ef8271dfad5e3eda2eb2178d29bef8a167`。precommit-binding记录源文件与QA程序一致，提交后final-binding绑定commit、干净状态和CURRENT_HANDOFF SHA。

材料 `.runtime/validation/identity-ai/`：contracts.log、native-test.log、pure-read.log、frontend-build.log、native-build.log、ui-first-assertion.log、ui.log、ui.cjs、native.ps1、result.json、build-source.json、precommit-binding.json、final-binding.json、bible.json、context-gate.log、preliminary.png、recovered-candidate.png。已检查恢复候选截图中的状态、费用/实际模型说明和只读入口；最小功能审阅界面不等于完整中文产品表单或锁定视觉基线。

合成任务4、AI事实34，含首轮未知结果任务；已审阅候选任务0511fb4755f0363c4335c41d129c0b24。原现金1093 USD/799 USD/6995 HKD、成交2/1/1，基金、FX、研究、估值事实逐值保持。

最终独立恢复目录 `C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\8df5eb843405575048afbefb27e93241`；未替换主库。owned EXE与服务关闭，17365/9349监听0。

## 回退与限制

保留Git、备份及恢复目录；catalog只追加，旧代码先在兼容副本验证，不能覆盖已迁移主库。无真实模型输出、token/价格/费用、生产身份、网络证据、投资执行、正式发布或Android证据。完整V08及V00–V10未关闭。
