# G11 显式方向、缩小与原图坐标：限定收据

2026-10-02；MC-06/07/09/12/13、Bible10 §7。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`，本轮 `01a0fc3e-27fa-7241-8dce-4f12c00bf1c7`。启动及阶段只读模型门禁均双方actual `gpt-6.1-sol/high`、targetVerified=true；不证明历史采样切换。唯一实际checkout、无子代理；起始all914/tracked205 WIP全部保留，无reset/clean/缓存复制。

**已实现显式人工直角方向和最近邻缩小的研究客户端限定闭环；G11、完整OCR与G01–G24尚未完成。** 本人登录后普通OCR GUI、自动方向检测、裁切/透视/增强、扫描PDF及金融字段确认仍缺。缺真实来源只阻断来源验收，不阻断客户端实现。

负责边界见 [ADR](ADR_G11_IMAGE_TRANSFORM_BOUNDARY_20261002.md)。既有PNG/JPEG v1保持；新增独立 `windows-media-ocr-png-transform-v2` / `windows-media-ocr-jpeg-transform-v2`。默认原图仍走v1；在既有文件入口选择顺时针0/90/180/270°和原尺寸或缩小一半，显式方向不等自动检测。无新增常驻按钮、依赖、系统组件或数据库；不依赖AI开关/Key/联网。

## 冻结与人工核对

原件SHA和尺寸保留；processed_width/height为旋转尺寸除以1或2向下取整、至少1。实际BGRA8按旋转坐标最近邻采样，仅处理派生图。每词冻结处理半开框与原图半开框；边界按实际宽高比例向外floor/ceil，再逆旋转，框边界不使用像素中心的减1。系统解码帧数/原尺寸、输入SoftwareBitmap与处理SoftwareBitmap尺寸复核；非法方向/缩小/处理尺寸/逆映射/版本均拒绝。

UI原图覆盖原坐标词框，同行展示冻结原文片段、UTF-8位置和两套框。本人核对默认未勾选，识别/核对不自动保存；语言、方向、尺寸变更清候选与保存授权，scope变化复位选项/generation拒迟到。本人核对不证明OCR完整/准确或资料真实。发现错误须取消/另录手工文本，不能改原文套旧框。

授权继续原owner/key/lease/scope/非恢复只读→唯一job→锁外OCR→返回同授权/job核验。首次Save精确匹配Native整个快照与原件，仅reviewed可变化；处理框伪造与未核对/无保存授权拒绝。历史只核已知冻结版本、原件/文字摘要及几何，绝不重跑引擎。手工Evidence可引用原件OCR行及提取版本，不自动金融事实、Thesis或发布。旧JSON省略processing及原件/Evidence独立指纹保持。

## 定向证据

| 层 | 收据 | 范围 |
|---|---|---|
| 领域行为红灯 | `.runtime/g11-transform-domain-red.log` 0/1 | 旧客户端拒processing字段，非编译/环境失败 |
| 前端行为红灯 | `.runtime/g11-transform-ui-red.log` 0/1 | 旧文件入口未传本人处理选项 |
| 领域 | `.runtime/g11-transform-domain-first.log` 新2/2、旧8/8 | 8组独立方向/奇数尺寸黄金框、篡改拒绝与旧PNG/JPEG/原件/Evidence指纹 |
| Native首次 | `.runtime/g11-transform-native-first.log` 5/5、0ignored、6.92s/compile1m47s | 9份方向PNG/JPEG及奇数尺寸实际本地中文OCR→本人精确快照保存→SQLCipher重开；旧v1与4迟到/旧nonce回归 |
| Native最终 | `.runtime/g11-transform-native-final.log` 6/6、0ignored、6.70s/compile17.27s | 上述9份原件各2行14词55bytes；新增真实BGRA Buffer→SoftwareBitmap→变换→Buffer的独立非对称色彩黄金：3×2四方向原尺寸、5×3四方向缩小；逐字节与尺寸核对 |
| 前端 | `.runtime/g11-transform-ui-final.log` 7/7、0skip、5735.523ms | 选项/语言变更清候选与授权、scope迟到、默认v1与未核对、原图覆盖框；新/旧冻结重开、Evidence回链、8组黄金框及全部9份Native快照独立客户端读取 |
| TypeScript | `.runtime/g11-transform-typescript-first.log` exit0 | 普通构建另再次编译前端 |

合成夹具由 `.runtime/g11-create-transform-fixtures.ps1` 从既有纯合成研究图绘制全新bitmap生成，独立预旋转4方向PNG/JPEG及1601×451来源的奇数尺寸PNG；没有真实金融资料或用户元数据修改。`.runtime/g11-transform-native-snapshots.json` 保留9份实际引擎输出、两套框与fixture路径。Native定向含显式ignore的fixture项，均通过Cargo数组 `--include-ignored --test-threads=1 --nocapture` 实际执行，非跳过。临时合成fixture环境、jobs1/stack8388608/testthreads1全部finally恢复；每个Node堆2048、单组串行。

系统缓冲区接口依据 [Microsoft SoftwareBitmap.CreateCopyFromBuffer](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.imaging.softwarebitmap.createcopyfrombuffer)。版本是项目输出合同，不冒称Windows模型版本。系统未知超时仍封锁本进程OCR、需重启；未强制制造实际超时，没有独立进程内存硬限。actual other-owner OCR迟到仍未验。

## 普通构建、运行与剩余

普通 `scripts/app.ps1 -Mode release` exit0/Rust1m59s；`.runtime/g11-transform-ordinary-release.log`。构建前C76.29GiB/D430.73GiB、目标运行0，固定D盘cache；临时jobs1/stack8388608/testthreads1/Node2048全部finally恢复。schema2 `.runtime/windows-release-build.json`：EXE `FDCD22E191AE92FD04FC9808D9AF79D77DA20F23F47641DD5357EFF0E792FB51`、58672640bytes；resources `C2AC02B7500A7E9B02EF37BE97C7DA76A7B61C1A1CCAAA7305C551539C83AE39`。实际源码commit `53fa319892676a462533cde44be0b2b1c0b68fde`/dirty，不是干净发布。PDB/OpenSSL、既有Cargo输出文件名warnings保留，测试15warnings保留。

`.runtime/g11-transform-guest-smoke.log` exit0；全新 `.runtime/g11-transform-guest-01a0fc3e/data` 由Native建立（只预建父目录），准确标题“南枫智投 · 普通候选”、PID147232/HWND170531670/Responding true；自有助手133020/WindowHandle0。窗口绑定上述新EXE/resources指纹，正常关闭后own进程退出、listeners5963/14590=0。page.json：viewport960×760，11名称与顺序一致，研究私人资料锁定/无原件或OCR核对入口→设置认证入口，console/exception0/probe全false；只有DOM与原生窗口烟测，无截图、命中/布局/DPI或登录OCR GUI验收。沿用项目已有WebView CDP QA驱动，未新开浏览器/编辑器或安装依赖；驱动在本聊天visualization目录。

无登录/激活/业务保存/配置/系统Key写入/provider请求；私人/金融保护25文件逐path/bytes/SHA一致、正式330文件仅size/mtime一致，明细见 `g11-transform-guest-{protected,formal}-{before,after}.json`，不扩大为正式全哈希或生产验收。旧JPEG `6BA82CF4` 与旧PNG指纹仅历史，不能作为本轮构建证明。

普通本人登录OCR GUI、视觉/多DPI、真实来源、OS/安装/生产身份/多端/长期/V10未放行。G01/G03 Windows8新系统Key P0、旧A禁复开、A/B/正式库/真实凭据设备保护，以及G15首次GUI无before逐文件明细/比较false的未证边界完整保留；后续25文件SHA一致不追溯首次。

下一唯一主要为扫描PDF：原件SHA、冻结提取版本、实际页号/页面尺寸、原PDF页坐标及原文片段、本人核对、Native精确候选保存与加密重开。不得把文字层页号或处理像素冒作PDF坐标。随后完整Bible10自动方向检测、裁切/透视/增强、表格字段/机构模板及金额逻辑校验仍须落实，金融正式确认归G08/G09。继续G24总矩阵其他能力，不因本限定增量停止总G01–G24。

阶段完成后本线程停止产品源码、测试与构建，仅交接回核，按阶段切换规则唯一串行接续。五动态入口真正byte0指向本收据，旧字节后缀全保，快照 `.runtime/g11-transform-entry-doc-before`；workflow before hard_errors=[]，after另核。创建前实时原主线双字段/返回真实ID targetVerified/wait门禁，不硬编码未来设置。

唯一串行后继 `01a0fc57-2a0f-7be0-b974-d0d466c661d6` 已local显式主线实时 `gpt-6.1-sol/high` 创建；返回真实ID再门禁targetVerified=true，wait确认active/inProgress并已开始扫描PDF冻结页坐标核对。前任本线程仅交接回核，无重复编码链。当前all919/tracked205 WIP全保；workflow before/after hard_errors=[]，阶段context60.17%WARN。五入口旧字节后缀仍PASS，无全局规则或记忆修改。
