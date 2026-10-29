# G11 扫描 PDF 逐页透视与增强

2026-10-03；MC-06/07/09/12/13、Bible10 §6–8；研究领域负责。在已有逐页预览、精确候选与加密归档链内实现，不改变已确定需求。

采用独立 `windows-pdf-scan-rectification-v4` / `windows-pdf-scan-rectification-worker-v4`。每个真实扫描页必须提供 `PdfPageRectification`：真实页号、原完整渲染边界上的严格凸四角、本人输出宽高、原色/灰度/固定128二值增强、本人直角旋转与d1/d2。按原PDF实际页顺序覆盖全部扫描页；缺页、重复页、文字层/真正空页参数、裁切/方向自动/预览混参均拒。不能以单图v5直接冒充旧PDF版本。

几何复用单图已验证整数齐次分式：透视中心floor采样→本人旋转/缩小→增强→OCR。冻结处理词框、逆映射到完整渲染图的保守floor/ceil四角包络、含原CropBox与PDF Rotate的PDF毫点框。原件SHA、完整渲染PNG/SHA/实际尺寸、逐页全部参数、真实UTF-8页定位和提取版本保存。文字层/真正空页不加处理参数；扫描页合法零字为 `ocr_complete_empty`，仍冻结其完整处理参数，不补字、不因空字整批失败。

新字段optional且None不序列化；旧PDF版本拒新页字段和v5子快照，v4拒旧裁切混参。历史只验证冻结内容，不重跑渲染/OCR，无Schema迁移。回滚代码保留新档案，禁止旧软件降级删表。

PDFjs预检保原独立Job；所有扫描页渲染/透视/增强/OCR共用一次原256MiB/CPU5秒/墙钟15秒Job、同一个start与12秒软截止、三管道并读及确定回收。保持64页、原输入/输出、PNG累计512KiB和像素上限，不截取前几页、不逐页续期。

锁前授权→锁外worker→锁后同owner/key/lease/scope/job→精确候选Read→本人原PDF/完整渲染/处理图逐页对照→review→明确Save→SQLCipher重开。前台先实际原图解码及natural尺寸门禁，再允许识别；参数变化清候选/核对/保存授权，file/mode/scope清图且拒迟到。低频原报告入口及功能审阅登记，不新增常驻按键。

验收分层：独立双轴H、本人四方向/d2和非零CropBox/PDF四方向literal金标、空字/旧版/篡改拒；Native至少两真实扫描页不同参数并混文字层/空页、完整精确Original与Evidence真页定位/SQLCipher重开；前台参数与迟到、历史不重OCR；普通Release绑定。合成工程证据不证明本人登录Canvas/DPI、真实来源/准确率、人为超时或正式发布。正式数据、凭据、设备和真实provider保持既有边界。

2026-10-03 前台补充：所有实际扫描页顺序解码预检，并发1，每页核验后释放临时Image/ObjectURL，取消也释放；只显示当前编辑页，不能同时挂载64页解码图。全部成功才识别，无需用户手工访问全部页。正常切编辑预览页的加载pending保同冻结候选/review/prepared授权，只禁新识别；真实解码失败与参数/file/mode/scope变化撤权。历史用页级rectification_processing还原，空字页不依赖extraction。工程验收见 [前台收据](G11_PDF_RECTIFICATION_UI_RECEIPT_20261003.md)，不冒实际WebView内存或本人登录PDF Canvas已验。
