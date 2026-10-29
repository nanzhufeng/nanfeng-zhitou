# V02 多继受并购碎股现金替代验证（2026-09-13）

## 已关闭的最小边界

同币种多继受并购现可在不可变 v13 应用中冻结至多一个有碎股的继受与其他精确整数继受。碎股继受只交付向下截断后的正整数数量；其剩余碎股按已冻结的单一现金替代价进入与每股现金对价合并的税后净额应收。

黄金链：母仓 101 股／成本 10,110，第一继受 1:2、第二继受 1:1、每股现金 1、碎股替代价 8、预扣 5／US。冻结结果为第一继受 50／成本 5,055、第二继受 101／成本 4,044，以及 gross 105／tax 5／net 100 的现金应收／成本 1,011；三项成本精确覆盖母仓，母仓归零。

两项继受仍须 Human 以各自 entitlement 指纹独立交付。现金应收独立确认，且只能绑定同账户同币种、金额精确为净额 100 的既有现金根。撤销第一项交付后只有该目标 Listing 恢复 Unknown，第二项交付与已绑定现金根保持有效。两个目标 Listing 可只读重放；整个链条不创建或改写现金、成交、卖出、收益、税费或外汇事实。

## 门禁

- 仅限同币种 MergerAcquisition；跨币、Spin-off 碎股、旧单继受字段、自动交付及真实税率推导继续拒绝。
- CIL 必须真的对应且只对应一项碎股继受；无 CIL 的碎股、未出现碎股却声明 CIL、两项碎股继受、截断后为零的继受数量均拒绝。
- 每项继受仍须唯一身份、正整数交付数量和有效精确成本分配；继受成本合计必须为正且严格小于母仓成本，唯一残余成本归属净额现金应收。
- 正预扣税必须冻结两位大写声明辖区；零税额不得携带辖区；现金根只匹配 net。

## 验证证据

- 红灯：`.runtime/validation/v02-multi-successor-cash-cil-core-red-1.log`。
- Core 目标与全量：42/42：`.runtime/validation/v02-multi-successor-cash-cil-core-{green-3,full-1}.log`。
- SQLCipher：候选、两项独立交付、两个目标 Listing 只读持仓重放、净额现金根绑定、关闭重开、单项交付撤销隔离和审计：29/29：`.runtime/validation/v02-multi-successor-cash-cil-{storage-targeted-1,storage-targeted-2,storage-full-2}.log`。
- 受影响 Core/Storage 合同 Clippy 退出 0；仅既有 core 9 项、storage 41 项警告：`.runtime/validation/v02-multi-successor-cash-cil-{core-clippy-2,storage-clippy-2}.log`。全包 Core Clippy 仍由未触碰的 `corporate_action_sources_contract` 既有 WIP 缺少 `successors` 字段阻断。
- Windows debug 构建退出 0：`.runtime/validation/v02-multi-successor-cash-cil-windows-build-1.log`；未运行 EXE。

多继受多碎股、跨币、真实税务资料／税率计算、真实到账对账、GUI 与发布仍未实现；V02 不整体放行。
