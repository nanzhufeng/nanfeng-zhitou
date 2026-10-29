# V02 并购现金对价预扣税验证（2026-09-13）

## 本次关闭的最小边界

同币种的纯现金、现金加股票并购现在允许来源明确的预扣税。新候选在 `cash_gross`、`cash_tax`、`cash_net` 外还不可变冻结两位大写的声明辖区；正税额缺辖区、格式错误或零税额伪造辖区均拒绝。账本只形成净额现金应收，成本分配规则不因预扣税被改写。

这不是税务计算或税务申报：税额必须由已确认的公司行为详情提供，系统不反推税率、不估算、不生成税费现金事件，也不生成交易、卖出或收益。

## 门禁与重放

- 仅既有的同币种、整数换股或纯现金并购可用；独立碎股现金替代价及其正预扣税声明辖区已由 [碎股现金替代验证](V02_MERGER_FRACTIONAL_CASH_IN_LIEU_VALIDATION.md) 和本页合同覆盖。跨币、多继受、行权期限混入及其他未支持条款继续拒绝。
- 预扣税可省略（等于零）；如提供，必须精确、非负且严格小于总现金对价，净额必须为正。正税额必须带两位大写声明辖区；零税额不得附带辖区。
- 纯现金黄金链：100 股 × 每股 2 = gross 200，预扣 15，净应收 185，成本 10,010。
- 现金加股票黄金链：100 股按 3:2 得 150 股继受证券、继受成本 8,008；cash gross 100、预扣 7、净应收 93、现金应收成本 2,002。
- 碎股替代黄金链：101 股按 1:2、每股现金 1、碎股替代价 8，得到 50 股继受／成本 5,055；cash gross 105、预扣 5、净应收 100、声明辖区 US。现金根仍只能绑定净额 100。
- 已有现金根事实绑定只接受净应收，而非 gross：185 的应收只能绑定 185 的同币种正向现金根。确认、绑定与撤回仍为追加事实，不写现金。

辖区字段是来源声明，不是税率推导、税收协定判断、税务居民认证或申报结论；现金根绑定仍只接受净额。

## 版本与兼容

新正税额候选使用 `corporate-action-application-v11-merger-cash-tax-jurisdiction`。旧无辖区的 v4 纯换股、v6 现金加股票与 v7 碎股替代已冻结记录保持只读重放，仍显示原净额但辖区为空；它们不能作为新正税额候选创建。回滚为拒绝新 v11 候选，不删除或改写旧记录。

## 验证证据

- Core 定向税额合同：1/1 通过：`.runtime/validation/v02-merger-cash-tax-core-targeted-1.log`。
- Core action-application 全量：29/29 通过：`.runtime/validation/v02-merger-cash-tax-core-full-1.log`。
- Storage 净额绑定定向合同：1/1 通过：`.runtime/validation/v02-merger-cash-tax-storage-targeted-1.log`。
- Storage action-application 全量：18/18 通过：`.runtime/validation/v02-merger-cash-tax-storage-full-1.log`。
- Core/Storage Clippy 退出 0；只保留既有 core 9 项、storage 41 项警告：`.runtime/validation/v02-merger-cash-tax-clippy-1.log`。
- Windows debug/no-bundle 构建退出 0：`.runtime/validation/v02-merger-cash-tax-app-build-1.log`；EXE 为 57,042,432 字节，SHA-256 `CBC68E98BFA2FA4519D7FB7F70AEF0DC622A2F00EC6DAF2DFF2C310F73738ED2`。

ADR-115 定向红灯、辖区／旧版本兼容合同、Core38/38、Storage26/26、受影响合同 Clippy 和 Windows debug 构建均通过：`.runtime/validation/v02-merger-tax-jurisdiction-{core-red-1,core-green-2,legacy-core-green-1,core-full-2,storage-red-1,storage-green-2,storage-full-1,core-clippy-1,storage-clippy-1,windows-build-1}.log`。碎股替代的正税额／辖区、v7 无辖区核心只读重放、v7 格式在存储新命令入口的拒绝，以及 v11 SQLCipher 关闭重开净额绑定进一步覆盖，Core40/40、Storage27/27：`.runtime/validation/v02-fractional-tax-jurisdiction-{core-targeted-2,legacy-core-1,core-full-1,storage-targeted-1,legacy-storage-2,storage-full-2,core-clippy-2,storage-clippy-1,windows-build-1}.log`。Clippy 仅保留既有 core 9 项、storage 41 项警告。

未运行 EXE；构建完成后 `nanfeng-zhitou`、`cargo`、`rustc` 进程以及 1420/5173 监听端口均为 0。

## 仍未关闭

碎股现金替代已使用独立的每份碎股替代价来源字段与成本／现金应收合同，不能把它混入现有 `cash_per_unit`；其同币种正预扣税与声明辖区组合现已验证。跨币、真实税率／税务资料核验、多继受、配股生命周期、真实券商/银行资料、实际 GUI 与正式发布均未实现；V02 不整体放行。
