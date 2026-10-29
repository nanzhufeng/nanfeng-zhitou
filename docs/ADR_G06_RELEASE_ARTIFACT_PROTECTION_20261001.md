# G06 同缓存普通 Release 产物保护

2026-10-01，MC-00/03/09/12/13。负责范围：Windows Native 构建与本地交付脚本，不改变身份、金融资料或认证算法。

问题：旧 Release 的 `release/nanfeng-zhitou.exe` 与其 `identity-service/node.exe` 正在运行。Tauri 构建既会链接 EXE，也会复制同目录资源；仅改最终 EXE 名或构建后复制不能保护旧资源。

决定：在既有固定 `D:/CodexBuildCache/nanfeng-zhitou-target`、同一 release profile 内，将唯一 Cargo bin 命名为 `nanfeng-zhitou-app`（package 名不改）；Tauri Windows 资源统一映射到 `runtime-resources/identity-service` 和 `runtime-resources/pdf-parser`。Native 只解析新资源路径，无旧目录 fallback。旧 EXE 及旧资源树保留。没有第二 target/deps/profile，也不复制整套源码或编译缓存。

构建脚本在前端暂存或编译前拒绝覆盖正在运行的新 EXE/新资源。构建收据绑定新 EXE 和整套交付资源指纹；打包只接受该收据，暂存同版 EXE/资源，再使用正常 Tauri NSIS 打包。默认软件入口使用新 bin；隔离验收仍显式 candidate-root/port，不能启动默认正式资料。

验收：先脚本路径/资源错版拒绝合同，再普通 release 构建，检查旧 EXE/资源完整摘要和 PID/listener 不变。最新 Release 实际窗口/11 模块/关于/正常隔离认证/无 Node 黑窗与打包产物分别收据。安装升级不能由 Debug 或旧包代证；真实用户资料升级仍不在授权内。

兼容与回滚：不迁移业务资料、不关闭旧软件、不改默认资料路径；回滚仅移除新 bin/资源映射及脚本增量，保留全部旧 WIP。旧安装路径的软件名称/快捷方式是否升级成功必须另行隔离验证，不由本 ADR 宣称完成。
