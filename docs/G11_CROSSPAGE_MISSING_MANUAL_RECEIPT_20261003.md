# G11 原扫描跨页缺失字段手工闭环收据

唯一串行后继已创建并实核：`01a0febb-4f59-7343-b42b-b7d1512b1e50`（local，同真实checkout，已保存项目仍为父软件开发，命令必须显式进入子项目）。派发前实时读取原主线dispatchArguments，显式model/thinking；创建后真实目标门禁exit0、targetVerified=true。wait确认active/inProgress/error=null，后继开始模型门禁及单图零OCR核验。前任已早于派发停止全部产品操作，仅文档交接。最后阶段上下文60.37%，不扩张新业务；未来设置启动/阶段/接续重核，不固定默认模型。

2026-10-03；唯一编码者 `01a0fea6-ab7f-7fa1-9650-8345d43cf220`；真实 local checkout `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`；原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 仅只读协调。本阶段产品源码、测试、构建、GUI 已停止，仅文档交接。启动、阶段、收尾模型门禁 exit0、targetVerified=true，当时双方 `gpt-6.1-sol/high`；未来设置实时重核。无子代理、并行 coder 或 worktree。

MC-05/06/09/12/13；领域所有者 `nanfeng_core::archive_trade_table`；冻结边界决策见 [ADR](ADR_G11_CROSSPAGE_MISSING_MANUAL_20261003.md)。显式跨页成交范围允许缺失字段在范围实际覆盖的冻结渲染真页选择手工区域；页序不得越过两侧已经定位的字段，也包括已经声明的手工字段。非跨行声明及空页仍执行原同页限制。第一个缺失 reference 不可从页1挪至其已定位 symbol 后面的页2；quantity 位于页1 side 与页2 price 之间，允许本人选择页1或2，不表示算法识别了缺失字形位置。当前真实样本的 quantity 选区位于页1。

前台复用原低频缺失声明、原PDF页选择和区域拖选，无新增常驻入口；功能审阅同步去留、入口、理由和能力边界。切换真页、修改范围、区域、值或理由撤销旧核对；当前页实际尺寸与迟到旧图加载仍有门禁。逐字段核对仅保存来源，正式金融确认继续统一入口。无 Schema、自然键、精确金额/毫秒、冻结 OCR 或生产时钟变化。

## 同一失败原件

保留 `.runtime/g11-crosspage-contiguous.pdf`，58161B，SHA `07e5169225de1a210d5fa58f5dbc40b1a7351c404934ec0dd03f5a3a9751bf92`；独立字面金标 `g11-crosspage-contiguous-gold.json`，原创建脚本 `g11-crosspage-create.py` 不动。未换字体、未生成文字层替代扫描、未补造 OCR 文本。本轮实际普通 worker 读取原件，四页均 `ocr_text`，冻结页渲染1800×700。全部四页渲染联系表已核对7个真实手工框覆盖原可见字形：`g11-raster-manual-render-contact.png`，仅内部QA。

实际 OCR：页1仅 AAPL/XNAS/USD/buy；页2价格错字、税额错字、两个时间错字、描述；页3 AAPL/XNAS/USD/sell/2；页4税额错字、两个时间错字、描述、总额错字。第一笔缺 reference/quantity/fee/gross，第二笔缺 reference/price/fee，共7字段。26个核对值与独立金标精确；19个已识别字段保留原 raw、UTF-8 和真实 OCR 框，错字另留本人修正及理由。7个缺失字段保持 raw空、byte_start/end双null、OCR regions空；手工证据独立保存原件SHA、真页、原图框、本人值及理由。

## 验收分层

| 层 | 结果 | `.runtime/`证据 |
|---|---|---|
| 公开业务红灯 | 原样本公开 preview 被旧整成交同页门禁拒绝，非指纹造红 | `g11-raster-manual-red3-native.log` |
| 核心相邻合同 | 9/9，零ignored | `g11-raster-manual-core.log` |
| 最终新普通worker Native | 1/1，零ignored，14.13s；实际原扫描26金标字段、7缺失审计、越范围/页序/坐标/哈希/理由/撤授权拒绝、来源重试与恢复、有限金融消费 | `g11-raster-manual-final-native.log`、`-final-native-binding.json` |
| 最终Native快照绑定DOM | 2/2，零skip，5716.6925ms；原缺失声明与原文选择、真页区域/本人值和理由、切页/范围/理由撤26项核对、迟到旧图、篡改手工页回复拒、精确来源回读、FileFlow来源与金融回执展示 | `g11-raster-manual-final-dom.log` |
| 相邻Native | omitted/partial/empty各1/1，零ignored；冻结旧crosspage preview/fingerprint/Confirmation精确兼容、非连续页头、原部分缺失PDF、三种空PDF | `g11-raster-manual-adjacent-{omitted,partial,empty}-native.log` |
| 相邻DOM | 11/11，零skip，13302.0225ms；原8项字段映射与三种空PDF | `g11-raster-manual-adjacent-dom.log` |
| TypeScript/普通Release | exit0；Release 2m05s | `g11-raster-manual-types.log`、`-release.log` |
| 真实guest普通窗口 | 标题/句柄/响应、11nav/settings、960×760、隐藏helper、进程退出及监听0 | `g11-raster-manual-guest-{smoke.log,page.json,window.json}` |
| 正式数据保护 | 25 path/bytes/SHA、四正式根330metadata零差 | `g11-raster-manual-protection-before.json`、`-final-protection.json` |
| 工作流审计 | 两次hard_errors=[] | `g11-raster-manual-workflow-audit.json`、`-workflow-final.json` |

`g11-raster-manual-red-native.log` 为测试夹具导入/序列化编译错误；`red2-native.log` 为夹具误写 `ocr` 而实际 `ocr_text` 的断言失败。它们不是业务红灯，全部保留；真正公开业务红灯为 red3。原 `g11-crosspage-red2-native.log`、旧原件/金标/收据/WIP 全保留。首green使用旧普通worker及早期raw_preview，最终快照和绑定另命名final，不覆盖它。最终 `g11-raster-manual-final-snapshot.json` 含原件与页图，禁止整读。

## 来源与金融证据边界

认证 Native 仅使用既有隔离 `setup()` Profile/Keys。来源确认与重试不入账；保存后原件、完整派生来源回执及审计通过全新空 `Arc<Keys>` 独立备份恢复、重开，精确比较。金融消费另建隔离USD账户和独立AAPL/XNAS/USD映射：预览仍零交易，明确统一金融确认及重试后2笔交易、现金1004.8；独立空Keys恢复和重开后账户快照精确、原件与来源收据精确、金融回执存在。本轮是有限账户/来源/回执消费，不冒旧partial阶段的六消费、原子失败回滚或真实机构金融验收。

真实 Runtime 时钟仍使第二笔未来成交 Invalid；测试另经既有认证上下文 `manual_financial_request/execute_context` 使用 `NOW=1791158400000`（2026-10-05 UTC）确认独立金标。不改系统时钟、原件、生产门禁，也不宣称系统当前时钟接受未来成交。最终 `.runtime/` snapshot保留wall_ms与controlled_handler_ms。前台测试为受控HappyDOM，不冒本人已登录WebView/Canvas/DPI。

新普通EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，60486144B，SHA `BC6304F0B15FF7AA64F99FB550365D527C13E2115C2DB5F747244E3F2F7B200B`；资源 `E969273D419B0B84FDBFFB0AC1B30F777C91F815A5AC3F0E706C30F471F89F23`。`.runtime/windows-release-build.json` 与最终Native前后实际hash绑定。15既有lib warnings、Cargo产物碰撞及OpenSSL PDB链接警告保留。不是正式发布或安装升级证明。

真实guest使用既有独立 `.runtime/g11-orientation-guest-01a0fca0/data`；未登录、激活、FoundationProbe或正式业务读取。标题“南枫智投 · 普通候选”、handle39271464、Responding=true、pid147664/helper140432、helperWindow0；guest和helper已停止、listenersAfter0。

阶段尾真实Git toplevel已核，`--untracked-files=all` all1014/tracked205/deleted0（新收据新增前），全部WIP保留。固定D缓存，构建前C/D可用约66.0/413.1GiB，jobs1/stack8388608/testthreads1、taskArgs数组/LASTEXITCODE/finally、Node每进程2048单组保持。正式数据、凭据、设备、生产根、schema5禁降级删表、四探针/清910凭据/明文fallback/provider外发/connectedAndroidTest/全局记忆修改全部边界保持。

## 下一串行阶段

G11/G01–G24未全完。本轮原扫描跨页missing/manual有限闭环完成；下一继续单图零OCR归档与手工定位（先核 `research.rs:58/valid_image_ocr`，非空文本规则不得为绿灯放宽），随后单字段自身跨页、本人机构模板持久化、持仓基金、舍入口径/OCR导入校准及G24。缺真实Endpoint/金融来源仅阻来源验收，不跳客户端；不重复无源码变化已绿阶段。启动/阶段/接续必须用自身真实环境ID重核原主线当前model/thinking，不依赖默认值。
