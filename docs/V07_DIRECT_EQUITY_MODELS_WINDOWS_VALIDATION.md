# V07 直接每股模型 Windows 验证记录

## 2026-09-12：冻结组合来源入口回归

- 当前 EXE 在全新 `.runtime/v07eq-models-g-20260912-source-ui-r6`、独立 WebView2/CDP 与 loopback 合成身份下，实际打开“透明估值与机会审阅”后可见并打开“冻结组合来源”。读取空的本人冻结历史不会生成金额，所选证券的来源读取按钮保持禁用；这证明入口不会把缺来源伪造成零或可预览条件。
- P-02 的 `v07-concentration-source-ui-r17` 隔离路径另建合成账户、两股 MAP、合格报价/交易时段与冻结总览，页面实际显示现金 `980`、组合 `1000`、所选仓位 `20` 与 `MAP · 冻结市值 20 USD`。类别输入在门禁复选前禁用、复选后才可填入 `P-02 合成类别`；不接受用户输入市值。
- `v07-concentration-source-ui-r25` 在相同合成路径继续发布 Thesis 与估值、在发布后时点冻结组合、读取来源、填写完整类别映射，并完成机会观察预览、复选和确认保存。脚本先复现并保留了“汇总早于估值发布”的正确拒绝，再按真实业务时序通过；不放宽时点、来源或确认门禁。

## 2026-09-12：Native 默认栈验收边界

- 短身份门禁合同 `failed_check_closes_every_financial_state_and_persist_failure_denies_offline` 在 `foundation-probe`、Windows 默认测试栈下 **1 passed, 0 failed**。
- 两个长生命周期合同 `valuation_publication_and_observation_tokens_readonly_lock` 与 `watch_actions_require_tokens_checkbox_lock_readonly` 均在各自首次 Finance 调用处稳定以 `STATUS_STACK_OVERFLOW` 退出；这不能被解读为估值、观察或只读业务断言失败。
- 未采用 `RUST_MIN_STACK`、自建大栈线程或忽略测试的规避方式。后续必须将长合同按发布/观察/只读边界拆为独立短合同，再在默认栈下重新验证。
- 当前 `target/debug/nanfeng-zhitou.exe` 另以全新 r9 隔离根受控启动：窗口标题为“南枫智投 · 工程验证”，唯一直接子进程是 `msedgewebview2.exe`，`conhost.exe` 子进程数为 `0`，随后按该 EXE 的精确 PID 退出。故应用打开不会附带黑色控制台窗；此前把终端自身的既有 `conhost` 按时间误计入的宽松检查已废弃。
- 同一隔离路径继续完成 P/E 与股权 FCF 的候选、预览复选发布、精确重启回读及加密恢复只读回读。`result.json` 为 `passed=true`，发布 ID 为 `b4c55d64b6f64525433f10ed085eeaf9`、`230def5662fe875ddd973f0a3f8b52c7`；三张截图齐全、目录无 `failure.json`、Native 与服务 stderr 均为 0 字节。
- 此 Windows 路径尚未构造真正冻结总览后提交来源观察，故只证明空历史入口不伪造条件；来源观察的存储端到端确认与加密恢复只读验收见 `identity_valuation_publication_observation_tokens_and_recovery` 合同。两者均不代表真实数据、账户或交易。

## 2026-09-12：当前 EXE 干净复跑

- 使用全新 `.runtime/v07eq-models-g-20260912-clean`、独立 WebView2/CDP 和 loopback 合成身份，PE `pe-forward-equity-v1` 与股权 FCF `equity-fcf-forward-multiple-v1` 各自完成实际表单填写、预览复选发布、重启 DOM 读回和加密恢复只读 DOM 读回。
- `result.json` 为 `passed=true`，两份发布 ID 为 `cc3f170a569d0364efea3635baf49d70` 与 `d0e4c8e8ba0260b372a002825b1afd68`；三张截图齐全，目录无 `failure.json`，Native 与本地身份服务 stderr 均为 0 字节。旧 2026-09-11 验证目录不覆盖。
- 本轮仅刷新当前源码的隔离合成 Windows 证据；不代表真实财报/行情、交易、Android、发布或完整 V07 放行。

状态：已完成 ADR-100 所限的 PE 与股权 FCF 隔离 Windows 闭环；这不是完整 V07、真实行情/财报/API/账户/交易、Android 或发布验收。仅使用当前 `target/debug/nanfeng-zhitou.exe`、本机 loopback 身份服务、合成身份/研究资料与隔离根。

## 2026-09-12：Native 默认测试栈修复与回归边界

- 已确认根因不是估值计算或 WebView2 运行时：身份总分发函数会为恢复、切换、基金及其他无关工作流共同保留栈空间，导致证据丰富的 `ValuationPrepare` 在 Windows 默认 Native 测试栈溢出。
- `Runtime::act` 现将估值、卖出跟踪和类型化决策的既有独立处理器前置到等价窄分发路径；该路径仍执行身份匹配、在线／离线状态、撤销记录、控制租约、只读门禁、账本打开和原有公开 Ledger 操作。大型估值预览直接在其最终堆位置构造。
- 未使用 `RUST_MIN_STACK`、自建大栈线程、忽略测试或 OS 栈设置。`cargo check -p nanfeng-zhitou --features foundation-probe --offline`、`valuation_publication_and_observation_tokens_readonly_lock`、`watch_actions_require_tokens_checkbox_lock_readonly` 均已通过默认栈验收。
- 历史卖出跟踪／类型化决策夹具中的 UTC 假设已统一为证券交易所时区；完整命令 `./scripts/cargo.ps1 test -p nanfeng-zhitou --features foundation-probe --offline` 现为 44/44 通过。已验证的实际 Windows WebView2 发布、重启和恢复只读证据不因此扩大为跨工作区全量结论。

## 实际证据

- EXE SHA-256：`49a3e4f4fb48e5d4e1d7b78846ced5becfc9d9a846c67bf42e19a02cdfe61fdb`。最终根为 `.runtime/v07eq-models-g-20260911`；完整 CDP、日志、截图和机器可读结果在 `.runtime/validation/v07-direct-equity-models-cdp-20260911/`。
- 45 秒有界短根诊断先直接调用同一 Tauri `identity_action(login)`：245 ms 返回 online、已认证 profile 与私有加密库；5 秒检查已见 session/private vault 的数据库与 head。故此前短根 UI 脚本未见状态是等待机制问题，不能计为产品初始化失败；长根路径风险仍只作为历史诊断，不被写成唯一根因。
- 在最终新根的真实 WebView2 DOM 中，PE 选择 `financial_business`，合成 Bear/Base/Bull 每股输入为 `4×10`、`5×12`、`6×14`，保存候选 `234b6c88f62844afbe1d759024505f5d`，经包含 `per_share_scenarios` 与适用性的预览和本人复选发布 `22a46eabfd5eecfcbf532616ca1f6696`；冻结公式为 `pe-forward-equity-v1`。
- 同一真实表单中，股权 P/FCF 选择 `normalized_positive_non_financial`，保存候选 `fbafee654beb4bdda72987febbf0768a`，经包含 `per_share_scenarios` 与适用性的预览和本人复选发布 `247d819fc123856bbe15eda81ee80dc4`；冻结公式为 `equity-fcf-forward-multiple-v1`。两者冻结候选均断言净现金、债务、基本/增量股数桥字段为 `null`。
- 精确停止后重启同一根，DOM 均按候选 ID 显示两个发布版本，读模型按 ID 与已发布冻结对象深相等。随后创建加密备份、恢复到独立只读工作区；只读 DOM 再次显示两个 ID，读模型深相等，估值候选/发布写按钮不存在，Native 的候选、预览和发布写请求均被只读边界拒绝。
- 最终服务 PID `119672`、EXE PID `114588`（首次）与 `89992`（重启）均为该隔离运行记录的精确 PID；收尾审计确认 17365/9444/9445/9446 无监听、无 `nanfeng-zhitou.exe`。Native stdout/stderr 与服务 stderr 为空，服务 stdout 仅确认 loopback 17365；CDP 没有 page error，只有 Chromium 密码字段可访问性 verbose。

## 边界

该证据只证明当前 SHA 的两种直接每股模型在合成隔离 Windows 路径中能序列化、不可变发布、重启读回及只读恢复拒写。它不替代 FCFF 倍数/DCF、真实资料或市场连接、交易与完整 V07 的后续验收。
