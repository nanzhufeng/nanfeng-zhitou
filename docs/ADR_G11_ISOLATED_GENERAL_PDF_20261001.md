# G11 中文及通用PDF解析隔离方案（PoC中）

对应 MC-03/04/12/13；本方案承接基础PDF收据，完整PDF/Office目标保持。目标是成熟解析器读取常见中文文本层与标准对象/xref格式，不继续堆自研子集规则。旧 `pdf-basic-pages-v1` 的原件重提取仍走旧读取器，新 `pdfjs-6.3.289-text-layer-v1` 独立标识，不静默改旧事实。

候选 PDF.js 6.3.289 Apache-2.0 官方发行包已下载至 `.runtime/pdfjs-poc`，SHA-512与npm发行元数据完全一致；本阶段未修改正式package/lock。Node legacy文本提取不使用canvas渲染，可选@napi-rs/canvas未下载。CMap资源包含Adobe BSD许可，须保留原LICENSE。暂不引入ICC、WASM图像解码及standard_fonts；若后续确需字体资源，Foxit BSD与Liberation GPLv2字体例外必须单独核定并保留许可，不能把所有资源都概括为Apache-2.0。

解析不放入identity-service。仅复用已暂存node.exe二进制，独立一次性进程；无密码、会话、环境密钥、APPDATA或身份DB目录，原件经有界stdin，无落地原件。父进程先CREATE_SUSPENDED，配置Job限额后Assign，再Resume；失败不回退为普通无界进程。Job private committed memory256MiB（含V8外部Buffer，非RSS/全系统内存保证）、进程数1、用户CPU5秒、KILL_ON_JOB_CLOSE；父进程墙钟8秒后TerminateJobObject并回收。Node64MiB old-space只是额外门禁，不替代Job。stdout至多1MiB+16KiB、stderr至多16KiB，stdin1MiB；管道读写不能阻塞父进程超时，只有明确的三条标准管道可继承。

Node permission允许只读固定helper/library/CMap目录，不允许写文件、addon、child_process或worker_threads；fetch拒绝。用data加载，不提供外部网址；disable code generation、useWasm=false、enableXfa=false、useWorkerFetch=false，不调用渲染/点击/文档脚本。附件与JS action拒绝。该隔离是可信解析代码的资源与能力限制，不宣称Windows用户令牌或网络系统沙箱；PDF内容不能提供模块、资源或OS路径。

派生正文只包含文字层，按PDF.js文本项及hasEOL构成页正文，不宣称视觉顺序/图像全文。页号来自实际文档页数，空页明确显示“文字层为空，扫描/OCR未知”，全文件无文本则不生成候选。每页与总正文限额、64页、20000文本项；原件/独立SHA、正文/独立SHA、提取版本、页定位同一事实封装并沿用本人审阅保存。复杂文档出错/超时/资源拒绝为Unknown，不返回部分正文。真正压缩展开不能冒称4MiB总解压：成熟解析器内部展开由Job私有提交上限与终止控制，须用压缩炸弹/外部Buffer/超时实际验证后接入口。

最小PoC：独立ReportLab生成非ASCII中文CID/CMap文本PDF与普通多页英文、独立预期全文/页数；进程环境不继承身份路径；V8外部Buffer超过Job限额被拒绝，忙循环被墙钟/CPU回收，超stdout拒绝；无遗留helper。资源和许可通过后才加入正式固定依赖与打包，接入正常文件/归档/重提取并验证中文原件正常保存关窗重登。移动端本轮不假称支持；扫描OCR、真实授权报告与完整G11仍未评估。

依据：[Microsoft Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)、[SetInformationJobObject](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-setinformationjobobject)、[CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw)、[Node permission](https://nodejs.org/docs/latest-v24.x/api/permissions.html)、[PDF.js API](https://mozilla.github.io/pdf.js/api/draft/module-pdfjsLib.html)。尚待PoC，不据ADR宣布隔离已实现。
