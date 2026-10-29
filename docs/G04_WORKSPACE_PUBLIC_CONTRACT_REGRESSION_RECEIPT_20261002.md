# G04 工作区公开合同回归收据

2026-10-02；MC-00/06/09/12/13。目标是定位市场修复后工作区 95/100 的五个失败，证明夹具与公开合同责任；只修改 `InvestmentWorkspace.interaction.mjs`，没有产品源码、Schema、凭据、业务事实或构建变更。

## 归因与修正

1. 新基金账户：提交理由为“独立本地账户”，夹具却返回 `source_summary: local use`。`identity_funds.rs` 的 `configure_fund_account` 将 `reason.clone()` 保存为来源摘要；`FundPanel.inspect` 要求正常重读摘要与原提交理由相等，因此拒绝不一致回执是正确行为。夹具按真实字段加入 platform/consent_version、修正摘要，并断言原理由、别名、新账户 null、enabled 和 confirmed。产品精确读回保护保持。
2. 手工抄录：归档后必须 `fund_view` 精确重读，再 `fund_prepare`。旧末尾两动作断言遗漏重读。改为三动作严格序列，追加只有一次归档、预览未确认断言，原字节、日期、来源与确认链保持。
3. account-only 范围：夹具预览 `scope-preview` 与保存 `account-only-scope` 不同；`fund_portfolio.rs::finish_fund_portfolio_scope` 明确使用 `id: p.id.clone()`。夹具预览使用同一 scope.id、owner/prepared_ms，确认时严格断言 token/confirmed；原组合收益请求继续断言同一范围与期初期末。
4. 研究发布与冻结转日志：`ThesisCandidate.evidence` 是非可选 Vec，核心校验拒绝空证据，`prepare_publication` 克隆候选冻结。旧两夹具缺字段，导致来源组件 map 崩溃。补齐候选 scope、作者、正文/期限/六组字段和非空合成冻结锚点；发布时保留当前 thesis_id。夹具不提供已验证原件，额外断言正式来源仍显示“证据范围或指纹未能核对”，没有产品 `??[]`，没有将未知解释成无证据。此次仅证明页面回执/引用合同，不证明合成候选能绕过领域校验发布。

## 实际验证

- 新账户定向：red 1 fail → final 1/1、0 skip，35.9338ms/总6031.1991ms，exit0。日志 `.runtime/g04-workspace-new-fund-red.log`、`g04-workspace-new-fund-final.log`。
- 四项定向：red 4 fail → final 4/4、0 skip，总6438.1937ms，exit0。日志 `.runtime/g04-workspace-four-red.log`、`g04-workspace-four-final.log`。
- 补齐冻结 thesis_id 后研究发布定向 1/1、0 skip，301.667ms/总6932.0266ms，exit0；`g04-workspace-research-final.log`。
- 最终完整工作区单次串行验证：**100/100、0 fail、0 skip、10994.4666ms、exit0**，`.runtime/g04-workspace-regression-final.log`。每个进程 Node `--max-old-space-size=2048`，无并行组、内存扩限或超时重试。首次从仓库根启动 Vite 的路径错误随后从显式 apps/desktop-mobile 工作目录纠正；它不是业务红灯。

本轮仅测试变更，不新编译或启动 Native。最新普通 Release 收据仍为 schema2、EXE93FF05BB/资源530FA060；这是前轮产物沿用，不称本轮新的构建/原生验证。前轮市场草稿产品修复及最终原生证据仍归 [市场修复收据](G04_MARKET_DRAFT_LIFECYCLE_FIX_RECEIPT_20261002.md)，不重复运行。

## 现场与后续

起始799汇总/864-uall，全部WIP保留；无worktree/reset/clean/子代理/缓存复制。只执行DOM测试和只读合同检查，正式数据库、候选资料、设备和外部服务均未操作。动态文档修改前快照 `.runtime/g04-workspace-fixture-doc-before`。回滚仅逆补本轮测试差异和动态收据，不撤回已有产品或其他WIP。

原主线01a08ba0-6c5c-7be1-939c-23b22d970eac与当前01a0fb20-3365-7bc1-9c00-dd2f13ca6dfb SQLite只读actual均gpt-6.1-sol/medium；前任也相同。阶段前context_gate40.93%OK，累计raw不作触发依据。

五项回归已解决，G04及G01–G24未整体放行。下一按G24从当前源码和最新各领域收据对齐主要剩余能力，优先寻找无需新凭据/真实来源的产品闭环；不能把旧矩阵的旧PID、Debug证据、历史next当当前事实，不能反复补已绿字段或重复财务/市场/研究/通知/恢复主要链。若需要阶段接续，保持唯一串行执行者并显式匹配原主线actual模型及推理强度，创建后回读/wait确认。

B/新密钥CredWriteW8、G15/G20 Endpoint凭据、真实基金/成交/行情/FX来源不足仍未放行；OS鼠键/多DPI/安装/生产身份/长期未验。资料不足不能称完成，也不制造来源。

下一主要目标已收窄为G01/G03安全存储正常新身份阻断。只读复核 `G03_SERVER_REVOKE_AND_CREDENTIAL_WRITE_DIAGNOSTIC_20261001.md` 与 `.runtime/g03-credential-error-probe.json`：旧独立32字节 Generic/Local Windows探针 writeSuccess=false/writeError=8，910条只为当时应用命名空间计数，不是已证实上限；VaultSvc与物理/虚拟内存余量不是容量根因证明。产品适配器在 `crates/storage/src/credentials.rs`，使用 windows_native_keyring_store。这是软件正常新身份/安全密钥初始化的实际阻断，不能永久按用户缺少凭据跳过。先依据deep-debugging-workflow核API/字段/结构和当前环境，最多三个可证伪假设，最小唯一合成目标探针须finally精确删除自身并清零内存；不读blob、不删除真实/历史条目、不改分页/加密或明文fallback、不盲重试B激活。确认因果后才最小产品修复及普通Release验证。当前仅只读复核，没有执行新写入探针；B仍未初始化，不冒称已恢复。

工作流审计 `g04-workspace-fixture-workflow-after.json` hard_errors=[]；旧非JSON审计输出首次JSON解析失败仅为读取形式，改用脚本--json后核实。现有软警告留存，不修改全局Skills/规则。

阶段收口800汇总/865-uall，context_gate50.33%OK。唯一后继01a0fb2b-0573-7aa2-9535-4062bbd1feae显式gpt-6.1-sol/medium创建；SQLite三方actual一致，wait_threads确认active/inProgress并已开始安全存储阻断只读定位。前继01a0fb20停止源码/测试/构建，仅回核交接；因主要目标阶段变化接续，不因累计raw tokens。
