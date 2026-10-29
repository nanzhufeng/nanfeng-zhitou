# V02 并购应收—既有现金根事实绑定验证（2026-09-13）

## 本次关闭的最小边界

已确认的同账户、同币种并购现金应收，现在只能由 `Human` 追加绑定到一条**已经存在**的正向现金根事实。绑定不是现金写入：不会创建、修改、修订、冲正或移动 `cash_events`，也不会生成成交、卖出或已实现收益。

绑定事实冻结：应收应用 ID、确认后的应收指纹、现金根 ID、证据与记录时间。活跃绑定要求应用 ID 和现金根 ID 均唯一；撤回是独立追加事实，撤回后 `cash_booked=false`。原应收确认仍存在，因而不会被伪装成“未发生过”。

## 强制门禁

- 仅账户本人 `Human` 可写；自动化主体拒绝。
- 绑定请求的知识时点必须覆盖已确认应收；绑定记录严格晚于该确认。
- 应收必须 Ready、已确认、尚未入账，且确认后的精确指纹匹配。
- 现金必须是该账户当前有效的根记录（revision 1），正金额，同币种，精确等于应收金额；现金事实记录时间不得晚于绑定，生效日不得早于应付日。
- 现金根被修订或冲正后不再满足根事实条件，读取/审计 fail closed；不会把修改后的现金当作原到账依据。
- 应用与现金根之间只能有一条活跃绑定。重复相同命令幂等，不同内容复用 ID 拒绝。

## 合成黄金链

纯现金并购：100 股、成本 10,010、每股现金 2，先形成并确认应收 200/成本 10,010；已有 USD 现金根事实 200、生效日等于应付日后，Human 用确认后的指纹追加绑定。报告显示 `receivable_confirmed=true`、`cash_booked=true`，但 `writes_trades_or_cash=false`。SQLCipher 关闭重开后相同；撤回绑定后仍保持应收已确认而 `cash_booked=false`。

## 验证证据

- Core action-application 全量：28/28 通过：`.runtime/validation/v02-merger-cash-binding-core-public-1.log`。
- Storage 定向绑定合同：1/1 通过：`.runtime/validation/v02-merger-cash-binding-storage-targeted-3.log`。
- Storage action-application 全量：18/18 通过：`.runtime/validation/v02-merger-cash-binding-storage-full-1.log`。
- Core/Storage Clippy：退出 0；仅既有 core 9 项、storage 41 项警告，未新增本增量警告：`.runtime/validation/v02-merger-cash-binding-clippy-2.log`。
- Windows debug/no-bundle 构建退出 0：`.runtime/validation/v02-merger-cash-binding-app-build-1.log`；`target/debug/nanfeng-zhitou.exe` 为 57,041,920 字节，SHA-256 `7E176A1FB9FFE6DAD3D025E7362695E96BA13C3980749EB99C3AC2A2D2CE46B9`。

未运行 EXE；构建后 `nanfeng-zhitou`、`cargo`、`rustc` 进程以及 1420/5173 监听端口均为 0。

## 仍未关闭

这不是 V02 整体放行。碎股现金替代、跨币/税务/预扣、多继受复杂对价、配股行权生命周期、真实券商或银行对账、实际 GUI 点击与真实数据均不在本次范围内。
