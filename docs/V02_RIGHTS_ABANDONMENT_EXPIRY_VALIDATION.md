# V02 配股权利放弃与到期验证记录

日期：2026-09-13。范围仅本地 Core、SQLCipher 合同与静态检查；不启动软件、不接触真实账本、设备或发布。

已为已应用的配股 entitlement 增加 Human 明确放弃的追加事实及其追加式撤回。两者均绑定 entitlement 的精确指纹；同一 entitlement 只能有一条活跃放弃事实。放弃仅可作用于未到期、未放弃且未有行权/现金入账标记的权利；撤回也只能在到期前发生。

到期不是自动写入事实：读取时业务时点严格晚于 exercise deadline 才显示 `expired=true`。放弃、撤回和到期不会创建或修改现金、证券、成交或收益；行权、现金扣款与证券交付仍留待后续增量。

证据：Core 公司行为合同 `.runtime/validation/v02-rights-abandon-core-action-full-1.log`，32 passed / 0 failed；SQLCipher 公司行为合同 `.runtime/validation/v02-rights-abandon-storage-action-full-1.log`，20 passed / 0 failed，覆盖关闭重开、缓存审计及到期只读状态；Clippy `.runtime/validation/v02-rights-abandon-clippy-1.log` 退出 0，仅保留既有 Core 9、Storage 41 条警告。

Windows debug/no-bundle 构建：`.runtime/validation/v02-rights-abandon-app-build-1.log` 成功；`target/debug/nanfeng-zhitou.exe` 为 57,048,064 字节，SHA-256 `984B90502125CB2CA3AC14EB9F4EADEFE12C5270223E51007B2A8176E8743247`。只构建未启动，验后应用、cargo、rustc 进程及 1420/5173 监听端口均为 0。

后续行权前置身份门禁：新配股候选必须冻结有效交付 Listing/版本，SQLCipher 入口复核目录中的目标证券、同币种、有效区间和知识时点；旧记录可按缺省字段重放。定向关闭重开证据为 `.runtime/validation/v02-rights-listing-storage-targeted-2.log`。这不是行权、现金扣款或证券交付。
