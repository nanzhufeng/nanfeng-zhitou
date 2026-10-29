# G11 有界 PDF 原件归档（增量方案）

对应 MC-00/03/04/12/13，Import 提取、Research 归档；本轮只实现基本文本 PDF 的原件→本人核对→明确保存→正常关窗重登。G11 PDF/Office、扫描 OCR、中文字体和复杂布局目标不缩减，未支持的输入保持 Unknown/拒绝，不能用本子集宣布 G11 或 G01–G24 完成。

已核验 pdfjs-dist 6.3.289 元数据：Apache-2.0，Node >=22.13 或 >=24，可选 @napi-rs/canvas；未安装、未修改锁文件。官方 API 的 maxImageSize 是图像像素限制，不是总展开额度。固定版本 decode_stream.js 的 ensureBuffer 和异步解压路径没有本项目总额度：本轮暂不引入 PDF.js，也不复制其源码。依据：[官方 API](https://mozilla.github.io/pdf.js/api/draft/module-pdfjsLib.html)、[固定版解码源码](https://github.com/mozilla/pdf.js/blob/v6.3.289/src/core/decode_stream.js)、[Adobe PDF 1.7 参考](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/pdfreference1.7old.pdf) 第3章语法/对象/文件结构及第5章文本。

采用独立、小型、拒绝优先的子集读取器，不设通用 PDF 渲染器或假 worker 保护。只接受单修订经典 xref、generation 0、连续对象编号、直接长度、基础 Type1 字体的 ASCII 文本、未过滤或单 Flate 内容流、严格页树。拒绝加密、增量修订、对象/xref流、附件、动作/JS/外链、表单、图片/扫描、嵌入字体、ToUnicode/CJK、不支持的资源/操作符和无正文页；未知字典键不静默略过。PDF 内容流字符串按操作顺序提取，不证明视觉阅读顺序或原文真实性；实际页树序号作为页号，偏移只属于派生正文，不冒充原二进制偏移。

资源门禁：原件1MiB，128对象，64页，词法嵌套16层，每次词法解析20000值、每页20000操作，单流1MiB、累计展开4MiB，正文1MiB。Flate 逐块检查后才保留输出，超额取消 reader；内置解码器单个返回块及运行时内部缓冲不等于可精确控制的进程内存，不能宣称 OS 内存沙箱。无网络、动态代码、任意文件访问、字体渲染或后台 worker。反复页引用/循环/重复对象和未归属对象拒绝，不能让一个小输入触发无界重复遍历。

原件 document 与 SHA 保留；archive_extraction 新增可选 pages（页号及连续 UTF-8 字节区间），PDF 与 DOCX 的格式/版本/位置互斥。空 pages 在旧 DOCX 序列化省略，不改旧指纹。原生层校验摘要、身份、格式及位置，不重解析 PDF；前台准备与读取均重新提取原件逐字段比对。本人审阅发布时间与正文后沿用明确保存权限，不产生金融记录或 AI 结论。未核实保存保留草稿。

兼容/回滚：旧事实及 DOCX 字段语义保持；新 PDF 事实不能由旧程序完整读取，保留同版隔离程序与库，不对正式库降级或删原件。无需迁移数据库，无新增依赖/外传成本。后续采用通用 PDF 解析器时，先证明全流展开预算、字体/对象边界、执行隔离和取消；新解析版本不得暗改已有事实。真实授权 PDF 和中文资料尚待后续验证。
