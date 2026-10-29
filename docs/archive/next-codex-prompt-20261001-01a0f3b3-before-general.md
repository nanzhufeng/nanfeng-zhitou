# 南枫智投唯一串行接续：中文PDF正式原件归档

继续 `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`，持续授权推进 [G01–G24审计](docs/MASTER_PLAN_IMPLEMENTATION_GAP_AUDIT_20260919.md)。缺真实原件/凭据暂跳，不能以ASCII或DOCX局部绿灯结束。原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`；上轮 `01a0f36d-659f-7cf0-a77c-8178b3798081` context_gate73.1%HANDOFF，已停止源码。按 [模型继承策略](docs/CODEX_TASK_MODEL_POLICY.md) 先只读SQLite重新核原主线与你实际model/reasoning；上轮回核均gpt-6.1-sol/medium，创建必须显式匹配并事后回读。

同checkout、单主代理，不派子代理；原674项及上轮起始682项WIP全部保留，不worktree/reset/clean，源码只apply_patch。只读AGENTS、MC00/03/04/12/13及UI_CANONICAL；CURRENT与矩阵仅真正首段限长，其下历史。当前路由：[CURRENT](docs/CURRENT_HANDOFF.md)、[主能力余项](docs/G01_G24_MAIN_FUNCTION_REMAINDER_20260930.md)、[证据矩阵](docs/G01_G24_EVIDENCE_MATRIX_20260928.md)。

权威本轮收据：

- [基础PDF正常保存重登](docs/G11_PDF_BASIC_SAVE_REOPEN_RECEIPT_20261001.md)：989B原件、57B正文、两页位置，完整fact/非空visible一致，1/1零skip；前台4/4、Core12/12含独立固定旧original/DOCX指纹、身份owner拒绝/授权存储1/1、TS0、完整DebugF069C2B5构建0。已绿DOCX/Fund/基础PDF GUI不重跑。
- [中文/通用PDF独立进程PoC](docs/G11_GENERAL_PDF_PROCESS_POC_RECEIPT_20261001.md)与[隔离ADR](docs/ADR_G11_ISOLATED_GENERAL_PDF_20261001.md)：latest `.runtime/g11-pdf-general-process-mixed.log`专项2/2零ignored。独立ReportLab中文CID/CMap2915B→105B、英文1840B→61B、中文文字+图片空页3112B→28B，全文与页位置独立一致；无文字层拒绝。256MiB Job限制261573B压缩炸弹无部分输出，外部Buffer/超时/超输出/越界读取/写入/child_process/worker_threads实际拒绝。仅Node白名单环境，启动挂起→Job配置回读→Assign→Resume，STD HANDLE_LIST，RAII隐藏回收。

下一实际代码闭环：固定pdfjs-dist6.3.289依赖/Apache与CMap Adobe BSD许可及可移植资源打包→独立native提取命令/单任务门禁→现有文件候选与保存/读档的新提取版本→正常中文PDF保存、直接关窗、同身份重登。当前源码 `apps/pdf-parser/src/worker.mjs`、`apps/desktop-mobile/src-tauri/src/pdf_process.rs`，PoC包仅`.runtime/pdfjs-poc/package`，完整tarballSHA512与npm元数据匹配；尚未正式安装/改pnpm锁/注册命令/接中文GUI。复用暂存node.exe文件，不能在identity-service进程解析或继承身份DB/凭据；仅打包必要legacy模块与cmaps、保留LICENSE，不加入渲染、napi canvas、WASM/ICC/未核许可字体。新 `pdfjs-6.3.289-text-layer-v1` 与旧 `pdf-basic-pages-v1` 分开重提取；位置只属派生正文，PDF页号真实，图片空页必须明确“OCR未评估”，不把文字层当图像全文或视觉顺序证明。Core尚需接新版本。`scripts/test-pdf-parser-poc.ps1`显式运行ignored专项，缺资源/版本错误非0；不增加无穷资源小测。

当前普通Debug EXE仍基础版F069C2B5，lib PoC测试不等于App构建。保护普通Release PID129372/SHA4F78184B路径与响应，不关闭/覆盖。Cargo仅scripts/cargo.ps1、App仅scripts/app.ps1 -Mode build -FoundationProbe，复用D固定target与tmp；构建前核D空间/CARGO_TARGET_DIR，临时RUST_MIN_STACK8388608/Node2048及专项env finally恢复；前台/GUI串行。禁止connected*AndroidTest/主设备/真实凭据/真实数据/发布。

短入口历史原字节219508B已SHA核对备份：[历史档](docs/archive/next-codex-prompt-history-20261001-01a0f36d.md)，无需全文读取。直接继续，不只回复计划；G11/Office/真实来源与G01–G24仍未整体放行。
