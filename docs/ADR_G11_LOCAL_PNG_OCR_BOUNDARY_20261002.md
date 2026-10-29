# G11 本地单张 PNG OCR 研究归档边界

2026-10-02；MC-06/07/09/12/13，Bible10原始档案与OCR规则。研究负责原件、派生文字、版本与定位，身份负责会话授权，现有SQLCipher研究事实负责不可变保存；不新增平行样本库或金融写入口。

本增量仅Windows现有`Windows.Media.Ocr`的单张PNG，无联网、API Key或AI启用依赖，无组件安装。原件至多1MiB、边长2048、400万像素，拒动画与旋转元数据；不自动旋转、裁切或缩放。显式选择语言，实际语言须精确一致，缺语言失败。正文至多200000 UTF-8字节、1000行、4096词，保留每行UTF-8位置、原图像素包围框和原尺寸（处理尺寸相同）。原图色彩解码为BGRA8供系统引擎读取，未宣称原始像素格式不变。置信度、识别准确性及完整性未知。

识别前普通身份入口核本人key/lease、研究scope、可写工作区；锁内登记唯一job，锁外识别，返回重新验证同会话和scope，以job精确比较后保留内存候选。锁定、换lease、换研究证券或恢复只读不能回填。旧generic直接识别拒绝；本次读取携唯一candidate_id，不能把后来的同scope识别结果误作前一次。引擎总异步等待约10秒，取消结果未知时锁住本进程OCR入口，须重启后再识别，不能累积未知后台识别。容量检查在解码前进行；本轮没有独立OCR进程私有内存硬上限，不把PDF Job限额冒称OCR限制。

候选原图、识别原文和词框在UI同时呈现；默认未勾选本人核对，后续研究保存授权独立。首次保存必须匹配当前Native候选的owner/lease、原件SHA、完整识别快照及candidate_id，唯一允许的变更为本人reviewed确认；JSON伪造、框变更或旧结果拒绝。发现误识别须取消或另录手工文本，不把修改后文字套入旧框。原件归档不自动生成Evidence、Thesis或金融事实。既有手工证据流程可明确选取已归档OCR正文，绑定原件摘要、提取版本和相交OCR行，原词框在原件快照保留。

读取历史OCR只核原件摘要、已知版本、文本摘要、UTF-8与几何完整性，不重新识别；OS/语言更新或当前引擎不可用不能更改旧研究引用。新字段在旧DOCX/PDF省略，旧序列化及发布指纹保持；不更新原始Bible，不批量迁移已保存事实。

本轮不覆盖JPEG、自动方向/缩放、扫描PDF、移动端OCR、金融机构字段提取或真实金融原件；这些仍是G11代码及来源验收缺项。普通构建、Native合成行为、UI模拟与真实GUI/来源验收分别报告。回滚只撤增量源码；不删除已存研究资料，也不让旧版本静默读取含新字段的事实。

系统接口依据：[Microsoft OcrEngine](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine)、[TryCreateFromLanguage](https://github.com/MicrosoftDocs/winrt-api/blob/docs/windows.media.ocr/ocrengine_trycreatefromlanguage_692673902.md)。适配版本`windows-media-ocr-png-v1`指本项目输出合同，不冒称Windows OCR模型版本。
