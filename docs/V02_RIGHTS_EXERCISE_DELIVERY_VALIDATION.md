# V02 配股行权证券交付验证记录

日期：2026-09-13。范围仅本地 Core、SQLCipher 存储、静态检查与 Windows debug/no-bundle 构建；不启动软件、不接触真实账本、设备或发布。

已在截止日前完成 Human 行权确认和已有精确负向现金根绑定的配股 entitlement，可由 Human 以继受持仓精确指纹追加确认交付到其冻结的目标 Listing。交付只令 `position_booked=true`：数量严格来自 entitlement，成本严格为 `maximum_subscription_cash`；不创建或修改现金、成交、卖出、收益或成本根事实。

交付作为独立、追加式且唯一活跃事实保存。自动化、错指纹、未行权、未绑定现金、放弃、到期后新交付、重复活跃交付或失去来源均拒绝。撤回路径仍为既有继受证券交付撤回，且不改变任何现金根或成交。

重放将 Rights 派生的冻结目标 Listing 与既有 Spin-off/并购继受持仓采用同一只读目标仓位模型，但不把它伪造成买入。已在期限内行权的权利不会在后续读取中被回溯判为到期；只有未行权权利在截止日后显示 `expired`。已交付目标仓位可在截止日后读取，并正确叠加真实目标 Listing 成交：合成 20 股、成本 50 的全量卖出 20@80 后为 0 股、成本 0、已实现收益 1,550。

现金根被冲正或修订时，原配股报告与审计继续 fail closed；不得藉由后续撤回在已无效根事实上伪造可读历史。所有条件均不涉及自动扣款、自动证券交付或自动交易。

验证证据：

- 定向 SQLCipher 合同：`.runtime/validation/v02-rights-delivery-storage-targeted-11.log`，1 passed / 0 failed；覆盖关闭重开、幂等交付、到期后读取、目标仓位、真实卖出、现金根冲正与审计拒绝。
- Core 公司行为完整合同：`.runtime/validation/v02-rights-delivery-core-action-full-2.log`，33 passed / 0 failed。
- SQLCipher Storage 完整合同：`.runtime/validation/v02-rights-delivery-storage-action-full-1.log`，22 passed / 0 failed。
- Clippy：`.runtime/validation/v02-rights-delivery-clippy-2.log`，退出 0；仅保留既有 Core 9、Storage 41 条警告。
- Windows debug/no-bundle 构建：`.runtime/validation/v02-rights-delivery-app-build-1.log` 成功。`target/debug/nanfeng-zhitou.exe` 为 57,048,064 字节，SHA-256 `C5E297682C979FC4BD371A5A77B298DC3EDE6E91A8B5760F2E603F978F790814`；只构建未启动，验后应用/cargo/rustc 进程及 1420/5173 监听端口均为 0。

V02 仍未整体放行：配股出售、跨币成本/税务、多继受复杂交错、真实资料对账及实际 GUI 均未完成。
