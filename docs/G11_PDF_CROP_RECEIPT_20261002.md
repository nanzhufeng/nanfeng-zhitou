# G11 扫描 PDF 逐页本人裁切阶段收据

**2026-10-02 串行收尾补证完成**：执行者 `01a0fd2f-eb9f-7453-bcab-ab7eac722b8c` 启动实读原主线与自身 gpt-6.1-sol/high，targetVerified=true；起始 all959/tracked205 全保。修 Native helper：真实必需字段 `sha256` 与 `resources_sha256` 必须合法，实核 EXE 与完整资源树，缺失不跳过；`close-helper-gate.json` 对实际验证块：合法收据通过，8类缺失/畸形/错误SHA/缺文件或资源树拒绝。Evidence 文案改为读取已归档冻结正文和位置，准确性与完整性未知，不宣称重跑历史OCR；前台原合同 `close-evidence-ui.log` 1/1零skip。

`g11-pdf-crop-close-domain22.log` 完整相关领域 **22/22零ignored**（新2+之前20）。文案变更后普通 Release `close-release.log` Rust28.79秒，EXE **2175DEB199FFAB03EE7B58B034AAD657A0C80B6569BBF6E7723C1E77750AD9EB**，资源 **B0A7E574AF5A45F62C35286B477C3A3F51EE01ECDABD2B9DD9AA250E971A8F84**，收据实际指纹通过。此收尾只改前台文案与验收helper，没有改Native识别逻辑；下文867E原证据保留，2175已补实际新crop核心与真实历史快照验证，详情见本首段末尾。随后透视Native阶段普通CD91产物与兼容回归另见G11_IMAGE_RECTIFICATION_RECEIPT_20261002.md，不混用产物。

当前2175真实旧版Native：`close-native-orientation_actual_.log` **3/3**（单图方向2+PDF方向1）10.86秒；`close-native-scan_archive_.log` **2/2** 8.29秒，均零ignored。沿用独立旧夹具、旧 `g11-scan-mixed-native-final.bin`，未重建或改断言。`close-nojob.json` 新early crop flag无Job保护5秒内exit2。`close-guest-*` 仅重开既有自有g11-orientation-guest-01a0fca0/data：准确标题“南枫智投 · 普通候选”/真实handle/响应/11导航/设置/普通能力均通过；未登录/激活，helperWindow=0，own PID退出回收，serviceStopped=true/listenersAfter=0。

`close-protection.json` 25 path/bytes/SHA零差；正式四根完整330 path/bytes/UTCticks零差，仅metadata证据。`close-workflow.json` hard_errors=[]。五入口仅追加最新前缀，保留原PDF裁切快照全部旧字节后缀（`close-entry-check.json`）。阶段收尾通过，G11仍欠透视/增强/表格机构金额等完整客户端闭环；本人登录Canvas/DPI/准确率/OCR中取消/人为15秒超时/安装发布均未验，总G01–G24未完成。以下保留前任阶段原证据和历史待办，当前结果以此首段为准。

补最新产物核心绑定：因普通Release已变更，使用修正后的helper在2175重新验证新crop核心 `g11-pdf-crop-native-close.log` **1/1零ignored、5.68秒**；新快照 `g11-pdf-crop-native-close-snapshots.json` 保留867E原final快照。前台历史测试仅增加可选显式快照路径，不改断言，`close-history.log` 对实际新2175快照 **1/1零skip、3594.1634ms**，继续核七页版本、原件SHA、UTF-8真页选区和空页拒造Evidence。最新收据同时绑定新旧核心与前台历史；下文867E作为历史保留。

2026-10-02；MC-06/07/09/12/13、Bible10 §6–8；研究领域负责。方案见 [PDF裁切ADR](ADR_G11_PDF_CROP_20261002.md)。唯一串行执行者 01a0fd0c-c204-7611-8f63-0a04ff2b5532；原主线 01a08ba0-6c5c-7be1-939c-23b22d970eac，启动与阶段实时 gpt-6.1-sol/high，targetVerified=true。起始all952/tracked205，全保；未reset/clean/调用子代理/复制缓存/触及正式数据与凭据设备。

**逐页裁切客户端代码与新实际 Native 核心链通过；当前阶段尚欠最终 EXE 的旧 Native 回归、无Job早拒和获准 guest 检查。G11、Bible10及G01–G24没有完成。** 上下文70.97%触发HANDOFF后停止产品源码/测试/构建，只写收据与唯一串行接续。

低频表单先选扫描PDF裁切，再选择文件获得真实页号、完整PNG尺寸和CropBox/Rotate的可视预览；不调用OCR、不要求旧OCR先成功、不能保存。所有实际扫描页默认全图，按页数值输入半开ROI/直角方向/缩小，可视框使用现有橙色主题；文字层和真正空页不能加ROI。参数编辑保留同一原件预览但清候选/授权；选文件、模式、scope清预览，迟到不回填。独立 preview-v1 与 crop-v3 使用新的 early crop-worker-v3，旧入口拒新选项。

PDFjs预检保持独立旧Job；用户预览和识别是分次各自受限操作。每次完整所有页渲染/裁切/旋转/缩小/OCR保持一次256MiB、CPU5秒、墙钟15秒Job和同一次12秒软截止、三管道/确定回收。64页、输入1MiB、累计PNG512KiB、像素/输出限制不变。逐页请求严格覆盖全部扫描页，重复/不存在/文字层/blank/越界/歧义拒绝；父端核请求与返回每页选项精确一致。空ROI成功零字保完整处理历史，不补字。

档案冻结原PDF SHA、真实页号、CropBox/Rotate、完整渲染PNG及摘要、逐页ROI/方向/比例/实际奇数尺寸、全文UTF-8位置及处理→完整渲染→原PDF三框。新optional None不序列化；旧单图/旧扫描/方向版本保持，旧扫描明确拒crop子快照，无SQLCipher schema迁移。历史读取不重跑引擎。

## 已验证证据

- `.runtime/g11-pdf-crop-domain-final.log`：新公开validate_append奇数ROI、四个本人旋转与PDFRotate、非零CropBox独立坐标常量、8类篡改/旧版本拒；成功空ROI/preview不可review/公开Original拒preview；加旧scan2、PDF方向2、单图crop2，共8/8、零ignored。合成PNG封套不冒解码证明。domain-first仅PowerShell参数错误，second缺paragraphs反序列化失败，均未进入业务断言；third/final通过。
- `check-preview.log` Native编译通过；`ts-final.log` TypeScript通过。首次check缺导出常量修复后通过。UI第三 `g11-pdf-crop-ui-third.log` 新2+旧12=14/14、零skip、18319.3189ms：实际页图默认矩形、逐页编辑/橙色轮廓、预览不能准备Original、另一个完整合法ROI返回拒、清授权/范围迟到、旧冻结历史。新PDF合成UI夹具来自旧单图Native，单独报告。UI首次异步等待夹具/旧Image探针，第二只余DOM可见img与离屏解码混计；修真实img.src解码seam后第三保原“所选一页一次解码且关闭回收”断言通过，不冒业务红灯。
- `g11-pdf-crop-create-fixture.py` / `mixed.pdf`：独立7页60304B，非零CropBox和PDFRotate0/90/180/270，四份既有独立中文图（含ROI外OMIT/999999）、白色扫描页、真空页、文字层7。所有页实际呈现预览不依赖OCR。
- 最终 `release-final.log` 普通Release Rust29.71秒，EXE **867E2E0D41B7511963010646DFE0D60CAE40A0178394CBB2235961066DCCB770** /59508224B；resources **EB4BD2575CEAD988606B3A5B14FCDBE7DDF26719111C9BF489DB4FF111C9A46C**。first 8D54477D/resources80A4已由最终替代，普通构建经app.ps1，目标EXE无运行，固定D:/CodexBuildCache/nanfeng-zhitou-target。旧371AD不认识新PDFflag，禁用旧EXE跑该flag。
- `native-final.log` 新实际1/1零ignored、5.50秒（second1/1 5.42秒，first错误中文字金标先失败；不冒OCR故障）。新7页实际预览→逐页ROI/本人q0,3,2,1/与PDFRotate独立、d1/d2；四非空各16词60bytes、中文“本地裁切合成资料”及123/456，分别排除OMIT和999999；白色ROI73×93成功零字，真空和文字层保实际页号。六类请求拒、preview与其升级候选不能Save、旧token、未核对/未授权/五类篡改/跨owner拒；精确Save/SQLCipher重开/Native手工Evidence第1页[0,60)与错误第7页拒、四迟到拒。最终完整 `.runtime/g11-pdf-crop-native-final-snapshots.json`，second另存。实际快照候选ID/原件/处理历史冻结，未使用正式源。
- `history-second.log` 最终新Native7页真实冻结快照前台readResearchArchive/readEvidenceOriginal/prepareEvidenceDraft 1/1零skip、3879.6732ms；非空页1/2/3/4/7保真实版本/SHA/UTF-8页位置，空5/6不能造Evidence，不调用识别器。first把UTF-8 byte位置当DOM字符选区造成跨页测试失败，修夹具正确转字符索引且追加输出UTF-8断言后通过；无产品算法变更。
- `protection-final.json`：25逐path/bytes/SHA零差；正式四根完整330 path/bytes/UTCticks重枚举零差(metadata)。最终EXE与全资源指纹均实际核一致。正式根定位为LOCALAPPDATA/com.nanzhufeng.zhitou.poc下四根；最初误按repo根尝试枚举失败，正确重新枚举后330，未对正式根写入。基线本轮开始，不能追溯G15首次GUI。

## 下一阶段必须完成

本轮最终all959/tracked205，工作流audit hard_errors=[]；五入口旧字节后缀final5/5true。唯一串行后继01a0fd2f-eb9f-7453-bcab-ab7eac722b8c已创建，实时双字段显式派发后真实ID targetVerified=true，双方当前gpt-6.1-sol/high，wait确认active/inProgress且已开始核对。前任停止产品源码/测试/构建，仅交接回核；没有并发coder。下一先修Native helper误查optional executable_sha256：收据真实字段为sha256，必须字段合法且EXE/资源实hash一致；当前实hash证明来自独立protection-final。Evidence表单旧重提取文案须改成诚实冻结正文和识别准确性完整性未知。相关完整领域应补新2+旧20=22，当前8只是定向，不冒完整。

先对最终867E EXE运行旧单图方向2、PDF方向1、旧扫描2精确Native回归（既有mixed/final.bin和夹具，不重建/改断言），新flag无Job提前exit2，按既有收据只重开自有g11-orientation-guest-01a0fca0/data核准确窗口/响应/导航/设置/helperHidden/own回收。补工作流hard_errors与5入口旧字节后缀保护，最终收据更新；新crop核心和历史读不需盲重跑。未验浏览器Canvas像素/截图DPI/本人登录OCR、准确率、OCR中取消、人为15秒超时、安装或正式发布。

然后同G11推进透视/增强，再表格/机构字段/金额逻辑，沿G24矩阵至G01–G24全部完成；缺真实Endpoint/金融来源只阻断来源验收，不跳客户端代码。G01/G03系统新Key P0阻断本人登录GUI，旧A gZQYlJ禁复开、B cac4112b不盲激活、G15首次GUI未证、schema5不能旧软件降级删表。禁四探针/清910凭据/换生产根/分页/明文fallback/真实provider/connectedAndroidTest/全局或记忆修改；正式数据与设备保持。每命令明确真实checkout或apps/desktop-mobile，手工apply_patch产品源码，jobs1/stack8388608/参数数组testthreads1 finally恢复，Node每进程2048/单组并发1。
