# V00 Android 共用 Schema 3+4 升级验证

日期：2026-09-02。代码基线 `08d0949`，对应 MC-09/12、ADR-011/013。本次完成独立 AVD 上既有 Schema 2 工程样本到共用 Schema 4 的保数据更新与关闭 App 后恢复；没有调用 ECB/券商/模型服务，没有正式账本或主设备验收。

## 构建与身份

- 复用原项目唯一 target/工具缓存、NDK 29/API 36/JBR 21，通过 N: 别名运行 scripts/android-build.ps1 -BuildTarget x86_64；Cargo 设置离线。原生编译完成后遇到既知符号链接权限错误，脚本按既有哈希校验复制路径完成打包；没有更改系统权限或跳过编译。
- APK 路径仍为 apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk，SHA-256：`293ef21e6888823779d6b8b6e137f8343c3e97f181702e54964d86bf08774bf7`。
- 包内 x86_64 原生库与 target 中构建库哈希相同：`69a8da8bad9ecff427a5ba5f3b0b9d743d07b582d24a72ea6715c98448da171a`。
- apksigner 校验通过，工程 Debug 证书 SHA-256 为 `0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3`。这不是正式签名或分发包；含调试符号的 APK 约 317 MB，不能作为发布体积或性能验收。
- 运行前确认 5047/5588/5589 未占用，独立 ADB 以 --one-device emulator-5588 限定设备。AVD 返回 qemu=1 和 NanfengZhitou_V00_API35；全部命令固定 -P 5047 -s emulator-5588。没有 connected*AndroidTest、主设备或宿主摄像头操作。

## 实际升级与恢复

| 步骤 | 证据与结果 |
|---|---|
| 升级前 | 已安装 APK 哈希等于既有 OCR 版本 58fb10464e780ce3cf8c74396238cfd24744a034b1cbb3b4939ab7320ec515d1；记录 2 个数据库和 4 个发布/初始化记录的哈希 |
| 保数据安装 | adb install -r 成功；安装后 APK 哈希等于新包，原 6 个资料库文件哈希仍一致，未清数据 |
| 新版本读取 OCR | 点击“读取确认样本”，读取路径先执行完整工程 catalog 1–4，再回显已保存 OCR；来源原图哈希、人工修正和确认时间均保持原值 |
| 保留内容 | 原图 SHA-256 为 6f290ba7248ff9cdc970a8d0cbd76809e0c18a4a48db84de925eac54267b8f81；修正版为 Verified: quantity 100 price 12.50 USD value 1250.00 USD；确认时间仍为 9/2/2026, 11:08:42 AM（AVD 显示口径） |
| 精确金额 | 点击“读取样本”，数据代次仍为 2，数值仍为 9007199254740993.12345678；没有保存新样本或轮换密钥 |
| 迁移影响 | 仅活跃数据库哈希改变，旧代数据库与 4 个发布/初始化记录不变；新增表来自迁移 3/4，原迁移 SQL 未改 |
| 关闭后恢复 | force-stop 后确认旧进程 2896 消失；新进程 3163 冷启动，重新读取 OCR，原图哈希/修正版/确认时间相同；6 个文件与升级后哈希全部一致，没有再次迁移改写 |
| 平台边界 | Android 没有公开 FX 工程入口；Windows 通知按钮保持禁用。升级并不证明 Android 网络客户端、Windows 文件选择或正式业务可用 |

Schema 4 的实证链是：已核对 APK/原生指纹 → 实际 read_ocr_probe 返回 → 该版本 open_fixture 必须成功应用完整 catalog 后才能返回。另有 Windows 临时 SQLCipher 的实际 catalog 3→4 保真合同，覆盖金额、OCR、文件原字节/确认时间和旧程序拒绝降级。本次没有导出密钥或用外部 SQLite 工具直接查询 AVD 的迁移表；不把不同验证方式混称为同一证据。

## 可定位证据

本地忽略目录 `.runtime/evidence/`：android-schema4-build-before.json、android-schema4-build-result.json、android-schema4-vault-before.json、android-schema4-vault-after-upgrade.json、android-schema4-read-ocr.xml、android-schema4-ocr-details.xml/png、android-schema4-decimal.xml/png、android-schema4-restart.json、android-schema4-reopened-ocr.xml、android-schema4-recovery-result.json。

日志为 `.runtime/logs/android-schema4-build.log`、android-native-x86_64.log、android-package-x86_64.log；前一轮同名日志在执行前复制到 schema4-previous-*，未丢弃历史依据。当前 Windows 34 项测试/Clippy/构建证据见 [FX 记录](V00_MARKET_DATA_FEASIBILITY.md)，本次 Android 运行是额外的实际升级证据，没有重新宣称全套 OCR 摄像准确性通过。

## 结束状态与限制

App、专用模拟器与 ADB 5047 已停止，5047/5588/5589 无监听，未改变 AVD 网络配置。确认无本项目工具进程后，通过 Unicode QueryDosDevice 验证 N: 仍精确指向本项目并移除；普通 subst 输出中的中文编码不可靠，不用其乱码做路径判断。AVD、Schema 4 第 2 代加密资料库、旧代和平台包装密钥保留，不能自动清空或交给旧 Schema 程序降级打开。

Windows 既有工程库仍为 Schema 3，ECB 新客户端真实 GUI 抓取仍因自动审批拒绝而未执行；本次升级不绕过该门禁。V00 整体未通过，aarch64/16 KB 页/正式签名与设备、完整备份恢复、金融数据覆盖及其他原定门禁继续保留。
