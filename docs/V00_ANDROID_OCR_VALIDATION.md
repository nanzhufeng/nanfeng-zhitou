# V00 Android 文件、相机与 OCR 验证

日期：2026-09-02。对应 MC-05/09/12、POC-006、ADR-010。完成的是隔离工程闭环，尚非正式导入/金融字段解析或账本功能。

## 实现与职责

CapturePlugin 负责系统 ACTION_OPEN_DOCUMENT 和外部相机回调、私有临时文件、输入限额、方向/缩放与 ML Kit。Rust 原生适配器读取受限快照并验证原图 SHA-256，立即删除明文快照；原图只留原生临时内存，不进入前端。core/ocr 拥有原始识别证据和显式审阅合同，前端展示来源、原图哈希、原始/识别尺寸、EXIF 方向、原文、逐行坐标和引擎分数。未知分数不能编造；引擎分数不代表金融正确率。

用户进入新输入会替换当前临时候选；确认必须针对当前 ID，修正文与原 OCR 文本分别保留。独立确认命令才将原图 BLOB、证据/修正版 JSON 和确认时间写入现有 ManagedVault/SQLCipher 工程样本。重复确认同一 ID/同一内容返回既有记录；同 ID 不同修正文拒绝覆盖。读取时重新核验存储原图哈希。没有正式账本写入接口。

工程 Schema 连续追加第 2 版 ocr_review_probe，原第 1 版名称/SQL 原字节不变；没有新建第二套数据库。回滚源代码不删除第 2 版表或文件，旧版本迁移入口会按既有规则拒绝较新 Schema，不能拿旧数据库覆盖现有资料库。加密原件归档、金额/逻辑校验、批次去重、可恢复待审任务仍在 V03 完成。

输入限额为 10 MiB、4800 万原始像素、400 万识别像素；PNG/JPEG/WebP，最多 1000 行、50000 个 Java 文本字符，并在 Rust 以 UTF-8 字节继续限额。保持原图哈希；识别坐标属于方向校正后的缩小图。尚未实现透视矫正或机构表格模板。

## 实际验证

环境沿用独立 API 35 x86_64 AVD NanfengZhitou_V00_API35、ADB 5047 / emulator-5588。相机配置 hw.camera.back=emulated、front=none，没有使用宿主摄像头或手机；未运行 connected*AndroidTest。以下 UI 选择、修正与确认由 Codex 操作合成工程样本，不是用户真实财务操作。

| 项目 | 实际证据 |
|---|---|
| 系统选图与取消 | 从系统 Downloads/NanfengV00 选择所授予图片；返回取消明确反馈，没有生成样本 |
| 离线识别 | 安装/启动前关闭独立 AVD 网络；dumpsys connectivity 显示 Active default network: none；bundled 模型成功识别中文、证券样例代码及数量/金额 |
| 原文与分数 | 1280×1000 合成 PNG 的来源 SHA 正确；可查看原文、行坐标及引擎分数。例如来源行存在字形误识别并得到约 0.571 的分数，不能当作无需复核的结果 |
| 确认前不写样本 | 正常候选生成后，两代数据库与 4 份 head/初始化记录的 SHA 与选图前完全相同；cache/ocr-capture 已无明文快照 |
| 修正与确认 | 在文本框输入固定修正版 Verified: quantity 100 price 12.50 USD value 1250.00 USD，勾选核对并确认，UI 显示已保存；原识别版本另存 |
| 跨进程读取 | 确认后结束应用，旧 PID 4779 消失，新 PID 5672；重新打开“读取确认样本”恢复相同修正版、原图哈希与确认时间 |
| 空白/损坏图 | 分别显示未识别到文字、图片损坏/不支持；数据库/head 哈希不变，临时快照清空 |
| 相机取消 | 外部虚拟相机正常启动；取消返回后 camera 暂存清空，未保存 |
| 相机接受照片 | 相机确认后产生 75271 字节、1392×1856 的合成 JPEG，正常进入解码/OCR；虚拟测试画面无文字，UI 显示未识别到文字，临时图清空 |
| 处理时退出 | 初次 QA 等待 1 秒即结束进程，留下当时仍在处理的临时图片；后续启动按适配器规则清理。随后改为等待实际处理结束后验证空白/损坏结果，未以旧截图冒充完成 |
| 磁盘检查 | 已存数据库不包含 PNG 文件头或修正文本的明文标记；非完整安全审计 |

合成 PNG 为 70371 字节，SHA-256 6f290ba7248ff9cdc970a8d0cbd76809e0c18a4a48db84de925eac54267b8f81。原文件保留在 .runtime/fixtures/ocr，未使用/上传真实报表、照片或账户数据。

core 新增 3 项行为合同：修正不覆盖原文/来源/未知置信度，旧候选和空修正拒绝，无效识别证据拒绝。开发时先确认缺少模块的红灯，再实现并通过。Windows 共 22 项测试通过；Windows 全工作区/全部目标和 Android 应用 Clippy -D warnings 通过；Rustfmt、TS/前端构建、Android APK 与 Windows Debug 构建通过。Android 真正的来源、离线、确认和恢复证据来自上表 UI 路径，不能只由 Windows 单测替代。

## 依赖、权限与二进制

ML Kit Chinese bundled 16.0.1 的 POM 许可声明为 ML Kit Terms of Service，AAR SHA-256 cb81f8036a6410e036cff88350ee8548e5258ff6f9e2ffbc7455defa7f672dbe。官方 [接入文档](https://developers.google.com/ml-kit/vision/text-recognition/v2/android) 与 [条款/隐私](https://developers.google.com/ml-kit/terms) 区分本机输入/输出处理与 SDK 性能/使用指标；工程界面已说明这一区别。未把 SDK/模型当作 Apache 开源代码，未逆向其二进制。

[Android 运行清单](ANDROID_DEPENDENCY_INVENTORY.json) 固定本次解析的 90 个外部 AAR/JAR 的版本、字节和 SHA，项目自身与 tauri-android 另列。可用 scripts/android-dependency-inventory.init.gradle 的 writeNanfengRuntimeInventory 重建；使用外部组件 artifact view 避免把 Android 项目内部多种构建产物误认成一件依赖。此清单不等于完整分发许可/漏洞审计，发行前仍需逐项关闭。

APK 实际权限仅 INTERNET、ACCESS_NETWORK_STATE 和应用自身 signature 级 DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION；没有 CAMERA、READ_MEDIA_IMAGES 或外部全盘读写权限。图片来自系统所选 URI；相机授权给外部相机的 FileProvider 临时输出，结束后撤销。权限拒绝分支已有明确错误映射，本轮未人为构造系统撤销所选 URI 的现场。

- APK：apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk；314557466 字节；SHA-256 58fb10464e780ce3cf8c74396238cfd24744a034b1cbb3b4939ab7320ec515d1；apksigner verify 通过。
- 原生应用库：156596896 字节；SHA-256 081ff0f33020843dc37fd7672f721ce8bee8245f347c820a743aa0e2323c7553，与 APK 内应用库一致。APK 另含 libmlkit_google_ocr_pipeline.so。
- Windows EXE：target/debug/nanfeng-zhitou.exe；SHA-256 23d691459b90212fa9e989c05be1abbf2bce8014eb305a70c0292b1a26328c9f；本轮只验证构建/合同，未做该 EXE 的真实窗口验收。该平台未启用 OCR 入口。

私有本地证据均在 .runtime：android-ocr-* 截图/联系表及 JSON（预览不写入、进程切换、输入失败、相机格式、二进制指纹），日志为 android-ocr-build.log、android-ocr-clippy.log、ocr-windows-{regression,clippy,build}.log、android-ocr-runtime-dependencies.log、android-ocr-inventory.log。工程截图只用于验收，没有对外发布。

## 当前边界

本轮证明图片选择→本地 OCR→审阅→确认后加密存储→重开恢复，以及虚拟相机输入可行。真实摄像硬件、复杂拍照透视/低光准确性、供应商所有权/地域设备兼容、输出/像素/超时边界的完整故障矩阵、正式用户待审任务恢复与账本解析未完成。Android arm64/16 KB 页面及正式签名发布也未验。

V00 尚需 Windows 文件用户路径/通知展示与其安装身份、市场数据源覆盖等余项；不能因此提前宣布 V00 或完整产品完成。53 份原始 Bible 本轮再次哈希核对全部不变。

收口时已恢复本 AVD 原网络状态，关闭本应用、专用模拟器及 ADB 5047；验证自有工具进程与监听均结束后移除本项目 N: 映射。加密样本、AVD 与唯一构建缓存保留。全局 context_gate 仍因缺失 codex_thread_token_audit.py 失败；未修改全局工具，不把该门禁称为通过。
