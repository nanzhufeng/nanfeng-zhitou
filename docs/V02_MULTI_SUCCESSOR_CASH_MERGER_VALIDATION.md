# V02 多继受现金对价并购验证（2026-09-13）

## 已关闭的最小边界

同币种多继受并购现可在一个不可变 v12 应用中冻结两个或以上精确整数继受仓位，以及独立的税后现金应收。100 股、两继受、每股现金 1、预扣 7／US 的首个黄金链为：继受 150／成本 8,008、继受 50／成本 1,001，现金 gross 100／net 93／成本 1,001，母仓归零。所有成本精确覆盖母仓 10,010。

每个继受仍须 Human 以自己的 entitlement 指纹独立交付；现金应收须独立确认，且只能绑定同账户同币种金额精确为净额 93 的既有现金根。交付后两个目标 Listing 分别只读重放 150／8,008 与 50／1,001，已实现收益均为 0。撤销第一项交付后只有该目标 Listing 恢复 Unknown，第二项交付及已绑定的现金根保持已入账，审计仍通过。整个链条不创建或改写现金、成交、卖出、收益、税费或外汇事实。

## 门禁

- 只允许同币种、多继受、正整数比例、正每股现金；碎股替代、跨币、旧单继受字段、重复身份及自动交付均拒绝。
- 正预扣税必须有两位大写声明辖区；零税额不得携带辖区。
- 继受成本之和必须为正且严格小于母仓成本，剩余精确成本唯一归属现金应收；任何吃掉全部母仓成本的现金对价候选拒绝。

## 验证证据

- 红灯：`.runtime/validation/v02-multi-successor-cash-core-red-1.log`。
- Core 目标与全量：41/41：`.runtime/validation/v02-multi-successor-cash-core-{green-5,full-2}.log`。
- SQLCipher：两个独立交付、两个目标 Listing 只读持仓重放、净额现金根绑定、关闭重开、单项交付撤销隔离和审计：28/28：`.runtime/validation/v02-multi-successor-cash-{storage-targeted-2,storage-targeted-3,storage-full-3}.log`。
- Core/Storage Clippy 退出 0；仅既有 core 9 项、storage 41 项警告：`.runtime/validation/v02-multi-successor-cash-{core-clippy-1,storage-clippy-2}.log`。
- Windows debug 构建退出 0：`.runtime/validation/v02-multi-successor-cash-windows-build-1.log`；未运行 EXE。

跨币、多继受碎股替代、真实税务资料／税率计算、真实到账对账、GUI 与发布仍未实现；V02 不整体放行。
