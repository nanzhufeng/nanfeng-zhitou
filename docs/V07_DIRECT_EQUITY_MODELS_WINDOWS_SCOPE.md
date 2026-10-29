# V07 直接每股模型 Windows 序列化与恢复只读最小闭环提案

状态：ADR-100 的合成隔离 Windows 证据已完成。PE 与股权 FCF 均已到达真实表单并闭合候选、发布、重启与只读恢复；它不重复已完成的 `fcff_dcf` Windows 路径，也不表示完整 V07 已验收。对应 MC-06/12/13、ADR-100；实际证据见 [验证记录](V07_DIRECT_EQUITY_MODELS_WINDOWS_VALIDATION.md)。

## 用户闭环

在全新 `foundation-probe` 隔离根与本机 loopback 合成身份中，分别选择 PE 和股权 FCF 模型。每个模型使用既有的合成 Thesis/PublicFact，填写本模型的 Bear/Base/Bull 每股输入、倍数、适用性和风险，保存候选，经现有一次性预览/本人复选发布不可变版本；停止并重启同一根后按 ID/历史读回；再经既有加密备份恢复为独立只读工作区，按 ID/历史读取同一版本，并拒绝候选、预览、发布和取消写动作。

## 所有者、范围与门禁

- `core::valuation` 是 PE `pe-forward-equity-v1` 与股权 FCF `equity-fcf-forward-multiple-v1` 的公式、适用性、敏感性和 Unknown 唯一所有者；`storage::valuation` 只追加/重放不可变版本；identity 与 `ValuationPanel.tsx` 仅传递现有字段、token 和读模型。
- 直接每股模型的冻结 payload 与结果中，净现金、债务、基本/稀释股数及企业价值桥字段必须为空；任何 UI 残留、payload 混入或恢复后出现桥字段都是关闭状态，不可发布。每个模型至少覆盖一组明确适用性选择；不得把一个模型的真实 UI 成功外推到另一个。
- 仅本机 SQLCipher、合成资料、`foundation-probe`、WebView2 CDP 与 loopback 身份服务。没有真实行情/财报/API/账户/交易、Android、发布，也不触碰旧未知来源字节兼容边界或 `identity_client.rs` 的既有格式 WIP。

## 最小验收与回滚

1. 定向 core/storage/identity 合同：两个模型的已冻结 formula、独立每股敏感性、桥字段缺失、错误桥接/缺失或不适用输入关闭；发布、重启、备份恢复按 ID/历史相等，恢复拒写。
2. 当前源码 EXE 的隔离真实 DOM：PE 一次、股权 FCF 一次，各自填写 → 预览 → 复选发布 → 精确停止/重启读回 → 加密恢复独立只读读回；只记录该模型的证据，不汇总成完整 V07。
3. 失败即保留隔离根、备份与日志；回退仅限该增量的定点补丁，不覆盖既有 WIP 或将 DCF 已验证路径改写为共享基线。

## 2026-09-11 实际完成

有界短根诊断已证明同一 Tauri 登录会在 245 ms 建立私有加密库；此前 5 秒 UI 等待不是产品初始化结论。随后在新的短隔离根中，PE（金融企业适用性）与股权 FCF（非金融企业适用性）均按本范围完成真实 DOM 发布、重启按 ID 读回、备份恢复只读 DOM 读回和拒写。没有修改业务/启动/兼容代码或既有格式 WIP；完整 PID、CDP、日志与截图见验证记录。
