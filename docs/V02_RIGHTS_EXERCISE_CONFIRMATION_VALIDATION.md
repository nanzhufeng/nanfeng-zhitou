# V02 配股行权确认验证记录

日期：2026-09-13。范围仅本地 Core、SQLCipher 合同、静态检查与 Windows debug/no-bundle 构建；不启动软件、不接触真实账本、设备或发布。

已应用的配股 entitlement 现可由 Human 以精确 entitlement 指纹追加“行权确认”，并在到期前追加撤回。同一 entitlement 只允许一条活跃行权事实；自动化、已放弃、已到期、已有活跃行权、错误指纹及不可见的历史状态均拒绝。

确认只令读取报告的 `exercise_booked=true`，`cash_booked=false`。它不是现金扣款、目标证券交付或成交：不会创建、修改、修订或冲正现金、证券、交易、成本或收益事实。撤回恢复 `exercise_booked=false`；后续现金根绑定必须另作精确的负向现金根事实，证券交付也必须另作独立事实。

证据：先由缺少行权类型/状态的行为合同得到编译红灯 `.runtime/validation/v02-rights-exercise-core-red-1.log`；Core 定向绿灯 `.runtime/validation/v02-rights-exercise-core-targeted-4.log`，并覆盖 Human、放弃/到期拒绝及追加撤回。公司行为 Core 全量 `.runtime/validation/v02-rights-exercise-core-action-full-1.log`，33 passed / 0 failed；SQLCipher 定向关闭重开 `.runtime/validation/v02-rights-exercise-storage-targeted-1.log`；SQLCipher 公司行为全量 `.runtime/validation/v02-rights-exercise-storage-action-full-1.log`，21 passed / 0 failed，覆盖幂等、审计和关闭重开。

Clippy：`.runtime/validation/v02-rights-exercise-clippy-1.log` 退出 0，仅保留既有 Core 9、Storage 41 条警告。

Windows debug/no-bundle 构建：`.runtime/validation/v02-rights-exercise-app-build-1.log` 成功；`target/debug/nanfeng-zhitou.exe` 为 12,793,856 字节，SHA-256 `22B46B5034F1D0AFBD5C2E179DF6CD4F93ECD897E2E4823F32C249BF07EA2E73`。只构建未启动；验后应用、cargo、rustc 进程及 1420/5173 监听端口均为 0（`.runtime/validation/v02-rights-exercise-app-postcheck-1.json`）。
