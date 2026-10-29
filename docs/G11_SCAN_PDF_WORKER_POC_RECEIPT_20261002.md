# G11 扫描PDF隔离引擎与坐标PoC限定收据

2026-10-02；MC-06/07/09/12/13、Bible10 §6–8。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac，本轮01a0fc57-2a0f-7be0-b974-d0d466c661d6。启动/阶段实时模型门禁双方actual gpt-6.1-sol/high、targetVerified=true；历史回合不因此称切换。唯一checkout、无子代理，起始919/tracked205 WIP全保。当前产品源码/测试/构建已停止，按单链接续。

**扫描计划、真实Windows渲染/OCR隔离及PDF坐标算法已验证；扫描客户端冻结/保存/重开/界面尚未完成，G11/G01–G24仍未完成。** 负责边界见ADR_G11_SCAN_PDF_WORKER_20261002.md。缺真实来源只阻断来源验收。

PDFjs新增scan-plan-v1、旧text-layer-v1不变。保实际页号、view/CropBox原点、Rotate、UserUnit=1；文字层优先。PDF左下原点千分点、系统DIP（独立样例4/3点）、渲染及处理像素分开。核心inverse_pdf_bounds使用实际渲染尺寸向外取整，不是采样中心或减1；将来须先接图像processing逆映射再写三套框。

同普通EXE专用worker在GUI/身份初始化前返回，必须回读匹配Job后解析。实际Job私有提交256MiB、单进程、CPU5s、kill-on-close，父端墙钟15s终止并确认回收；三根协议管道、环境SystemRoot与NODE_DISABLE_COLORS。原件1MiB、头32764B、2048边长/400万像素、累计PNG512KiB、结果1MiB+16384B限制。NSW1有界JSON元数据+原PNG二进制帧，拒截断/尾随/伪长度。execute先隔离安全检查再渲染，父端核SHA/精确计划/尺寸/语言/处理与未核对结果。零OCR行成功为ocr_complete_empty，错误仍整份拒绝；旧单图仍拒空结果。该协议还不是扫描OriginalReport存档。

## 可定位证据

- 首红及诊断：.runtime/g11-scan-native-first.log、g11-scan-native-diagnostic.log。六页均完成后exit2，非超时；JSON PNG数组1756080B超限。二进制修复501056B，不扩大OUTPUT、不丢页。
- 最终g11-scan-native-final-security.log：5/5零ignored，compile16.11s、run2.48s。混合6页四方向中文OCR各2行，15/14/14/15词、56/55/55/56B；准确性仍未知、默认未核对。worker峰104902656B。extra4页execute实际1601×451、非零/小数CropBox/Rotate90、白底绘制页完成零行、真空页与文字层页，保真实页号。
- 活动JS、附件、展开炸弹扫描计划实际拒绝且stdout空，峰47788032/47878144/268414976B，均非超时且≤256MiB。强制超时仅zero-wait+invalid synthetic input、Job回收/无部分输出；不是实际OCR中取消或跑到15s证明。
- geometry原生独立四CW四色、非零MediaBox/CropBox、DIP/实际尺寸和距边5%裁剪断言已实跑。g11-scan-domain-final.log：旧归档8/8、图像方向2/2、新PDF坐标2/2（四方向原PDF点/奇数外包/未知尺寸）。
- 旧Native图像2/2、实际旧文字层1/1；旧前端最终2/2零skip2059.7202ms。前端首1/2为夹具把SHA完成次序当文件次序，改按明确文档3失败，保首log，不改生产调度。
- g11-scan-mixed-first.pdf恢复183424B/D2DEEBBF...并与first.bin精确SHA匹配；新mixed229436B、extra229425B独立保留，final.bin绑定新mixed。生成/恢复脚本及几何final.json位于.runtime。

普通Release最后exit0/Rust2m02s；schema2 windows-release-build.json：EXE4FC8D3D2BD3C922639C1D14F0E3B5D50E5FA559A6EE14FF2FC8AB46D74A94278/58841600B，resources18F8CEECA1F755464406FC161952E1DFA4F728D62D021A81D61E9CE63C9C5FEB；实际commit53fa319892676a462533cde44be0b2b1c0b68fde/dirty。同版EXE仅验worker分支，本轮无普通GUI标题/登录OCR/截图/DPI/安装/发布证据。首次stage第二rename EPERM已保失败log、恢复旧目录后成功，非长期修复；15测试及既有Cargo/OpenSSL/PDB warnings保留。

保护25文件path/bytes/SHA零差异，正式330文件path/bytes/UTC ticks零差异，仅metadata。最初混用ISO字符串与ticks产生660格式差异，修正单位后零差异，不称真实数据变化。未写OSKey、登录/激活、真实provider/正式金融数据/设备；无Cargo/ownGUI/子进程遗留。G01/G03新Key P0、旧A禁复开/G15首GUI未证、schema5旧软件降级禁令继续。

下一唯一主要：独立扫描冻结版本、原PDF SHA/页码/原页几何/三套词框和逆映射/原文、默认未核对、同owner/lease唯一候选精确Native首次保存与SQLCipher重开、历史只读冻结及原报告低频UI/功能审阅/Evidence回链。之后继续自动方向、裁切/透视/增强/表格机构字段/金额逻辑及G24总矩阵，不把此PoC当完整OCR或总目标完成。

**唯一串行后继已门禁并实际启动**：01a0fc7d-828e-71e1-b407-11de2485f756，local同checkout，派发实时主线gpt-6.1-sol/high双字段，真实目标targetVerified=true，wait确认active/inProgress并已开始扫描PDF客户端冻结/保存重开。前任01a0fc57已停止产品源码/测试/构建，仅接续回核；主线只读，无并发coder。下段worker收据与安全边界继续有效。

