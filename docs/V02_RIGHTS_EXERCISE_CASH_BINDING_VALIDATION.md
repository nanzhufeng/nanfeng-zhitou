# V02 配股行权负向现金根绑定验证记录

日期：2026-09-13。范围仅本地 Core、SQLCipher 合同、静态检查与 Windows debug/no-bundle 构建；不启动软件、不接触真实账本、设备或发布。

已确认行权的配股 entitlement 现可由 Human 以精确 entitlement 指纹追加绑定一条已有的负向现金根事实，并可追加式撤回。同一 entitlement 和同一现金根均只允许一条活跃绑定。自动化、未行权、已放弃、已到期、重复活跃或错指纹均拒绝。

SQLCipher 写入与读取严格复核现金根：同账户、同币种、根版本必须为 1、根记录时间早于绑定、金额必须精确等于 `-maximum_subscription_cash`，且现金生效业务时点不得早于行权请求。正向金额、错金额、行权前现金、已修订或已冲正根均不能绑定或在读取时 fail closed。根冲正后的历史绑定会令审计 fail closed；撤回绑定可恢复报告可读，但不会掩盖审计对已失效历史关联的拒绝。

绑定只令 `cash_booked=true`；它不创建、修改、修订或冲正任何现金事件，也不创建证券持仓、成交、卖出、成本或收益。目标 Listing 证券交付仍是后续独立事实。

证据：缺类型/入口的红灯 `.runtime/validation/v02-rights-cash-binding-red-1.log`；Core 定向 `.runtime/validation/v02-rights-cash-binding-core-targeted-1.log`；SQLCipher 定向 `.runtime/validation/v02-rights-cash-binding-targeted-9.log`，覆盖正向金额、行权前现金、精确负向根、幂等、关闭重开、撤回、根冲正后的报告与审计 fail closed。Core 公司行为全量 `.runtime/validation/v02-rights-cash-binding-core-action-full-1.log`，33 passed / 0 failed；SQLCipher 公司行为全量 `.runtime/validation/v02-rights-cash-binding-storage-action-full-3.log`，22 passed / 0 failed。

Clippy：`.runtime/validation/v02-rights-cash-binding-clippy-1.log` 退出 0，仅保留既有 Core 9、Storage 41 条警告。

Windows debug/no-bundle 构建：`.runtime/validation/v02-rights-cash-binding-app-build-1.log` 成功；`target/debug/nanfeng-zhitou.exe` 为 12,793,856 字节，SHA-256 `7DACEFABE74A6358A90F0CC81612C1E690D0023731F2FD6A29DDA519D5487B11`。只构建未启动；验后应用、cargo、rustc 进程及 1420/5173 监听端口均为 0（`.runtime/validation/v02-rights-cash-binding-app-postcheck-1.json`）。
