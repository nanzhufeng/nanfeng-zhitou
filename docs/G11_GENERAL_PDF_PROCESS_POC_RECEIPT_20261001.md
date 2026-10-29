# G11 中文/通用PDF独立进程PoC收据（尚未接正常GUI）

当前链 `01a0f36d-659f-7cf0-a77c-8178b3798081`；原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。阶段回核SQLite双方实际gpt-6.1-sol/medium。按 [通用PDF隔离ADR](ADR_G11_ISOLATED_GENERAL_PDF_20261001.md)，源码apply_patch，单主代理、同checkout、不清原WIP、不动正式Release。前置基础链见 [正常保存重登收据](G11_PDF_BASIC_SAVE_REOPEN_RECEIPT_20261001.md)，不重跑已绿DOCX/Fund/基础PDF GUI。

最新 `.runtime/g11-pdf-general-process-mixed.log`：经 `scripts/test-pdf-parser-poc.ps1` 显式选择ignored专项测试、--test-threads=1、实际2/2、0失败、0ignored，2.07秒（编译6.56/7.14秒等分次日志以实际行记录为准）。标准宽测试不因缺PoC环境必崩：两项明确ignored并指向专项入口；专项入口检查已暂存Node24.15.x与全部fixture/library存在，缺失抛错、非0，不把0项或跳过当通过。所有临时env及D固定TEMP/TMP finally恢复；仅scripts/cargo.ps1测试lib，不把Cargo测试当App EXE构建。

独立生成器是捆绑Python中的ReportLab4.4.9，源脚本 `apps/pdf-parser/test/generate_representative_pdf.py`，fixture `.runtime/pdf-general-fixtures`：中文CID/UniGB CMap两页2915字节，完整独立预期105字节，实际峰值私有提交94,834,688字节；普通英文两页1840字节→61字节，峰值81,661,952；中文文字+图片空页3112字节→28字节/两页，峰值95,330,304。文本逐字与独立生成器预期一致；每页序号、UTF-8起止字节均完整独立断言。混合第二页零长度文字层且页号保留，不把图像当正文/OCR结果；纯无文字层两页文件拒绝、stdout为空。后续UI必须明确显示该空页“OCR未评估”。这些都是合成代表样本，不是获授权真实报告。

压缩炸弹由独立生成器流式压缩256MiB空格，不在生成器内分配256MiB整块；有效PDF261,573字节。在受限PDF.js进程峰值268,427,264字节、exit134、未超时、stdout为空，无部分正文；先前final日志恰达268,435,456。Job配置并回读的限额256MiB private commit，涵盖外部Buffer，不能宣称RSS或全系统内存沙箱，也不能宣称PDF.js累计展开仅4MiB。

外部Buffer压力实际峰值256,868,352、exit1，未输出“通过”标记，超过128MiB且不超过Job256MiB；旧final样本峰值257,515,520。忙循环500ms墙钟超时后Job终止并等待退出；stdout超过1MiB+16KiB在cap+1处截断并拒绝。能力合同实际返回四个ERR_ACCESS_DENIED：helper/library之外的**合成文件**读取、文件写入、child_process、worker_threads。仅允许NODE_DISABLE_COLORS与SystemRoot环境，合成stdin完整；未读取真实用户数据或凭据。Windows HANDLE_LIST仅标准输入/输出/错误，挂起→配置/回读Job→Assign→Resume，隐藏窗口；RAII通过本Job/本进程handle收尾，无宽匹配kill，无遗留helper。

PDF.js6.3.289官方tarballSHA-512与 `.runtime/g11-pdfjs-dependency-metadata.json`发行integrity完整一致；解包554文件/34,781,083字节，限制条目类型、路径、单项/总量。只在 `.runtime/pdfjs-poc/package`，尚未安装正式依赖或修改pnpm lock。只跑legacy文字层；@napi-rs/canvas未安装，渲染polyfill缺失诊断固定66字节（3条泛化提示），stdout仅JSON；原件/库诊断文本不跨应用错误边界。CMap需保留Adobe BSD许可；WASM/ICC/standard_fonts暂未采用，不把这些字体/资源许可都说成Apache-2.0。

红灯保留：`g11-pdf-process-red.log`首轮Rust语法错误；`g11-pdf-process-poc.log`进程还未启动即Err；`g11-pdf-process-diagnostic.log`测试诊断明确是path；根因是wide()把整条已编码命令的必要引号也拒绝，不是node缺失或Job限制。最小修复仅在独立参数拒绝引号，整条UTF-16命令只拒绝NUL；限额、环境与挂起规则未放宽。`g11-pdf-process-quote-fix.log`初次2/2绿；随后权限与真实压缩炸弹增量 `g11-pdf-general-process-final.log`2/2绿；图片空页增量最新mixed日志2/2绿。

尚未完成：正式固定pdfjs依赖/许可与可移植资源打包，独立native命令及单任务并发门禁，前台版本分发/重提取，Core新版本校验、空页Unknown呈现，正常中文保存关窗重登。当前普通Debug EXE仍是基础PDF收据的F069C2B5，lib PoC测试不等于新App构建/GUI验证。下一优先完成这条正式集成主链，不再无穷扩测资源或重复旧GUI；仍不宣称G11或G01–G24完整完成。扫描/OCR与真实原件缺失暂跳，二进制证据偏移语义不伪造。

阶段门禁：context_gate73.1% HANDOFF，本聊天已停止源码并串行接续。创建前原主线与本聊天SQLite均gpt-6.1-sol/medium；显式model/thinking创建 `01a0f3b3-1daa-7192-b0fd-137160ae65ff` 后再次只读SQLite，原主线及新聊天两个实际字段完全匹配。wait_threads已确认新聊天active/inProgress，实际开始核验并继续正式中文PDF接入，不是仅创建空任务。本聊天不再编码。普通Release PID129372持续响应/原完整SHA不变、0遗留PDF helper；原674/本轮起始682项WIP全部保留，阶段完成时694项。动态交接只读首段及本收据；219508B短入口历史原字节及SHA核对备份docs/archive/next-codex-prompt-history-20261001-01a0f36d.md，新短入口3887B，不全文灌入下一聊天。
