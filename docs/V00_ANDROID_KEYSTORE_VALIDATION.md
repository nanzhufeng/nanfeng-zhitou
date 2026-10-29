# V00 Android 平台密钥与跨进程恢复验证

日期：2026-09-02。对应总控 MC-09/12、D-03；实现决策见 [ADR-009](decision-log.md)。本阶段完成平台密钥局部闭环，V00 整体仍在进行。

## 实际完成

Android 原生适配器实现 KeyRepository，复用 ManagedVault 的初始化、租约、代际发布、身份校验和轮换。每个随机 ID 对应一把 AndroidKeyStore AES-256 包装密钥；数据库密钥为 32 字节 SecureRandom，GCM 信封仅存应用 noBackupFilesDir。前端只接收代次、数值和工程目录，不接收密钥。完整格式与中断边界由 ADR-009 负责。

当前 Rust 1.97 的 File::try_lock 在 Android 最小程序中返回 Unsupported、无 OS 错误码。第一次应用保存停在 .lease 创建后，尚无密钥/数据库。现场已验证只有零字节 .lease，并原样改名为 foundation-managed-v1-failed-lease-20260902 留在独立 AVD；没有删除、重建真实数据。Android 租约改用 bionic flock；最小独立进程竞争验证及下列生产存储合同通过。Windows 继续用标准库。

## 实际运行证据

环境：专用 API 35 / x86_64 AVD NanfengZhitou_V00_API35，独立 ADB 5047、serial emulator-5588，包 com.nanzhufeng.zhitou.poc.debug；安装前核对 qemu 和 AVD 名称。APK 以保数据更新安装。未使用 connected*AndroidTest；没有接触手机、真实账户、报表或外部 API。

| 验证 | 观察结果 |
|---|---|
| 保存第 1 代 | UI 显示保存成功；平台信封与加密数据库存在 |
| 结束进程再启动读取 | PID 3252 → 3482；已确认旧进程终止；第 1 代精确回读 9007199254740993.12345678 |
| 轮换后再次结束进程、启动读取 | 第 2 代精确数值不变；保留两代数据库和两份包装信封 |
| 篡改最新信封末字节后点保存 | UI 报系统凭据存储不可用；数据库与 head 哈希不变，没有回退旧代 |
| 移走最新信封后点保存 | 同样明确拒绝；未创建替代信封，数据库与 head 哈希不变 |
| 恢复原信封 | 正常回读第 2 代；整个故障演练结束后数据库/head 哈希仍等于演练前 |
| 磁盘检查 | 两代数据库均无明文 SQLite 文件头及工程数值标记；不等于完整安全审计 |

6 项现有 managed_contract 在本 AVD 原生测试可执行文件中全部通过：重开与第二所有者拒绝、轮换恢复、读回失败保留旧代、初始化中断恢复、丢密钥/损坏 head 拒绝、丢发布记录不回退旧代。该组使用合成内存密钥仓库，证明 Android 生产存储与租约；真实 Keystore 的证据来自上表应用 UI 流程，两者不互相冒充。

测试可执行文件由 cargo test -p nanfeng-storage --target x86_64-linux-android --test managed_contract --no-run 构建，经独立 ADB 运行于 /data/local/tmp，TMPDIR 固定为专用测试目录；不是 Android 仪器测试。Android KeyStore 主线程仅捕获 Application/Class 引用，实际密码和文件操作在后台工作线程执行。

Windows 工作区 19 项测试本轮重新通过；工作区 Clippy（全部目标、foundation-probe/platform-credential-tests、-D warnings）、Rustfmt、TS/前端构建、Windows Debug 构建通过。Windows 新二进制未再做真实窗口验收。既有 Windows 样本迁移名称/SQL 未改变，未删除工程凭据。

## 当前二进制与本地证据

- APK：apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk；311738251 字节；SHA-256 d882f6a78aab67daf649cb412b9ede68ee577a5b9534e6c886d79af93a0e359a。
- 原生库：target/x86_64-linux-android/debug/libnanfeng_zhitou_app.so；153787616 字节；SHA-256 a215a5f67aeb3fa9ad30c657f845fe68a20a08b7f9e5aba49c1964e8f524e08d。APK 内库与此哈希一致；apksigner verify 通过。Debug 未裁剪体积不代表发行体积。
- 截图与联系表：.runtime/evidence/android-keystore-{reopen,rotation,fault}-contact.png；对应原图均保留。
- 结构化记录：.runtime/evidence/android-keystore-process.json、android-keystore-fault-results.json、android-keystore-build-fingerprints.json。原始加密信封只保留于被忽略的本地恢复文件，未进入 Git。
- 构建/回归日志：.runtime/logs/android-keystore-build.log、android-native-x86_64.log、android-package-x86_64.log、android-managed-contract-build.log、android-keystore-windows-{regression,clippy,build}.log。

458 个 Cargo 包及 27 个已安装前端包声明清单已刷新；jni/zeroize/libc 均为既有锁定依赖的直接使用，未新增版本或服务。完整发行许可证义务和漏洞审计仍待做。

## 仍待验证

Android 文件选择/图片/OCR；arm64 与真实硬件 KeyInfo/16 KB 页面；正式签名和发布路径；恢复码、备份导入、跨设备恢复与旧代清理产品流程。Keystore 与信封文件不是原子事务，半 slot 中断会保留现场并失败；尚未完成进程在密钥生成和信封发布每个细点中断的故障矩阵。上述结果不能当成断电、硬件保护或卸载后可恢复的证明。
