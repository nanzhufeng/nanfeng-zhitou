# Mac 接续证据补充（2026-10-29）

这份补充针对初次源码上传遗漏运行证据的问题。它只补开发资料和隔离测试入口，不修改业务源码。先读本文件，再读 `docs/MAC_CONTINUE.md`。旧 PROJECT_STATUS 中按时间累积的条目是历史，不代表现装版本。

## 版本裁决（历史证据，不是此刻手机检测）

| 层级 | 已证实状态 | 证据 |
|---|---|---|
| 最新正式候选 | `180c9bc2c4bd97b691c0dc368f4f9f362cf57e077da507d9707cd2697c80d8a2`，未安装 | candidate-package.json |
| 最后有收据的手机安装 | `5a0dcf89bdda6caf8ad3756db66746f274104e93f54735dd8d4d6f92801e6294`，2026-10-29 14:38 北京时间 | last-installation.json |
| 正式证书 | `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25` | 两份收据一致 |
| 后续真机交付 | 必须重新检测现场已装包及正式证书，不能用历史收据代替 fresh prepare | 不卸载、不清数据、不 Debug、不绕过本人验证 |

收据删除设备序列号、数据目录身份和进程信息；文件保留原 SHA256 以便回到 Windows 核对。构建/安装收据不等于设备现状，也不证明真实数据导入完成。正式 APK 上次上传失败，仍在 Windows；Mac 接续开发不依赖 APK。

## 当前未完成主线

1. 在 Mac 建立共享源码、依赖和下面的合成浏览器验证基线；Mac 原生登录、加密存储、资产导入等接线未验证，前端启动不代表原生功能可用。在 Mac 继续构建 Android 与交付 macOS 原生版分开推进。
2. 首开/返回内容保留与及时系统验证：专项结果见日志，但真实手机的取消、超时、短返回、断网恢复、内外屏尚待验收。历史截图断连的真实网络错误没有完整日志，不能称根因全数查明。
3. 新盈透 account_summary 和东方财富清仓/转出资料仍需通过真实 UI 导入并回读；原九笔持仓已导入，不重复旧导入。三平台总额、现金/今日盈亏/下方持仓横向字段仍要核对真实显示。

私人资料、密钥、DPAPI、真实账本、真实设备截图不包含在补充中。不能用合成夹具冒充用户数据。Windows DPAPI 不能直接在 Mac 解密。

## 验证范围和已知失败

- 日志均为历史结果摘录，带原文件哈希和原始行号，省略编译警告，不代表本轮重跑。
- 本地优先 Google 身份专项 16 项通过；扩大 `mobile_identity::contract` 时 `activity_cash_uses_original_confirm_receipt_cancel_and_readonly_comparison` 栈溢出，且出现 VirtualLock 1453 警告。不可扩大内存或用专项通过掩盖失败。
- 旧 `IdentityFinanceFailure.interaction.mjs` 仍有失败，详见对应摘录；需要在 Mac 最小复现，不能声称全集绿灯。
- `unified-feedback.json` 中早期 time 是记录创建时间；其 currentPackageVerifiedAt 是后续候选核对时间；最终包/安装以本页上表与独立收据为准。

## 合成浏览器基线

补充包应解压覆盖到已有项目根目录（只添加本补充的新文件，不覆盖业务源码）。先完成 `bash scripts/mac-dev.sh setup`。安装测试依赖到固定 `.runtime/mac-qa`，不修改项目锁文件：

```sh
npm install --prefix .runtime/mac-qa --no-package-lock playwright@1.62.1
node .runtime/mac-qa/node_modules/playwright/cli.js install chromium
node --max-old-space-size=2048 scripts/mac-qa.mjs
```

版本与 Windows 已使用的 Playwright 相同。入口依次运行基金恢复、共同总资产、皮肤滚轮、身份首开四个已有测试；保持原断言，只在临时脚本中替换依赖/浏览器路径，执行后删除临时脚本。每个 Node 子进程 2GB 上限，单脚本 120 秒超时；失败即停。现有不同夹具不覆盖。其他旧套件路径未整体迁移。

`tests/fixtures/mac-handoff/display-fixture.json` 是 `U_SYN_M3` / `SYNM3` 合成资料，不含真实账户；入口会在缺失时恢复旧测试所需的 `.runtime/ibkr-read/display-fixture.json`。测试截图仅生成到本机 `.runtime`，不属于手机验收。

Mac 原机运行尚待接续方执行；本补充不会把 Windows 验证改称 Mac 验证。

本轮跨平台入口已在 Windows 使用显式依赖/Chrome 路径跑通四项，见 portable-baseline-windows.txt；Mac 原机未运行。SUPPLEMENT_SHA256.json 对应下载补充包，旧根目录 SOURCE_MANIFEST.json 仅描述初次源码 ZIP，不描述后续提交。
