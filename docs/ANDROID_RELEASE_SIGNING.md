# Android 正式发行身份

南枫智投包名 `com.nanzhufeng.zhitou.poc`，固定 alias `nanfeng-zhitou-release`，发行证书 SHA-256：

`d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`

后续覆盖安装始终复用此身份，不重新生成、不以 Debug／Probe／临时或其他 App 签名代替。安装前实际验签并核对既有安装；不匹配即停止，不卸载、不清数据绕过。仅适用于本 App，不作为其他产品的默认签名。

## 平台构建入口

| 环境 | 正式包构建 |
|---|---|
| macOS | 从根目录运行 `python3 scripts/android-build-mac.py --release --target aarch64`。Gradle 先读取完整的本 App 签名环境变量；环境变量均为空时，可使用用户级 Gradle 属性。 |
| Windows | 从根目录运行 `scripts/android-release.ps1 -Mode Build`。缓存齐备时可用 `-Offline`。脚本可从本机受保护签名目录装载同一发行身份，解密仅限本次构建进程。 |

签名环境命名空间为 `NANFENG_ZHITOU_ANDROID_*`，Gradle 用户级备用位于 `~/.gradle/gradle.properties`，使用 `nanfengZhitouAndroid.*`。不完整的配置应按构建报错修复；签名材料和密码不得进入仓库和收据。

新检出复用 macOS Cargo 缓存时，核对当前 Android 工程已生成 `TauriActivity.kt` 和 `app/proguard-tauri.pro`。缺件时用本检出专用的 `CARGO_TARGET_DIR` 重新生成，随后用同一正式 APK 在隔离模拟器验证启动。R8 缺少这份保留规则时，静态验签仍可能通过，启动会因 `getPluginManager` 被移除而退出。

## 包体与安装回执

1. 对本次候选执行 [包体核验](../scripts/verify-android-package.py)，检查固定包名、ARM64、不可调试、签名及对齐。源码为工作区快照时另存输入指纹。
2. 记录候选包与设备原包的身份。主设备只在用户当前授权下推送已验签 APK 至临时路径，以 `pm install -r --user 0` 同签名覆盖。
3. 安装后回读 APK，核对包哈希、应用 UID、数据目录标识、首次安装时间，再清理本次临时 APK。发现签名或数据身份异常时停止。设备隔离按 [Android 验收政策](ANDROID_QA_RUNTIME_POLICY.md)，实际结果写入 [发布与安装状态](ANDROID_RELEASE_STATUS.md)。

Windows 恢复材料位于用户级受保护目录，旧交付记录中的公开身份描述为 `C:/Users/Administrator/.nanfeng/signing/nanfeng-zhitou-android/identity.json`。独立[私有加密备份仓库](https://github.com/nanzhufeng/nanfeng-zhitou-android-signing)只保存加密 PKCS12 和公开描述，密码分离存 Actions Secret。2026-10-21已完成远端恢复演练：密钥库哈希相同、证书相同、恢复私钥签名验证通过；临时接收私钥与一次性恢复工件已清理。换电脑按该私有仓库 README 恢复，禁止新建替代发行身份。证据：`.runtime/ui-implementation-20261014/android-signing-private-backup-verification.json`。

该文件不保存密码、未加密私钥或原始凭据。签名可恢复不等于某次安装或资料保真已通过；每次仍读取当前构建和安装收据。
