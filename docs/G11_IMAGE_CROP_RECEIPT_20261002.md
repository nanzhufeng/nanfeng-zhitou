# G11 单图裁切、原图回链与精确归档限定收据

2026-10-02；MC-06/07/09/12/13、Bible10 §7–8；研究领域负责。方案归 [裁切 ADR](ADR_G11_IMAGE_CROP_20261002.md)。原主线 01a08ba0-6c5c-7be1-939c-23b22d970eac，本串行执行者 01a0fce8-591b-7c63-839d-8d3741652a9c，启动/阶段实时双字段 sol/high、targetVerified=true。起始 all945/tracked205，全保；收据前 all951/tracked205。无子代理、reset/clean、生产数据或真实凭据操作。

**单张 PNG/JPEG 裁切限定客户端闭环通过，完整 Bible10、G11、G01–G24 未完成。** 新 crop-v4 冻结原件/原尺寸、本人原图半开矩形、旋转/缩小、实际尺寸、UTF-8行位置与两套词框。先裁切再旋转缩小；处理框按实际奇数尺寸 floor/ceil 外包络→逆旋转→原图偏移。默认 v1、transform-v2、orientation-v3 与旧扫描版本保留；旧方向及旧扫描明确拒裁切子快照，None 不序列化新字段，无 SQLCipher 迁移。扫描逐页裁切、透视/增强、表格机构/金额逻辑仍待推进，缺来源只阻断来源验收。

新普通 EXE early crop-worker-v1 在读取输入前验证既有 Job，原件 SHA/完整矩形与选项绑定；解码/裁切/旋转/缩小/OCR 共用一个256MiB/CPU5秒/15秒Job、12秒软截止/三管道/确定回收。未放宽输入/输出、像素或时间。空裁切不补字，无可定位文字拒候选；未知角度不伪造。客户端显式矩形低频表单、原图与处理图/两套框审阅、选项/scope清授权与迟到拒绝、设置独立功能审阅已接入，无新常驻按钮。

Native 锁前授权→锁外真实 worker→锁后同 owner/key/lease/scope/job→精确 Read；本人核全文后首次 Save 只允许 reviewed 改变，原件与完整候选精确相等且 authorized。SQLCipher 重开与原件逐字段相等，历史只核冻结不调用引擎，不生成金融事实或 Thesis。本轮 Native 未新增实际 Evidence 保存；前台合成手工 Evidence 回链版本合同已验证，不能替代 Native Evidence 或真实金融来源验收。

## 分层证据（均在 .runtime/g11-crop-*）

- domain-final.log：新裁切2 + 旧archive8/transform2/orientation2/scan2/geometry2/PDF方向2 =20/20、零ignored。四方向201×101原图、[13,17,114,68]奇数ROI独立框黄金；旧版本/缺矩形/非法矩形/尺寸/词框拒，旧None序列化不变。
- native-pixels-first.log：实际 SoftwareBitmap/Buffer 的7×5彩色BGRA、[1,1,6,4]奇数裁切，四方向、d1/d2独立常量，1/1。不是浏览器Canvas像素验收。
- 最终普通Release complete.log exit0/Rust31.73秒，EXE **371AD49E10E951B547AB4453C7AA5DC4081F8AA2A8B57A6993463103A6E9C150**，59439104B；resources **DD1695D19352580887820627782C76A74D89200BA502FBC6C2BF32C9ECD593C7**。实际文件/资源SHA核一致，commit53fa3198/dirty。首732E为首次worker构建（2分10秒）；D6FC为文案同步中间构建，均由最终替代；不得用旧0FC或更早flag落GUI。
- native-complete-crop_actual_worker.log：新1/1、零ignored、4.27秒；五份实际PNG/JPEG（四已知原图方向及JPEG），本人ROI→正确逆转→700×170，各16词/60bytes、含独立中文/123/456金标，排除ROI外OMIT999999；独立包络核原图框、未review/未授权/五类篡改/跨owner拒，五份精确Save/SQLCipher重开。四迟到及旧token拒；白色ROI无正文拒、越界预检拒；malformed协议失败无stdout后新合法Job成功。快照 native-snapshots.json，732E/D6快照独立保留。无准确率、OCR中取消或人为15秒超时证据。
- native-complete-orientation_actual_four_directions/undecided.log：旧单图方向2/2、零ignored、3.12/3.95秒。收尾因跨层裁切兼容变更追加 native-legacy-orientation_actual_mixed.log（PDF方向实际1/1、零ignored、4.68秒）及 native-legacy-scan_archive_.log（旧扫描实际2/2、零ignored），完整绑定既有mixed/extra/PDF方向夹具和g11-scan-mixed-native-final.bin，不重建或改断言。全部绑定同最终EXE；最终本轮新+旧Native6/6，加实际像素1/1分层报告。
- ui-final-complete.log：新裁切合同5/交互1 + 旧transform合同3/交互1 + 旧单图方向3/PDF方向2/扫描4 =19/19，零skip，23377.9175ms；TS complete.log exit0。冻结读档/手工Evidence版本回链、默认旧版、参数编辑清候选授权、scope迟到拒；history-final-exe.log另以最终Native五快照读取1/1，不调用OCR。HappyDOM不证明真实Canvas像素、本人登录OCR或DPI。
- roi-binding-red.log 是完整有效另一ROI被公共readOriginalFile接收的真实行为红灯，修完整ROI预检和精确请求匹配；old-pdf-red.log是旧scan接受有效全图crop子快照的真实红灯，补明确crop拒绝，绿均保留。ts-first.log是ImageData数组类型编译红灯，返回显式ArrayBuffer类型后通过；ui-first.log是Image全局引用夹具/组件兼容失败，改document.createElement后通过，首红保留。
- unprotected-worker-final.json：最终新flag无Job直接exit2。guest-smoke/window/page：仅重开既有自有g11-orientation-guest-01a0fca0/data，initialFiles84；PID163596/HWND76233516/隐藏助手157064，准确标题/响应、960×760、11顺序、设置可见/owner审阅隐藏、foundationProbe=false；own回收/listeners0。不是fresh、本人登录、OCR/Canvas/截图DPI、安装或正式发布。
- protection-check.json：25逐path/bytes/SHA零差；正式四目录重新全枚举330逐path/bytes/UTCticks零差(metadata)，exeMatches/resourcesMatch=true。基线本轮开始，不追溯G15首次GUI。workflow-check.json hard_errors=[]。

## 接续

下一唯一主要扫描PDF逐页本人裁切：独立版本、同原PDF SHA/真实页号/CropBox/Rotate、逐页矩形与完整处理历史、处理→渲染→原PDF三框、全部页核对/精确候选Save与SQLCipher重开；所有页共用原Job预算，不降低64页或复制缓存。然后透视/增强、机构字段/金额逻辑，继续G24总矩阵，来源缺失不跳代码。

G01/G03系统新Key P0仍阻断本人登录GUI，旧A gZQYlJ禁复开、B cac4112b不盲激活、G15首次GUI未证、schema5不直接降级/删表；正式数据/设备/凭据保持。禁四探针重跑/清910凭据/换生产根/分页/明文fallback/真实provider/connectedAndroidTest/全局或记忆修改。上下文门禁触发后本执行者停止产品源码/测试/构建，仅收据/字节回核及唯一串行接续；原主线只读review。
