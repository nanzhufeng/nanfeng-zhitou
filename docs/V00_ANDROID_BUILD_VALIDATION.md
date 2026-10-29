# V00 Android 工程验证记录

日期：2026-09-02。对应 MC-09/12、D-03 与 POC-006。本文主体记录首轮 x86_64 Debug 构建及隔离模拟器五项加密存储检查；后续 Keystore、跨进程恢复、OCR 与 Schema 升级见文末引用。最新 arm64 构建/包体静态检查见 [arm64 核验](V00_ANDROID_ARM64_VALIDATION.md)，V00 整体未通过。

## 隔离范围

- 本项目 `.tools/android-sdk`：NDK 29.0.14206865、API 36、Build Tools 35，Rust 新增 x86_64-linux-android 与 aarch64-linux-android。Java 复用 Android Studio jbr 21.0.10。
- 不修改共享 SDK/既有模拟器配置，不使用任何真实手机；所有环境禁止 `connected*AndroidTest`，生成工程中另有任务图拒绝门禁，未执行该任务试探门禁。
- Tauri 生成项目位于 `apps/desktop-mobile/src-tauri/gen/android`。最低 API 24，目标 API 36，工程包名为 `com.nanzhufeng.zhitou.poc`，Debug 带 `.debug` 后缀。
- 关闭 Android 自动备份，文件共享路径只留相机缓存子目录；默认图标、Debug 配置和工程窗口不代表正式发行或设计验收。
- Gradle Wrapper 8.14.3 的分发 SHA-256 已按官方清单固定；实际下载与 Gradle 构建已完成，首轮 62 项任务执行成功。保留所选版本的弃用告警，不宣称 Gradle 9 兼容或完整发行依赖审计完成。

## 已定位的构建问题

Android 的 OpenSSL 配置要求 Unix 风格 Perl。项目已有 Strawberry Windows Perl 用于 MSVC，不能直接复用于该目标；使用 Git 的 Unix Perl，加同一已校验 Strawberry 包中的纯脚本 `Locale/Maketext/Simple.pm`、`ExtUtils` 与 `Pod` 模块，不混入 Windows Config/XS 二进制。过程变量局部设置，退出恢复。

递归 make 会再次经过 MSYS 环境转换。`PERL5LIB` 保持 Unix 路径并加入 `MSYS2_ENV_CONV_EXCL`，否则盘符冒号会破坏模块搜索。[MSYS 路径与环境转换](https://www.msys2.org/docs/filesystem-paths/)

NDK 编译路径使用临时 ASCII 盘符别名 N:，指向项目原目录；不搬迁源码或复制第二份完整构建缓存。C 编译、归档、ranlib 使用明确的原生工具路径；不通过关闭 SQLCipher/OpenSSL 加密解决编译问题。

### 长链接参数的独立复现

同一合成静态库和 Rust cdylib，使用 600 个静态库参数触发长响应文件：

| 方式 | 实际结果 |
|---|---|
| 物理中文路径，NDK clang.exe | 失败，lld 报路径编码错误 |
| 同一文件的 N: ASCII 路径 | 成功 |
| 物理中文路径，经本项目链接适配器 | 成功；原响应文件字节不变；自有临时响应文件清理完毕 |

较短的 `.cmd` 和 `.exe` 链接均曾通过，因此不能把问题简化为“任何中文路径都不能编译”或单纯的批处理问题。完整应用第一次改用原生 clang 和 `-no-canonical-prefixes` 后解决了 sysroot 路径错误，但仍有 Tauri 依赖的物理中文路径，尚未通过链接。

`scripts/android-linker.rs` 是仅供构建的标准库工具：从 ASCII 根目录取得实际物理路径，只转换带目录边界的本项目路径；同时支持直接参数与 Rust 的 UTF-8 gcc 风格响应文件，保留原文件，用自有临时响应文件调用原生 clang。该工具不进入安装包，不改第三方依赖源码或 NDK 文件。

Tauri CLI 2.11.4 的 `configure_cargo` 会重写目标专用 LINKER/RUSTFLAGS，第一次目标环境变量方案没有生效。构建入口使用 Cargo 的 `CARGO_ENCODED_RUSTFLAGS` 明确指定链接工具，并保留上游 `android`、`log`、`OpenSLES` 三个系统库参数。[已核对的 Tauri 源码](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.11.4/crates/tauri-cli/src/mobile/android/mod.rs)、[Cargo 配置优先级](https://doc.rust-lang.org/cargo/reference/config.html#buildrustflags)

上述独立复现及日志保留在被忽略的 `.runtime/android-link-probe`。完整原生库随后链接通过，日志 `.runtime/logs/android-alias-linker-build.log`；该轮 CLI 最终失败发生在符号链接暂存步骤，不能把它写成整条 CLI 成功。

### 不要求额外系统权限的打包

本机不允许普通进程创建符号链接。已核对上游顺序为原生编译成功后再暂存 `.so`；`scripts/android-build.ps1` 只在日志同时包含成功编译标记、本应用库的符号链接失败和明确的系统权限原因时，转为项目内复制并核对 SHA-256。其他编译或 CLI 错误直接失败。没有修改系统开发者模式或符号链接权限。

复制路径核对 ELF 的动态依赖，只允许已知 Android 系统库；出现未知依赖时停止，避免漏打包。随后执行所选 Debug 变体的 Gradle 打包，只排除同一原生库的重复构建/暂存任务；原生库已经由前一步真实编译，所有非原生打包任务正常执行，没有跳过行为测试或验收门禁。

本机 JBR 默认临时路径使 Java NIO Unix-domain pipe 失败。独立 `Selector.open()` 用例在默认环境失败，指定项目 `.runtime/pipe` 后通过。Gradle 普通 `-D` 参数未在 daemon 启动前生效，因此使用进程级 `JAVA_TOOL_OPTIONS` 把该属性传给 JVM 启动阶段，结束后恢复。没有改网络、防火墙或全局 Java 设置。

首轮已从 N: 别名执行完整 `scripts/android-build.ps1` 成功，日志 `.runtime/logs/android-reproducible-build.log`、`android-native-x86_64.log`、`android-package-x86_64.log`。当时要求手动 ASCII 别名；后续已完成 [自动准备/回收入口](V00_ANDROID_BUILD_ALIAS_VALIDATION.md)，仍拒绝占用未知盘符或修改项目位置。

## 产物与实际运行

当前工程 APK：`apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk`，SHA-256 `3cc89e573b48ec886d418c4decdf3050f0237adfaf5cddbbc5463088bc95110a`。这是含未剥离符号的 Debug/增量打包产物，不是正式安装包，也未优化分发体积。

包内 `lib/x86_64/libnanfeng_zhitou_app.so` 与本轮原生文件的 SHA-256 一致：`40a990d7ebc511f4030057ebc1ae4d5ebc21f63f26fcf83f51410713d79af5ac`。ELF64、x86_64，3 个 LOAD 段均为 0x4000 对齐；动态依赖仅 android、dl、log、m、c。APK 签名校验通过，清单核对 minSdk 24、targetSdk 36、allowBackup=false，包名 `com.nanzhufeng.zhitou.poc.debug`。

运行环境为本项目新建的 `NanfengZhitou_V00_API35`，配置/数据只在 `.runtime/avd`。启动独立 ADB 服务端口 5047，并用 `--one-device emulator-5588` 限制 USB 连接；全部设备命令固定 `-P 5047 -s emulator-5588`。安装前核对 qemu=1 与 AVD 名称，没有连接/安装到用户手机，也未使用任何 connected*AndroidTest。

应用冷启动成功，从真实界面点击“运行验证”，观察到以下结果：

| 检查 | Android 实际结果 |
|---|---|
| 精确 IPC 数值保存/重开 | 回读 `9007199254740993.12345678`，通过 |
| 缺失与错误密钥 | 两类打开尝试均拒绝，通过 |
| 磁盘明文标记/SQLite 头 | 检查通过；不替代完整安全审计 |
| 迁移与独立密钥备份恢复 | 恢复数值一致，通过 |
| 数据库原地密钥轮换 | 新密钥可打开，旧密钥被拒绝，通过 |

运行加密引擎返回 `4.14.0 community`。本次使用应用缓存目录下的随机临时子目录；完成后核对 `cache/foundation-probes` 剩余项为 0。截图证据保留在被忽略的 `.runtime/evidence/android-first-open.png`、`android-probe-result.png`、`android-probe-result-bottom.png`，没有额外对外导出图片。

模拟器页面大小实测 4096 字节；ELF 对齐检查不能替代 16 KB 页面设备运行。本次“重开”在同一进程中关闭/重新打开数据库，不能写成关闭应用后重启恢复。Android 界面中 Windows 持久化/通知按钮保持禁用，工程窗口不构成移动端最终 UI 验收。

本轮结束后已停止本专用模拟器和 ADB 5047，保留项目内 AVD 数据；确认相关工具进程不再使用 N:、映射实际指向本项目后移除 N:。未删除原始资料、APK、构建缓存或其他模拟器。

相同缓存目录适配在 Windows 通过 Clippy 与构建，当前 Windows EXE SHA-256 为 `911b8fac42c4029f7041ae7e3eaa14fe7a66fd0b6d5c39a3bd7e5afcbdb950be`。此新 EXE 尚未重新做真实窗口验收；既有 19 项存储/Decimal 测试证据不因本次 Android 运行而扩大。

## 2026-09-02 后续共用 Schema 升级

当前 APK 已推进到代码 08d0949、Schema 4；专用 AVD 完成从旧 OCR 包保数据安装、读取既有 OCR/精确金额、退出进程后再次恢复。当前产物指纹与范围以 [共用 Schema 升级记录](V00_ANDROID_SCHEMA_UPGRADE_VALIDATION.md) 为准，上文首轮指纹保持历史范围。

## 未关闭门禁

后续增量已完成 Keystore 包装密钥、关闭 App 后恢复、协调轮换和信封损坏/缺失拒绝；最新 APK 指纹及证据见 [Android 平台密钥验证](V00_ANDROID_KEYSTORE_VALIDATION.md)。上文保留首轮构建/同进程检查的历史范围与指纹。

1. aarch64 原生构建、包内 ABI/依赖/16 KB 对齐/签名/清单已通过 [arm64 核验](V00_ANDROID_ARM64_VALIDATION.md)；独立 arm64 设备运行和完整发行依赖审计仍待完成。
2. 恢复码/跨设备恢复、硬件级密钥能力及 Keystore/文件每个中断点的完整故障矩阵。
3. 系统选图/虚拟相机、离线 OCR、取消/识别失败、确认后加密保存和重开已在后续 [OCR 增量](V00_ANDROID_OCR_VALIDATION.md) 验证；真实摄影硬件/完整故障矩阵与正式导入仍待做。
4. 16 KB 页设备兼容性、正式签名/发布与真实授权设备验收；不能以 x86_64 Debug 构建替代。
5. 构建别名的自动准备/回收已在后续 [5 项合同及真实离线构建](V00_ANDROID_BUILD_ALIAS_VALIDATION.md) 验证；强制终止、外部软件并发改盘符不在自动恢复保证内，已有映射仍拒绝复用。

没有降低任何原定产品或安全要求。Windows 已有 19 项存储/Decimal 测试仍只证明原 Windows 增量，不能用来补勾 Android 验收。
