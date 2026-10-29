# V04 身份多币种汇总验收

2026-09-09；MC-03/04/08/12 V04、MC-13；基线88c520c。范围见[V04 FX终端范围](V04_FX_TERMINAL_SCOPE.md)，决策ADR-063。本增量完成，不关闭完整V04或V00–V10。

## 行为与所有权

身份全部账户按明确报告币、UTC业务时点、市场偏移及行情/FX时效只读汇总。原币现金和全部持仓估算分别展示；全部分项可转换才显示估算总值，任一缺口为partial_unknown，总值Unknown。官方值始终Unknown，外部源未验证。FX事实唯一所有者仍为fx_rates/FxContext，复用V01严格convert；只允许直接方向，不倒数、不自动寻路、不跨币猜测或陈旧兜底，同时间正反向矛盾仍按原契约阻断。

本地FX文件通过独立明确授权归档：原文、SHA、权限声明、理由与规范观测/上下文在同一事务保存。汇总本身不写金融或来源事实。其他模块合法上下文不会自动获得本轮本地授权资格；外来身份上下文/账户拒绝。UI明确确认后冻结报告，绑定参数、账户/现金/交易/上市映射/行情/审阅/FX前缀；预览超过5分钟、来源指纹变化或未确认拒绝。后续冲突仅改变当前重读，历史按冻结前缀重放。

新增身份catalog 13–15，不修改已有迁移SQL。旧库审计只读、缺新表不创建；显式打开流程才迁移。恢复审计和ActiveControl事实指纹纳入FX与冻结历史，无新增事实保持旧指纹。恢复工作区允许读取汇总/历史，拒绝FX归档/冻结；设置功能审阅已同步建议保留在折叠审阅区。

## 定向证据

- storage单元2项：旧catalog审计前后schema计数不变、显式迁移；其他语义/foreign owner FX不能误授权。
- identity_workspace_contract 7项：USD100+HKD200转换EUR110；缺FX、反向、无授权、过期、冲突失败闭合；过期预览/变化指纹拒绝；冻结重放和备份恢复；原金融快照不变。持仓路径现金799、缺行情/blocked/映射不唯一时holding与total均None；行情齐全总1039；只读查询前后所有业务表行数一致。包含原身份文件、恢复和active回归。
- 既有fx_rates_contract 2项及fx_reporting_contract 10项通过，保留原直接/显式路径契约；本入口不调用显式路径。
- native 22项：绑定身份、未确认冻结拒绝、readonly读取/历史允许且两类写入拒绝，其他原生回归通过。
- TypeScript、前端打包、Windows EXE构建通过；Bible原始包53文件SHA无差异；git diff --check通过。

## 真实Windows合成路径

固定程序：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`。

SHA-256：`29413f6bee2d9e714a4dbf3dae4aca2e936acc8527a7b2589ded588c27b35eb1`。

真实WebView2界面选本地FX文件、权限声明和明确归档；三个合成账户得到：

|账户|原币现金|原币持仓估算|报告币贡献|
|---|---:|---:|---:|
|Alice 身份财务验收 USD|1093|12|994.5 EUR|
|文件验收 USD|799|240|935.1 EUR|
|文件验收 HKD|6995|3100|1009.5 EUR|

USD→EUR 0.9、HKD→EUR 0.1，合计2939.1 EUR。未复选时冻结按钮禁用；明确确认冻结后追加同业务时点USD→EUR 0.8，当前为Unknown且显示fx_conflict，HKD已知分项保持。冻结`25813870d9eeba0b90b37545d2a821a2`仍为2939.1。原生重启及独立备份恢复后历史逐字段一致；恢复只读UI无归档/冻结写按钮，原生拒绝两类写请求。恢复完成后返回当前主库，原1093/799/6995与2/1/1交易数量不变。

本地证据：`.runtime/validation/fx-terminal/`的result.json、complete.png、partial.png、ui-run.log、storage.log、unit.log、fx-regression.log、native-test.log、frontend.log、build.log、bible.json、final-binding.json。两个截图已目视核对，数字/Unknown/来源和确认入口可见。只保留本地合成证据，未提交缓存或凭据。备份和新只读恢复目录保留；本轮服务及EXE已关闭，17365/9349监听归零。

## 限制和回退

无真实账号/API、官方值、供应商真实性或东方财富完整适配证明；全部样本为本地合成，非正式发布。本轮保持声明官方与外部未验证的区别。市场偏移/日期由用户明确，不自动推断DST。当前UI沿用现有基础样式，未宣称独立视觉设计基线完成。

原生测试日志存在SQLCipher VirtualLock资源警告，测试仍通过；Windows程序构建仅有链接器导入库提示。context_gate因全局codex_thread_token_audit.py缺失未完成，记录在context-gate.log，未修改全局工具。

回退保留Git版本、固定EXE SHA和加密备份；不删除新事实或覆盖旧主。带catalog15的新库不可交给旧二进制当成已验证兼容库；必要时用旧版对应备份独立审阅，主库切换仍走既有明确确认流程。
