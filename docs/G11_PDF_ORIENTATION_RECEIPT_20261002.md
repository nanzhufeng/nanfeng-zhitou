# G11 扫描PDF逐页方向、本人选择与精确归档限定收据

2026-10-02；MC-06/07/09/12/13、Bible10 §7–8，研究领域负责。方案归[方向ADR](ADR_G11_PDF_ORIENTATION_20261002.md)。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac，当前串行01a0fcc7-f9ad-7fd1-a2f6-efd19764b524，启动/阶段实时sol/high、targetVerified=true。起始all939/tracked205，收尾944/tracked205；normal873是目录折叠口径，不是WIP丢失。

**扫描PDF方向v2限定客户端闭环已验证；完整Bible10、G11及G01–G24未完成。** 单图临时worker stderr已移除，C532实际Native/保护收尾归[独立收据](G11_ORIENTATION_DIAGNOSTIC_CLEANUP_RECEIPT_20261002.md)。5A为diagnostic历史产物，C532不认识新PDF worker参数。

新windows-pdf-scan-orientation-v2/worker-v2独立冻结，默认text-layer-v1、扫描archive-v1和旧指纹保持；旧扫描显式拒orientation子版，无SQLCipher迁移。保存原PDF SHA、真实页号/CropBox/Rotate、渲染PNG、逐页四试读原文/角度未知null/类型/字符统计/完整transform词框。所有扫描页四次共用同一个Job256MiB/CPU5秒/15秒墙钟、12秒soft start、三管道和确定回收；未降低64页合同/放宽限额，错误整份无部分候选。安全预检PDFjs仍为独立旧Job，不称预检+扫描总计15秒。

固定启发式只推荐，不自动选择；含字未决、四次完成零字、真正空页、真正失败分开。完整可定位trial才可本人Choose；所有含字未决页都选完再全文review，四次零字/全空档案仍可review保原件、不补字。Choose复用同owner/key/lease/scope/job精确顶层token的Native候选，不收任意客户端快照/不重跑。重选清全文review、其他页不变；重建UTF-8全文页位置，处理框→inverse_image_bounds渲染框→inverse_pdf_bounds原PDF框。子页reviewed=false；首次Save仅顶层reviewed可变，原件/完整Native快照相等且authorized。伪标reviewed但未选页在历史read也拒。

低频扫描方向表单默认手动，与单图方式独立；四原文可展开，只有选中单页才解码，未决不生成处理图。scope/选项清候选授权、generation拒迟到，同scope草稿合同保留。设置独立功能审阅、默认待决定，不增常驻按钮。手工Evidence回链真实PDF第5页，不自动生成Thesis或金融事实。

## 实际分层证据

- g11-pdf-orientation-domain-final.log：新2+旧archive8/transform2/orientation2/scan2/geometry2=18/18。独立五页UTF-8常量、两页不同方向/PDF框、部分选择拒正式Original validate_append、重选清review/其他页不变、语言/比例/角度/token/页篡改拒，全空可归档。domain-red只是缺API编译，不称行为红灯；review-red确为“未选但reviewed在非require历史read可通过”断言红灯，修为require_review||s.reviewed后mixed绿。
- 最终普通EXE 0FC978B7606B079D670F8FEC0914860BD426060B1D2FA96A011FF54EA636DFD1、59396608B，resources F80C643E8C2481C40474151E307569546C2F6FCC4FA9B188DF73EDE04DE967C6；release-final.log exit0/Rust28.99s，commit53fa3198/dirty。首次支持新worker的F1E72普通构建exit0/Rust2m04s；最终只补功能声明。实际SHA/资源实核一致。
- native-final-orientation_actual_.log：新PDF1+旧单图2=3/3、零ignored、9.59s。实际混合5页：中文clockwise90推荐Some3/[3,5,6,43]；另一已知180且PDF Rotate90推荐Some2/[5,6,43,3]；本人逆转，正文含独立中文金标。白绘制四次empty、真正空页、文字层第5页分开；部分页/未review/篡改/未授权/跨owner/旧token/非法页拒，精确Original与手工Evidence第5页保存，错误页拒，SQLCipher重开两事实精确相等、无Thesis发布。独立全空PDF两页实际试读/review/保存重开保持原页空正文；四迟到拒回填，malformed协议失败无输出后合法Job成功。快照g11-pdf-orientation-native-snapshots.json。未制造15秒超时、未证明OCR中取消或准确率。
- native-old-scan-complete.log：旧扫描2/2、零ignored、4.81s，六页/四页实际保存重开、迟到/旧token。前次native-final-scan_archive_.log是1pass/1fail，失败因漏NANFENG_SCAN_SAVED_RESULT启动夹具；补既存final.bin绑定后2/2，首红保留，产品断言未改。最终Native合计新1+旧4=5/5。
- ui-final.log：新2+旧scan4+旧orientation3=9/9、零skip、14540.3507ms；ts-final.log exit0。实际冻结历史读/全空prepare、Evidence第5页回链；未决禁review、两页选择、重选清核对、scope迟到/选项清授权、旧单页挂载回归。HappyDOM不冒Canvas像素或登录GUI。
- unprotected-worker.json：最终EXE无Job直接拒exit2。guest-smoke.log/window.json/page.json：仅重开既有自有g11-orientation guest根，initialFiles79；PID161172/HWND19151462/助手37220隐藏，准确标题/响应、960x760、11顺序、设置可见、owner审阅隐藏、foundationProbe=false，own回收/listeners0。不是全新空根、登录OCR、Canvas/截图/DPI、安装发布。
- protection-check.json：25path/bytes/SHA零差异；正式四目录完整重枚举330path/bytes/UTCticks零差异(metadata)，exeMatches/resourcesMatch=true，无本轮Cargo/worker/GUI。基线为cleanup-before，不追溯证明G15首次GUI。以上日志均在.runtime/g11-pdf-orientation-*。

## 接续

下一裁切/透视/增强先做独立版本和坐标逆映射可审阅闭环，再表格机构/金额逻辑，沿G24矩阵至G01–G24全部完成；来源缺失仅阻断来源验收。G01/G03新Key P0、旧A禁复开/B不盲激活、G15首GUI未证、schema5不直接旧软件降级/删表保持。正式数据凭据设备不动；禁子代理/reset/clean/缓存复制/四探针/清凭据/换根/明文fallback/真实provider/connectedAndroidTest/全局或记忆修改。context70.76% HANDOFF；当前产品源码/测试/构建已停止，仅动态文档和唯一串行接续核验。
