# V02 并购碎股现金替代验证记录

日期：2026-09-13  
范围：本地代码、自动化合同、SQLCipher 关闭重开、静态检查与 Windows debug/no-bundle 构建；不启动软件，不接触真实账本、设备或发布。

## 本次闭环

`CorporateActionTerms.cash_in_lieu_per_fractional_successor_unit` 是独立于
`cash_per_unit` 的可选来源字段。它只允许同币种、单一继受证券、纯换股并购中产生
精确有限碎股的最小路径：继受数量必须同时有正的整股和正的碎股；系统交付碎股向下取整
后的整股，并将碎股按该独立单价形成现金替代应收。若同一并购另有每股现金对价，两项
现金精确相加为同一笔应收，不拆成伪造的现金事实。

付款日、继受 Listing 身份与显式的继受成本比例必须冻结。成本按该比例在已交付整股和
碎股现金替代之间精确拆分；可选既有预扣税继续冻结 `gross/tax/net`，现金根事实绑定只
接受净额。现金替代仍须走既有 Human 确认和追加式现金根绑定，绝不直接写入或修改
`cash_events`。

黄金值：母仓 101 股、成本 10,110，按 1:2 换股、碎股替代单价 8、继受成本比例 1/2，
得到继受整股 50／成本 5,055，碎股 0.5 对应 gross/tax/net 4/0/4、现金应收成本 5,055。
若另有每股现金 1，则总 gross/tax/net 为 105/0/105，继受和应收成本仍各 5,055。
母仓归零；不生成交易、卖出、现金事实或已实现损益。

## 明确拒绝范围

- 无整股、无碎股、非正或非有限数量／金额；
- 跨币、多继受证券、缺付款日／Listing／成本比例，或成本比例不构成严格拆分；
- 实际现金到账、税务辖区校验、配股生命周期、真实资料和 GUI。

上述输入均保持 fail closed，V02 不因此整体放行。

## 验证证据

- Core 定向混合对价合同：`.runtime/validation/v02-mixed-fractional-cil-core-targeted-2.log`；
  Core 全量：`.runtime/validation/v02-mixed-fractional-cil-core-full-2.log`，通过（其中公司行为合同 31/31）。
- SQLCipher 定向关闭重开及现金根绑定合同：
  `.runtime/validation/v02-mixed-fractional-cil-storage-targeted-1.log`；公司行为 Storage 全量：
  `.runtime/validation/v02-mixed-fractional-cil-storage-action-full-1.log`，19 passed / 0 failed。
  完整 Storage 套件曾在无关既有 `cross_currency_trade_cash_workflow_contract` 后停滞，已精确终止其测试进程；不将其称为全库通过。
- Clippy：`.runtime/validation/v02-mixed-fractional-cil-clippy-1.log`，退出 0；仅保留既有
  core 9、storage 41 条警告。
- Windows debug/no-bundle 构建：
  `.runtime/validation/v02-fractional-cil-app-build-1.log`，退出成功；
  `target/debug/nanfeng-zhitou.exe` 为 57,048,064 字节，SHA-256
  `956B999B32C88B75B0DB68A43EFBEA567EB88D2B572A79F5FC12C0CC0A54488B`。
  只构建未启动；验后应用、cargo、rustc 进程及 1420/5173 监听端口均为 0。
