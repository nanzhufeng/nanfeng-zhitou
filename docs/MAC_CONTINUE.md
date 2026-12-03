# 南枫智投：Mac 接续入口（2026-10-29）

补充证据与版本裁决见 [Mac 证据补充](mac-evidence/README.md)。其中区分最新候选与历史安装，并提供合成测试夹具及跨平台验证入口。
> 当前执行状态见 [Android 在 Mac 上接续开发](ANDROID_MAC_CONTINUATION.md)。用户已明确仅开发 Android，允许隔离模拟器；本机是开发宿主，不开展 macOS 原生产品适配。下文的手机实装与 APK 记录是 Windows 迁移时的历史声明，尚未在本机实证复核。

这是 Windows 当前工作树的接续快照，包含已修改和新增源码，不是旧 HEAD 的源码导出。先读本文件和 `AGENTS.md`，再按需读 `docs/MASTER_CONTROL_PLAN.md`。旧 README、长交接和测试记录仅保留历史，不覆盖这里的当前状态。

## 在 Mac 打开

需要 Git、Node.js >=24.15 且 <25（身份服务及 PDF 工具的实际 engines），以及 `package.json` 指定的 pnpm 11.19.0。使用自己的 GitHub 账号登录私有仓库。

```sh
git clone https://github.com/nanzhufeng/nanfeng-zhitou.git
cd nanfeng-zhitou
bash scripts/mac-dev.sh setup
bash scripts/mac-dev.sh check
bash scripts/mac-dev.sh web
```

浏览器打开 `http://127.0.0.1:1420`。这个入口运行真实前端源码；不代表原生存储、登录或真实资产已经在 Mac 验证。下载 ZIP 时，解压后进入其中项目目录执行同样的后三条命令。

原生开发需要 Xcode Command Line Tools 和 Rust（Cargo.toml 最低 1.89，Windows 已验证版本见 docs/DEVELOPMENT.md）。复用一个固定缓存，例如在当前终端设置 `CARGO_TARGET_DIR="$HOME/Library/Caches/nanfeng-zhitou/target"`。不要从 Windows 复制 target、node_modules、Gradle 缓存或 DLL/SO。

现有主要原生实现覆盖 Windows/Android，Mac 凭据、身份/网络桥和原生打包尚未完成验证；不把 web 启动成功称为 Mac 原生交付。很多浏览器回归脚本目前含 Windows Chrome/依赖路径或引用 `.runtime` 隔离夹具，需要先改为 Mac 运行时路径/重新建立合成夹具。不要拿真实账户资料补测试夹具。Android 的 Kotlin/Gradle 原始工程已包含；不可运行 connected*AndroidTest、Debug 部署、卸载或清数据。

## 本轮已实现

- 五套偏浅色皮肤：浅金、青瓷、素瓷、晴雾、藕雾，保留原版浅色。质感采用细纸面，小起伏位于右上，下半部平整再渐隐；首页保持无图案。
- 设置入口：资产头像 → 设置 → 外观与行情 → 皮肤；滚轮居中选择、系统时钟刻度触感、本机保存。
- 顶部背景不重复绘制，控件保留完整高度；资产卡片去边框和阴影；总资产数字前的约等号已删除。
- 三平台共用总资产两行显示，和各平台账户值分开计算；持仓区域白底铺满。来源缺失不编造数值。
- 冷启动和恢复 Google 身份时，先恢复仍有效且未撤销的本地授权与加密资产，再独立后台 Check；系统认证、过期/撤销拒绝和账户隔离继续生效。
- 网络恢复包含令牌轮换先持久保存、401 单次恢复和读取失败有限重试；原历史断连的具体网络错误没有可追溯日志，不宣称历史原因全部查明。

## 实际验证与剩余交付

- 页面验证通过 320/360/413/814 宽度；皮肤滚轮 320/413/814；总资产跨平台、币种、隐藏/缺来源检查通过。
- Google 原生身份专项 16 项通过。扩大身份测试时，现金活动合同出现栈溢出，已停止该整组并记录，不能称全部原生测试通过。
- 当前正式 Android 包：`南枫智投-Android-arm64-v8a-180c9bc2c4bd.apk`。证书 SHA256：`d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`。正式签名、ARM64、非 Debug、16KB 对齐和前端/Native 资源核对通过。
- 手机最后实际安装仍是 `5a0dcf89bdda`；新候选覆盖前设备已断开，新候选尚未安装。禁止回装旧候选，不重复构建源码未变的包。
- 未完成：新盈透 account_summary 真实 UI 导入回读、东方财富清仓/转出资料真实 UI 导入回读、三个页面总资产真机核对、首开/返回保留内容、系统验证时机与取消/超时/短返回、内外屏和断网恢复实测。
- 原九笔持仓已在手机导入，不重复旧导入；下一次使用包含 account_summary 的完整新文件，并核对当前账户绑定。

## 数据与安全

上传内容不包含真实账本、账户令牌、正式签名密钥、手机截图、DPAPI 私人资料和构建缓存。历史文档中的真实券商账号/查询标识在迁移副本中移除；合成测试账号保留。

Windows 用户目录 `.nanfeng/private-data/nanfeng-zhitou` 的资料仍留在原机器；DPAPI 数据不能直接拿到 Mac 解密。需要另走本人授权的安全迁移，不把明文放 GitHub。签名材料继续使用独立的既有安全管理路径，不放进源码仓库。

## 给 Mac 上 Codex 的接续提示

在此目录继续南枫智投同一主线。先读 docs/MAC_CONTINUE.md、AGENTS.md 和 docs/MASTER_CONTROL_PLAN.md；模型按当前窗口，不修改模型、不新开聊天/子代理。保留现有全部 WIP。用户所有反馈是同一未完成任务；等待设备或答复只挂起对应项，继续独立工作。按本文件区分源码、浏览器、Native、正式包、安装和真实数据验收，不把打包当整批完成。Mac 先核对依赖/源码启动，再处理未完成的原生适配和上面的待办；不能绕过本人认证，也不能把缺失资料改为假值。Windows 的旧路径/旧终端/旧包不可直接照搬。
