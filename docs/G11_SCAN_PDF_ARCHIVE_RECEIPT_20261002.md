# G11 扫描PDF研究档案客户端限定收据

2026-10-02；MC-06/07/09/12/13、Bible10 §6–8。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac，本轮01a0fc7d-828e-71e1-b407-11de2485f756；启动/阶段实时门禁双方actual gpt-6.1-sol/high、targetVerified=true，不因此宣称历史回合切换。唯一local checkout，起始919/tracked205 WIP全保、无子代理。

**独立扫描版本的冻结、本人核对、Native精确候选保存、SQLCipher重开及手工Evidence回链已完成本轮限定客户端合同；G11完整OCR和G01–G24仍未完成。** 方案归[扫描档案ADR](ADR_G11_SCAN_PDF_ARCHIVE_20261002.md)，隔离引擎/Job/坐标PoC证据继续归前轮收据，不重复冒充本轮新增。

## 实现与负责边界

- 新`windows-pdf-scan-archive-v1`冻结原PDF SHA、实际页号/CropBox千分点/Rotate、文字层/真正空页/扫描文字/成功零行、原文及合并正文UTF-8页位置。扫描页保存渲染PNG及摘要/实际尺寸、处理选项/实际尺寸、有文字时逐词处理→渲染→原PDF三套框；处理逆映射后再做PDF逆映射，不把处理像素直接套到原PDF。
- 顶层唯一job/candidate_id绑定全部子页，默认未核对。沿已有owner/key/lease/scope/非恢复readonly，锁前授权→锁外隔离处理→锁后复核。Read核当前精确令牌；首次Save只允许顶层reviewed变true，其余Native完整快照和原件摘要须相等，还须明确保存授权。
- 可选字段为空不序列化，旧JSON与指纹保持；没有SQLCipher schema迁移。历史扫描只校验冻结内容，不执行当前PDFjs/渲染/OCR，不能用旧软件降级读取新字段。旧text-layer-v1默认入口及重提取合同保持。
- 原报告低频表单显式选择扫描方式，默认文字层、核对未勾选；选项/范围变化清前端候选和授权，generation拒迟到。显示全部真实页号与原文，仅本人选中一页解码图像，关闭/换页释放URL/onload；渲染与处理叠框和原PDF数值框可核对。原PDF内嵌仅展开时挂载。真实Canvas像素和登录扫描GUI仍未验。
- 设置功能审阅独立列出去留、入口和理由，不增常驻按钮。手工Evidence绑定原件SHA/扫描版本/实际相交非空页与UTF-8原文；不自动Evidence、Thesis、金融写入或发布。完全空白正文可保留原件，不能伪造可引用文字。

## 分层证据

1. `.runtime/g11-scan-archive-domain-first.log`：新冻结完整性2/2、受影响旧归档8/8，旧独立指纹通过；这些为核心合成模型证据，不是PDF真实渲染。首次命令的PowerShell传参错误在执行测试前退出，已改用Cargo参数数组。
2. `.runtime/g11-scan-archive-native-new-release-final.log`：2/2、0 ignored，编译18.74s、运行7.68s。普通新EXE实际worker执行混合6页四Rotate/真空页/文字层，以及extra4页含1601×451奇数非零CropBox、q2/d2处理800×225、100×80点白底页处理100×80且成功零行。Native精确快照核对保存/原件与框篡改/未授权拒绝、SQLCipher关闭重开原件与人工Evidence完整相等，错页/跨owner拒绝；4种迟到和旧令牌拒绝。late分支重用前轮明确绑定新mixed的final.bin，未再启动引擎。冻结快照在`.runtime/g11-scan-archive-native-snapshots.json`，mixed239B/extra26B不代表准确性或恒定OCR字节。
3. `.runtime/g11-scan-archive-ui-final-complete.log`：新前端4项+受影响旧方向1项，共5/5、0skip、6851.9933ms。覆盖冻结历史读取、实际PDF第6页手工Evidence引用、三框/原件伪造拒绝、显式模式/未核对/准备权限、选项与scope迟到清理、单页才创建FakeImage、设置条目待决定。FakeImage不触发onload，不能冒称真实Canvas采样或浏览器像素已验。TS最终exit0，日志`g11-scan-archive-ts-final.log`。
4. 普通Release `.runtime/g11-scan-archive-ordinary-release.log` exit0，Rust1m59s；schema2收据：EXE `78B8C822325AA8913ADB2516A30FD3D3AF6E066C882A66181952CBB4FCD165FC`、59168256B，resources `C9FF61C6F376540334BB73CC043B3072644E776EC7191C4F522FD06B01C3CDDE`。构建源码仍53fa319892676a462533cde44be0b2b1c0b68fde/dirty。15测试warning、既有Cargo/OpenSSL/PDB及stage Node警告保留。
5. 普通访客GUI `g11-scan-archive-guest-window.json/page.json/smoke.log`：本轮新建自有guest3，无登录/激活/probe。第三次initialFiles0取得准确标题/非零HWND/响应及11导航，但错误要求访客显示owner功能审阅而失败。最终是同一自有guest3重开、initialFiles90，不是全新零文件启动；PID145624、HWND38865504、助手128572/helperWindow0，960×760、设置可见、ownerFeatureReview=false，正常回收GUI/助手、listeners0。首轮父目录不存在导致候选启动拒绝；第二轮在临时空标题HWND出现即断言；修正夹具的父目录和等待完整标题/响应条件，三份失败日志/JSON均保留，不改产品来绕权限。此证据不包含登录扫描GUI/截图/视觉DPI/安装发布。
6. `g11-scan-archive-protection-check.json`：25项逐path/bytes/SHA零差异；正式四存储目录330项逐path/bytes/UTCticks零差异，仅metadata。初次取样只identity-client得23项，随后包括WebView等得836项，均为范围错误；继承330实际逐项一直零差异，正确范围已恢复并保留错误取样，不能称正式数据发生变化。最终ordinaryProcesses0、无Cargo/worker/GUI遗留。

## 保留与下一步

G01/G03系统新Key P0、旧A禁复开/G15首次GUI未证、正式资料/真实凭据/设备保护继续。未真实provider外发、未写OSKey、未登录/激活、未安装发布、未connectedAndroidTest；真实来源缺失只阻断来源验收。

下一唯一主要沿完整Bible10继续自动方向检测与本人核对冻结，然后裁切/透视/增强、表格/机构字段及金额逻辑、G24总矩阵；不得把手动旋转或本版扫描档案当完整OCR，也不得停止在薄PoC。固定D缓存、单编码链和实时模型双字段派发门禁继续。

本轮context73.03% HANDOFF后已停止产品源码/测试/构建，唯一串行后继01a0fca0-2a6b-78d0-b369-28087fccbb14按实时dispatchArguments两字段显式local创建；真实ID门禁targetVerified=true、双方actual sol/high，wait确认active/inProgress并开始自动方向核对。前任仅文档回核、没有子代理或重复编码链。五入口新段真正byte0，旧字节后缀PASS，快照`.runtime/g11-scan-archive-entry-doc-before`；workflow前/后/最终hard_errors=[]。当前932/tracked205 WIP全保。
