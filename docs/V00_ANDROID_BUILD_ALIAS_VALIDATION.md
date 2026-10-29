# V00 Android 构建盘符生命周期验证

日期：2026-09-02。对应 MC-09/12，代码起点 86844f0。中文物理路径现在可直接启动 Android 构建；本次完成临时盘符的自动准备、Unicode 所有权检查和退出回收。未改变业务功能，未启动或连接设备/AVD。

## 入口与所有权

`scripts/android-build.ps1` 在项目路径含非 ASCII 字符时，通过 `android-build-alias.psm1` 创建临时别名，再用子 PowerShell 从别名进入原构建流程。默认 N:；占用时明确拒绝，不尝试覆盖、复用或自行选择其他盘符。可用 `-AliasDrive` 明确指定另一空闲 D–Z 盘符。已有手动 ASCII 入口仍可执行，脚本不会替调用者回收其已有映射。

映射前使用命名 mutex 协调同一会话的本项目构建入口，并用 Unicode QueryDosDevice 与逻辑盘检查拒绝已有盘符；创建后核对实际目标。退出时仅处理本轮创建的映射，再核对目标未变及没有本项目构建/设备工具继续使用它。归属变化、查询失败或仍有工具占用时保留映射并报错，不结束无关进程。

本入口不运行设备枚举、安装或 connected*AndroidTest。源码、依赖和编译产物继续使用原项目目录与唯一 target。它不是系统盘符服务：外部软件不受本入口 mutex 协调，进程被强制终止/断电也可能绕过 finally；后续启动遇到已有映射仍拒绝复用，应先核对实际归属。

## 已执行验证

原行为已复现：从项目物理中文路径运行 `-BuildTarget aarch64 -Offline`，旧入口以 ASCII 别名要求退出 1，尚未进入编译。证据 `.runtime/logs/android-auto-alias-before.log`。

新公开别名辅助入口在 `.runtime` 下随机合成目录执行 5 项真实 Windows 盘符合同，无网络或 Android 设备参与：

| 合同 | 结果 |
|---|---|
| 成功 | 经别名写入固定标记，物理中文目录读取一致；回收映射 |
| 回调异常 | 保留原合成异常；回收映射 |
| 子构建失败 | 真实子 PowerShell 退出 7，错误保留；回收映射 |
| 盘符已占用 | 未进入新构建，原映射仍可写入其原目录；仅外层所有者回收 |
| 运行中归属变化 | 报告失败且保留替代映射；实验自身在独立核对后回收自己创建的替代映射 |

脚本 `scripts/test-android-build-alias.ps1` 输出 `.runtime/evidence/android-auto-alias-contract.json`，实际 Count=5、Passed=true。临时样本目录保留少量合成标记，未删除未知文件。

随后从物理中文项目根运行完整真实命令：

```powershell
pwsh -NoProfile -File scripts/android-build.ps1 -BuildTarget aarch64 -Offline
```

入口自动创建 N: → 原生成功 → 已识别的符号链接暂存失败转复制/哈希核对 → Gradle 成功 → 回收 N:，最终退出 0。原生缓存构建耗时 2.74 秒；Gradle 8 秒，62 项任务中 2 项执行、60 项缓存；离线标记存在。它使用已有依赖缓存，不重新构建另一个 target。

另在专用测试进程设置非敏感 `JAVA_TOOL_OPTIONS` 合成值，触发现有“已有环境选项不能静默覆盖”的实际构建预检。公开入口退出 1，输出原失败，回收盘符，父进程值保持不变；测试结束恢复本次进程环境。该项是实际入口的预检失败路径，不声称注入了 C/Rust 编译器故障。

## 产物与证据范围

重打包后重新执行完整只读 APK 审计，所有检查通过。arm64 APK SHA-256 仍为 `7f452aedeee854ec7d23f68d360f9735e70dd9c470c840b4cc99855504377ba9`，本应用 SO 仍为 `63489df0e74c3bdb6aba3b726b57eca385b62f6b8320a3b7f0f4938e6860aefd`；ABI/依赖/16 KB 对齐/签名/清单范围与 [arm64 报告](V00_ANDROID_ARM64_VALIDATION.md) 一致。

日志为 `.runtime/logs/android-auto-alias-build.log`、`android-auto-alias-build-failure.log`；核验为 `.runtime/evidence/android-auto-alias-build-failure.json`、`android-auto-alias-package-audit.json`。此前首次 arm64 原生/Gradle 日志已复制为 `arm64-static-android-native-aarch64.log` 与 `arm64-static-android-package-aarch64.log` 保留。

本轮未运行 34 项业务 Rust 测试，既有业务证据保持原范围；此次新增的是构建工具合同、真实构建和静态包体证据。arm64/16 KB 页实际运行、正式签名/发行、通知和其他 V00 门禁继续待办。全局 context_gate 仍因缺少 codex_thread_token_audit.py 失败，不记作已通过。
