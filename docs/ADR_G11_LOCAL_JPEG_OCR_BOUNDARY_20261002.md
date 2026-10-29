# G11 单张 JPEG 本地研究 OCR 增量

2026-10-02；MC-06/07/09/12/13，Bible10 §6–8。延续现有研究原件→本人核对→加密归档责任链，扩展既有文件入口，无新增常驻按键、数据库、凭据或外发。

新增独立格式 `jpeg`、适配版本 `windows-media-ocr-jpeg-v1`；`.jpg` 与 `.jpeg` 使用相同格式合同。PNG 的 `windows-media-ocr-png-v1` 合同不变，旧 DOCX/PDF 可省略字段与旧指纹不变。原始 JPEG 字节和 SHA 保留，解码为 BGRA8仅供现有 Windows.Media.Ocr；冻结文字、实际语言、行 UTF-8 位置、原图像素词框与当前身份 Native 唯一候选绑定。本人核对与保存授权分离，重开核原件和冻结快照，不重跑引擎。手工 Evidence 可引用已归档 OCR 行，不自动生成正式事实。

原件1MiB、边长2048、400万像素和既有文字/行/词限额不变。解码前严格核单张8位灰度或三通道基线/渐进 JPEG 的 marker、尺寸、扫描和终止边界；APP1元数据全部拒绝（包含EXIF和XMP），MPF多图、未知编码、DNL尺寸变化、截断及尾随内容拒绝。原始与识别坐标完全相同，无旋转、缩放、裁切或透视修正；处理图与原图尺寸由系统解码后再次核对。该合同不是对所有 JPEG 的兼容承诺，marker核验不是像素解码证据。

普通入口继续核owner/key/lease/scope/readonly，锁外识别并回核job，保存只容许reviewed变化。研究回滚仅撤增量源码，不能删除已保存资料或使旧程序静默读取新格式。方向、缩放和扫描PDF仍须独立版本、明确坐标变换和合成证据；本增量不放行金融OCR入账、移动端或真实金融来源。

系统JPEG能力依据：[Microsoft BitmapDecoder](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.imaging.bitmapdecoder)。实际本地引擎、领域/前端、普通GUI、真实来源与发布证据分层记录在本轮收据；不以访客DOM证明本人登录OCR保存GUI。
