# Android 正式发行身份

南枫智投包名 `com.nanzhufeng.zhitou.poc`，固定 alias `nanfeng-zhitou-release`，发行证书 SHA-256：

`d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`

后续覆盖安装始终复用此身份，不重新生成、不以 Debug／Probe／临时或其他 App 签名代替。安装前实际验签并核对既有安装；不匹配即停止，不卸载、不清数据绕过。仅适用于本 App，不作为其他产品的默认签名。

从项目根执行 `scripts/android-release.ps1 -Mode Build`；依赖已缓存时可加 `-Offline`。它优先使用完整的 `NANFENG_ZHITOU_ANDROID_*` 进程环境变量；否则从用户级受保护签名目录载入本 App 身份并仅在当前构建进程解密。Gradle 受控备用为用户级 `~/.gradle/gradle.properties` 的 `nanfengZhitouAndroid.*` 命名空间。部分配置即失败，不混用凭据来源。普通模式不会生成或覆盖既有密钥。

构建成功后实际检查签名、包名、ARM64、不可调试，再生成中文命名产物及 `.runtime/android-release-build.json` 收据。构建入口不枚举、安装或测试设备；所有环境禁止 `connected*AndroidTest`。真机安装必须有用户当前授权，按正式包安全覆盖流程独立执行与验证。

签名材料位于用户级受保护目录，公开身份记录为 `C:/Users/Administrator/.nanfeng/signing/nanfeng-zhitou-android/identity.json`。独立[私有加密备份仓库](https://github.com/nanzhufeng/nanfeng-zhitou-android-signing)只保存加密 PKCS12 和公开描述，密码分离存 Actions Secret。2026-10-21已完成远端恢复演练：密钥库哈希相同、证书相同、恢复私钥签名验证通过；临时接收私钥与一次性恢复工件已清理。换电脑按该私有仓库 README 恢复，禁止新建替代发行身份。证据：`.runtime/ui-implementation-20261014/android-signing-private-backup-verification.json`。

该文件不保存密码、未加密私钥或原始凭据。签名可恢复不等于某次安装或资料保真已通过；每次仍读取当前构建和安装收据。
