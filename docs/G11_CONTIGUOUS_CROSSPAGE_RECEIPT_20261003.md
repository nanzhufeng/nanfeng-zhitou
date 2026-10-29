唯一串行后继已创建并实核：01a0fe91-1bc3-7bc2-b68f-7896315d2e95，local同真实checkout；派发前实时读原主线dispatchArguments显式传model/thinking，创建后真实ID门禁exit0且targetVerified=true，wait确认active/inProgress/errornull并开始模型/项目/非连续字段核验。前任01a0fe79-f4f5-7e91-98d1-c30d8021a333因context61.48%预警已收当前最小阶段，停止产品源码/测试/构建/GUI，仅文档交接；没有并行编码者。后继启动/阶段/接续重核，不固定未来模型。权威docs/G11_CONTIGUOUS_CROSSPAGE_RECEIPT_20261003.md；继续G01–G24，先非连续字段明确范围和遗漏原文审计，再机构本人模板/持仓基金/舍入/OCR校准；扫描失败保留，不以文字层成功替代。全部安全边界与WIP继续保留。以下原全部字节保留。

# G11 连续成交范围跨真实 PDF 页收据

2026-10-03；唯一编码者 `01a0fe79-f4f5-7e91-98d1-c30d8021a333`，真实 local checkout；原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动、实现和收尾实际设置门禁 exit0、targetVerified=true；未来设置实时重核，不固定。MC-05/06/09/12/13，领域仍 `nanfeng_core::archive_trade_table`；决策见 `ADR_G11_CONTIGUOUS_CROSSPAGE_FIELDS_20261003.md`。

本轮先完成 partial PDF 来源与金融独立密钥验收缺口，详见 `G11_PDF_MANUAL_INDEPENDENT_FINANCIAL_RECEIPT_20261003.md`。该金融阶段绑定当时普通 worker 9871BC05/资源 DA73A640，真实时钟对未来第二笔仍 Invalid，受控 handler 时间另列；不冒本阶段新 Release 的金融实测。

## 实现与实际边界

真实四页文字层 PDF 两笔成交、26 字段来自独立字面金标，经实际 PDF 引擎、认证 Native 读取及授权保存。既有 `row_ranges` 可跨页，每字段完整属于一个冻结真页，UTF-8 raw 和页位置保留，文字层没有伪造 OCR 框；页1/2属于第一笔、页3/4属于第二笔。完整覆盖选定连续范围，间隙只能是原空白。直接 preview 负例拒单字段跨页拼接与漏字，不依赖旧指纹或确认权限拒绝来制造覆盖。来源确认仅保存来源，未金融入账；原件/来源回执经独立新空 Keys 备份恢复和重开精确一致。

核心只将整笔同页门禁替换为逐字段同真页门禁。原单页 JSON/指纹、冻结提取、原文、页图、Schema、自然键和金融金额/精确毫秒门禁保持。空扫描页与缺失手工区域仍受既有同页限制。前台已有字段选择、真页来源、全字段核对与范围变更撤核对有效，功能审阅说明同步，无常驻新入口。

失败均保留：初次验收代码编译错误为夹具错误，不是业务红灯；四页 raster 夹具实际 OCR 页1漏孤立 R1 和2，不能到业务断言；转真实文字层 PDF 后 red3明确命中旧同页业务限制。DOM首轮对页号文案空格判断错误，修正断言并保留红灯日志，不改变产品语义。扫描版跨页、字段自身跨页、带标题非连续范围、跨页缺失字段手工定位、本人机构模板持久化仍未完成。文字层成功不替代扫描场景或真实机构准确率。

## 本轮证据

| 层 | 结果 | `.runtime/`证据 |
|---|---|---|
| 业务红灯 | 真实PDF连续成交被旧同页门禁拒绝 | `g11-crosspage-red3-native.log` |
| 失败保留 | 编译夹具、raster OCR、DOM文案空格 | `g11-crosspage-red-native.log`、`-red2-native.log`、`-red-dom.log` |
| 核心邻接 | 8/8，零 ignored | `g11-crosspage-core.log` |
| 最终普通worker绑定Native | 跨页1/1 1.15s、partial PDF1/1 5.88s、空PDF1/1 4.45s，零 ignored | `g11-crosspage-final-{crosspage,partial,empty}-native.log` |
| 最终快照绑定DOM | 跨页1/1 2935.6624ms、partial2/2 7022.7193ms、空页3/3 5880.3024ms，零 skip | `g11-crosspage-final-{crosspage,partial,empty}-dom.log` |
| TS/普通Release | exit0；Release 2m07s | `g11-crosspage-types.log`、`g11-crosspage-release.log` |
| 实际guest窗口 | 标题/句柄/响应、11nav/settings通过，监听回收0 | `g11-crosspage-guest-{smoke.log,page.json,window.json}` |
| 正式数据保护 | 25 path/bytes/SHA，四正式根330 metadata零差 | `g11-pdf-independent-protection-before.json`、`g11-crosspage-final-protection.json` |
| 工作流 | hard_errors=[] | `g11-crosspage-workflow-audit.json` |

最终快照：`g11-crosspage-final-snapshot.json`、`g11-crosspage-final-partial-snapshots.json`、`g11-crosspage-final-empty-snapshots.json`。勿整读含原件/页图JSON。后两项分别含两份真实 partial PDF 和三种空页结构；继续保持真页手工区域/raw空/null/regions空，以及全新独立 Keys 恢复。DOM仅为受控 HappyDOM，不能称本人已登录 WebView Canvas/DPI。

新普通 Release：`D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，60404224B，SHA `3A9F47A89297CB0BC4EDB780A9D9F1225C85E02062285495F94F11DD958837F0`；资源 `A29E600F0F866568503C7B09A02356C420D0AF7814CAC1C9E0FBD3397F5CA39D`。`.runtime/windows-release-build.json` 与前后实指纹绑定。新生产源码已重建，未沿用旧9871BC05作本增量证。15既有lib warnings、Cargo产物碰撞及OpenSSL PDB链接警告保留，构建exit0。

实际guest root `.runtime/g11-orientation-guest-01a0fca0/data`；标题“南枫智投 · 普通候选”、handle405946082、Responding=true、pid139956/helper152452、helperWindow0、11nav/settings通过、viewport由page收据记录、listenersAfter0。未登录、未激活、未 FoundationProbe、未本人正式业务；此窗口不是已登录跨页 GUI 验收。

全 WIP 保留，收据前 all1006/tracked205/deleted0；没有子代理/并行coder/worktree。固定 D 缓存/磁盘已核，jobs1/stack8388608/testthreads1、taskArgs/LASTEXITCODE/finally、Node2048单组门禁保持。正式数据/凭据/设备/Endpoint/生产根未动，schema5无降级删表，无四探针/清910凭据/明文fallback/provider外发/connectedAndroidTest/全局记忆修改。

G11/G01–G24未全完。下一优先非连续字段的显式范围及遗漏内容审计，再本人机构模板持久化、持仓/基金、舍入口径、OCR导入校准与G24分层证据；扫描失败仍单列。缺真实 Endpoint/金融来源只阻来源验收，不跳客户端。无需无变化重复已绿阶段，生产/相关源码改变再针对性验证。
