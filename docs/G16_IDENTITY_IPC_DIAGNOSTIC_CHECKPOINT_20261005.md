# G16 普通身份 IPC 锁外失败诊断

2026-10-05；唯一串行执行者01a10870-e68c-7e92-a444-234a947f993e，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。账户现金交接ready=true后开始；启动与构建前真实env模型exit0/targetVerified，双方actual gpt-6.1-sol/medium。完整G01–G24未完成。MC-09/10/12/13；Identity拥有命令完成状态，Diagnostics仅拥有白名单事件，不拥有身份、金融或OCR规则。

完整读前两检查点、当前24索引、原24第7节与MC分段；三入口1024058/194804/186184只读byte0约5KB并保全部bytes。启动继承25新证据零差、859源码inputs零差、746prior链与1340WIP。唯一串行，不用subagent/worktree/reset/clean/缓存复制；源码、测试脚本与文档手工apply_patch。通用developing-apps-with-governance引用的本机nanzhufeng-app-governance目录缺失；项目AGENTS/总控/当前合同继续有效。

## 实际普通 IPC 红灯与最小修复

普通Release通过已有候选启动器，以全新隔离root、独立loopback服务端口和WebView调试端口启动。未登录来宾界面ready，build_capabilities.foundationProbe=false，实际窗口“南枫智投 · 普通候选”响应，身份helper无窗口。直接调用正式identity_action，而非手造Runtime响应、mock DTO或底层recognizer闭包。正常local_diagnostic_check前置可用。

red01因夹具未建父目录没窗口；red02因夹具等待条件未等实际标题，窗口存在但标题尚空；两者不是产品红灯，未运行目标调用。修正夹具后red03实际公开ResearchImageOcr及ResearchPdfScan均返回NOT_SIGNED_IN，前后报告finance事件都为0；收集两次请求/真实响应/诊断，随后首项断言失败。不能冒两项独立test或已登录完整金融/OCR成功链。

原因是identity_action的五个锁外前置分支在最终诊断前经?返回。仅将原请求转换与identity_action_inner整体包进局部async结果，所有普通Err统一到原诊断收口；分类、失败判定、原错误正文、身份/金融授权、worker、成功协议、panic行为、schema及已有日志均未改。不使用panic hook，不把panic当普通Err或冒它已闭合。

## 当前原生与相邻证据

全新before-g16-ipc-diagnostic-01为859inputs；C37444440064/D414053502976bytes余量、CARGO_TARGET_DIR空，经app/cargo复用D:/CodexBuildCache/nanfeng-zhitou-target，jobs1/stack8388608。app.ps1 -Mode release成功Rust33.81s/exit0，原OpenSSL warning保；859inputs绑定零差。EXE FE9720B3B710EA380939F2066C621CE9E9D53AB64D14E71CBFAB2832F5B983CB，resources E5B3E29375EB5C34F997FEFF1AADE05014B6ABF22504932FC870A79FC2CD9253。源码/产品测试改变后全新before，不复用旧859。

native01夹具没处理Windows扩展路径前缀，导出目录断言失败；原导出文件保留，不算产品红灯。夹具修正后native02两分支绿。扩展同一公开调用脚本覆盖另外三分支；native03端口占用门禁拒运行，原日志保留。native04独立6140/9440实际五分支（研究OCR/扫描、基金账户OCR/扫描、confirmed=false AI发送）均NOT_SIGNED_IN；各恰新增一次finance/failed，不含请求或合成私密标记，读取/导出完整报告一致，正常build_capabilities完整等值。新增三分支只有修后green，不冒独立修前红。AI未授权、未联网发送；未登录请求在启动识别和金融写入之前拒绝。

native04实际Response与导出报告在.runtime/g16-ipc-diagnostic-native04.json，无手造DTO。普通窗口实际响应、helperWindow=0、finally回收helper、listenersAfter=0；Node2048单进程，无内存上限或timeout。原local_diagnostics测试2/2零ignored0.01s，原完整account_cash_native_confirmation_history_and_lock_are_enforced相邻1/1零ignored0.97s。功能审阅identity_ipc_failure_diagnostics沿原本地自检/导出入口列建议与理由，无新常驻按键。当前构建已包含该行；本轮没有新增业务UI、视觉QA或本人金融GUI证明。

protect01三入口全bytes、25保护、330正式metadata、1340WIP原路径保；两旧源仅在内存去掉本轮async收口/一catalog行后，全部源码逐bytes/hash等于接管859inputs，不用Git旧基线覆盖WIP。workflow01 hard_errors=[]。旧唯一g10-reinvestment-v2-adjacent.log事故保持historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，不改旧manifest/log、不冒恢复。

## 下一主要范围

完整G16生产隐私及G01–G24继续；不重复本轮五个来宾IPC失败事件、已绿坏历史微枚举或worker恢复。生产panic默认hook/stderr、完整IPC自身panic、普通已登录异常/成功链、全部worker及既有日志仍未闭合。此前identity_research_image scoped join的静态定位不能冒完整IPC panic验收；本次只闭合普通Err的诊断遗漏。保成功stdout业务协议和本人明确查阅原件DOM；禁全局panic hook掩事实或删除历史log。其他identity_workspace profile/credential/cache、sync_notes/review/holding仍候选，先正常公开组合与实际public red再责任模块最小修复。

G03Windows新Key错误8仍P0，禁旧A/B四探针循环/清910/明文fallback；922/910与873归属未证。真实Endpoint/金融资料/许可/准确率/本人GUI/独立可信锚/newKey异机/生产签名只阻具体层；G23V10独立后置，房产私募保险首版不做，永久禁connected*AndroidTest。原主线只读协调，任务消息不授权回信。不得以本检查点或局部green结束完整目标。
