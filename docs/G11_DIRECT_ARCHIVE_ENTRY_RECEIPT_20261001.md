# G11 当前证券档案直接读取入口

MC-03/04/12/13，承接通用PDF和派生证据收据。已存在的证券切换用inventoryThesis读取当前owner/catalog/entity事实；原先整块原件/证据列表位于view&&thesis内，只有资料而无研究候选时必须点击新建空研究才能查看。这是呈现门控缺口，不缺存储资料。

将既有“原报告、证据及候选原始事实”折叠区移到当前证券资料范围，view/catalog/entity一致即显示，附无资料空态。未新增常驻按钮、平行工作区、伪造Thesis、写入或native命令；正式发布、分支、快照与表单仍沿用真实Thesis门控。证券切换、未保存草稿与待核对请求保护不改。功能审阅同步入口建议。

TS `.runtime/g11-direct-archive-ts.log` exit0。完整Debug `.runtime/g11-direct-archive-debug-build.log`exit0、15.60秒；App SHA256`033DA0F1D29635464DE1DB0AFCDE7F9F60A113D9011B18F982B2D2E2562DF3F6`。本收据SHA为本轮最终普通Debug（foundation-probe）完整App，之前386EC只对应派生证据阶段。

正常GUI `.runtime/g11-direct-archive-gui.log`1/1、零skip、18.4197469秒（总21.9574584秒）：正常文件/审阅/授权保存中文原件和第一页证据后，直接CloseMainWindow关窗，同身份重登→公司研究→仅选择原证券→已有档案区可读；明确不点击新建研究，断言不存在本人原报告录入表单、没有选择已保存研究。原件及派生证据完整fact deepEqual、非空visible相等，mark精确为“利润与风险：仅作隔离测试。”，页1[0,58)/正文选区[19,58)，原件摘要/提取版本/正文摘要保持。不是调用内部读档或写库替代UI。

原件ID`fa6ec1aeee1d4349b516391bb92557f6`，证据ID`0de429a87fbe467a86a41c2ff2cd8008`，owner`7d56435de9753fe84d42d8956be3193f`，entity`8b19a98a4f56331e6e0fcf48b6d28acf`。2915B原件SHA`d54d048fcb5dd3292681005160c1a1eb3934e08b70219ec226bd7091fdbd3803`，105B派生正文SHA`8e091798f2bc213022ad2e76f4003a97b6b38371bac163f9ba9ec093ff2b7b29`；pdfjs-6.3.289-text-layer-v1。文件输入仍由DataTransfer注入独立合成ReportLab样本，不是OS文件对话框或真实授权资料。

最终仅受保护Release129372存在，标题南枫智投且响应；无Debug/helper遗留。起始694WIP全保，添加收据/入口档案后计数需下次重核；HEAD53fa319/codex/v00-foundation不变。context_gate70.56%HANDOFF，本聊天完成当前验证后停止源码，仅完成紧凑交接，下一聊天先只读模型/WIP回核再编码。

下一主要闭环：派生PDF/DOCX证据→本人候选→人工发布→精确原件/页段位历史导航和来源筛选→修订后旧引用不改→正常重登；不再重复已绿原件保存/图片空页/单选区GUI。G01–G24持续授权，真实原件凭据缺失暂跳；OCR、复杂Office、真实运行与G11整体仍未放行。

已创建唯一串行后继01a0f3ee-a6d8-7d91-a800-d2e55ba3ae64，显式model gpt-6.1-sol/thinking medium；创建后SQLite回读原主线/本任务/后继均匹配。创建前本任务已停止源码，701项WIP保留，不派子代理、不worktree；后继重新核验模型并继续上述完整主能力。
