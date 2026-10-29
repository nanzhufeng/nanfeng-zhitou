# V00 Android arm64 构建与包体核验

日期：2026-09-02。对应 MC-09/12、D-03 与 POC-006。以代码基线 ba38e9f 构建，另加入本次构建脚本的离线选项；业务代码未改。arm64 Debug 构建和包体静态检查通过，尚无 arm64 或 16 KB 页面设备运行证据，V00 整体未通过。

## 构建范围与结果

沿用唯一项目 target、项目 NDK 29.0.14206865/API 36/Build Tools 35，以及现有 JBR 21、Rust 1.97。仅在确认空闲后创建 N: 指向当前项目，不搬迁源码或复制完整构建树。本次命令为 `pwsh -NoProfile -File N:/scripts/android-build.ps1 -BuildTarget aarch64 -Offline`。

新增 `-Offline` 为 Cargo 设置进程级离线解析，并在项目 Gradle home 中以独占创建的随机 init 文件启用 Gradle 离线解析；退出时校验该文件哈希后仅删除自己创建的文件，再恢复环境。它控制依赖解析，不是操作系统级网络隔离。此次依赖全部由现有缓存满足，未启动/连接 Android 设备，也未运行 connected*AndroidTest。

- Rust aarch64-linux-android 原生构建完成，耗时 7 分 24 秒。
- Tauri 随后发生已识别的符号链接权限失败；脚本在确认原生成功及该特定错误后，检查依赖并复制/核对本应用库。没有修改系统权限或跳过编译失败。
- Gradle `assembleArm64Debug` 成功，62 项任务中 38 项执行、24 项沿用缓存，耗时 21 秒；包装日志出现 `NANFENG_GRADLE_OFFLINE=true`。
- 构建入口最终退出 0。Gradle 9 兼容性弃用告警仍存在，本次不将其写成已解决。

## 当前产物

| 对象 | 值 |
|---|---|
| APK | apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/arm64/debug/app-arm64-debug.apk |
| 大小 | 180252421 字节；含未剥离符号的 Debug 工程包 |
| APK SHA-256 | 7f452aedeee854ec7d23f68d360f9735e70dd9c470c840b4cc99855504377ba9 |
| 本应用原生库 SHA-256 | 63489df0e74c3bdb6aba3b726b57eca385b62f6b8320a3b7f0f4938e6860aefd |
| OCR 原生库 SHA-256 | fa41d509a661e8aa8b3e3ac1a28541f8823f308414fcad733fe26d61feea2646 |
| Debug 签名证书 SHA-256 | 0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3 |

以上指纹仅对应本次 arm64 工程产物，不替代既有 x86_64 AVD 的运行证据或正式签名发行。

## 只读静态核验

新增 `scripts/verify-android-package.py`，使用固定本地 LLVM、zipalign、apksigner 和 aapt2。逐个 ZIP 原生成员通过标准输入送入 LLVM，同步计算 SHA-256，不另建解压原生库目录。输出路径必须不存在，避免覆盖此前证据。

| 核验项 | 结果 |
|---|---|
| 原生成员 | 恰有两份 arm64-v8a 库：应用库和 ML Kit OCR；无其他 ABI 或重复成员 |
| ELF | 两库均 ELF64 / AArch64，各 3 个 LOAD 段 |
| ELF 16 KB 对齐 | 所有 LOAD 的 p_align 为 0x4000，文件偏移与虚拟地址按 16384 同余 |
| ZIP 对齐 | `zipalign -c -P 16 4` 退出 0；两库均未压缩 |
| 动态依赖 | 两库全部 DT_NEEDED 名称可在 API 24 NDK 系统库目录解析，无缺失依赖名称 |
| 本应用库一致性 | APK 内库与 target/aarch64-linux-android/debug/libnanfeng_zhitou_app.so 哈希一致 |
| 签名 | apksigner 校验通过，单一证书与既有工程 Debug 证书一致 |
| Manifest | com.nanzhufeng.zhitou.poc.debug；minSdk 24；targetSdk 36；仅 arm64-v8a；allowBackup=false；debuggable=true；extractNativeLibs=false |

首次两次核验仅因审计器识别旧 `sdkVersion` 字段及行尾格式而失败。直接核对本机 aapt2 原文为 `minSdkVersion:'24'` 加 CRLF 后，脚本改为逐行识别；APK 字节未改，第三次全部通过。失败报告仍保留，不将它们解释成 App 清单变更。

DT_NEEDED 名称检查不证明每个动态符号在全部 Android 版本可用；16 KB ELF/ZIP 对齐也不证明设备页大小下的运行、SDK 内部行为或完整兼容性。

## 保留与未验证范围

- Windows 当前 EXE SHA-256 仍为 34ef13b082a37dc6ce9a66d75bc1b067d8dee49601c9f3edb2d9ce87750d11a6。
- x86_64 APK SHA-256 仍为 293ef21e6888823779d6b8b6e137f8343c3e97f181702e54964d86bf08774bf7。
- IMPORT_MANIFEST 中 53 个原始 Bible 文件全部原哈希。本次没有读取/导入真实账户 CSV、执行 FX 请求或升级任何设备资料库。
- 本地 SDK 目录核对仅找到 API 35 x86_64 系统镜像，项目专用 AVD 亦为 x86_64；没有已准备的 arm64 隔离运行环境。未探查或连接用户实体设备。
- 结束时本项目 cargo/rustc/clang/make/java/aapt2/ADB/emulator 相关进程为 0，隔离端口 5047/5588/5589 无监听，临时离线 init 已清理；Unicode API 核对 N: 仍指向本项目后移除映射。
- 全局 context_gate 执行失败，原因仍为缺少 codex_thread_token_audit.py；没有修改全局工具，不能将上下文门禁记为通过。

后续仍需 arm64 与 16 KB 页隔离设备运行、正式签名/发行依赖审计及真实授权设备验收。V00 其他待办继续按总控与当前交接推进。

## 本地证据与复核入口

日志位于被忽略的 `.runtime/logs/android-arm64-build.log`；首次原生/Gradle 日志在后续入口验证前保存为 `arm64-static-android-native-aarch64.log`、`arm64-static-android-package-aarch64.log`。静态原始报告为 `.runtime/evidence/android-arm64-package-audit.json`、`android-arm64-package-audit-v2.json`，最终通过报告为 `android-arm64-package-audit-v3.json`；保留产物基线为 `android-arm64-preserved-artifacts.json`。后续同一业务库的自动入口重打包记录见 [盘符生命周期验证](V00_ANDROID_BUILD_ALIAS_VALIDATION.md)。

```powershell
python -X utf8 scripts/verify-android-package.py --apk apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/arm64/debug/app-arm64-debug.apk --abi arm64-v8a --expected-certificate 0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3 --output .runtime/evidence/android-arm64-package-recheck.json
```

上述复核仅检查当前包体，不启动应用；输出文件已存在时须另取名字。
