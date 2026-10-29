# G16 生产身份服务子进程启动反馈隐私

2026-10-05；唯一串行执行者01a108a1-7c19-78c3-87d0-ac4fd6cf0cc2，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。PDF前任ready=true且已停止产品操作后开始；真实env模型启动/构建前exit0/targetVerified，双方actual gpt-6.1-sol/medium。接管36新证据零差、832prior链、1347WIP。MC-09/10/12/13；服务入口拥有启动生命周期与固定失败反馈，Better Auth继续拥有认证/会话，Native host仅拥有进程启动与状态。完整G01–G24未完成。

完整读PDF/cache/IPC检查点、最新24索引、原24第7节和MC分段；三大入口1024058/194804/186184全bytes保，只读取byte0约5KB。每shell显式真实checkout或apps/desktop-mobile，唯一串行，无subagent/worktree/reset/clean/缓存复制；源码/测试/文档/临时脚本手工apply_patch。通用治理资料仍缺，不安装或重建；项目合同有效。历史记忆只用于提醒保护WIP/证据分层，不覆盖当前事实。

## 实际完整公开链与红灯

新增server-startup-privacy.test.mjs沿正式server.mjs实际Node子进程/HTTP入口，不mock Service.handle响应。独立隔离root仅用正式createIdentityService/issueInvite种合成邀请并关库，实际子进程健康→两个邀请激活→重复邀请拒绝→两身份登录→会话→异owner撤销拒绝→错误密码拒绝→原会话仍可读→stdin关闭退出0→重启同authority/user/device/session完整字段保持→本人撤销→被撤销会话拒绝→本人注销→原会话拒绝。五子进程顺序执行，正常链18实际HTTP响应，synthetic token仅存在隔离业务存储/内存，收据不输出token/password/invite。

同一个组合继续隔离private-root预建普通文件导致mkdir实际失败，核原文件全bytes未改；独立candidate marker与已占用loopback端口导致实际绑定失败，核marker全bytes保且identity-service-v1目录未创建。随后正常原root重新启动/登录成功、service-secret hash保持。red01在以上正常/异常/恢复及保护全部通过后，首隐私断言失败：实际坏root stderr包含synthetic-private-worker-C-private-token-account路径、EEXIST和原堆栈；绑定失败也已实际收集。一个独立组合test，不冒两独立red、完整Tauri已登录金融IPC或Rust panic。五child退出为0/0/1/1/0，未改变原数据修复异常。

## 最小责任模块修复与当前验收

仅server.mjs原启动步骤置于async start局部失败边界，顶层catch输出固定IDENTITY_SERVICE_STARTUP_FAILED且exitCode=1；原普通listen改实际await error事件，绑定失败关闭本次service连接再交同边界。candidate仍先bind后mkdir/ACL/database，失败不回落默认端口、不领养其他服务。原Better Auth、原请求/响应正文、授权、默认端口、身份协议、成功stdout提示与managed stdin生命周期不改；无console重定向、无全局panic hook，不冒ESM静态加载故障/运行中shutdown异常或生产Rust panic已覆盖。功能审阅identity_service_startup_privacy沿原身份状态/诊断入口列理由，无新常驻按键。

源码服务native01组合1/1零skip6548.1451ms，原身份/候选启动相邻3/3零skip2398.7826ms总时长，tsc0。packaged01用当前机器Node+当前打包server源码组合1/1；packaged02用当前打包node.exe作为test runner与全部child、当前打包server源码组合1/1零skip4690.5175ms，18HTTP及五实际children、两失败固定stderr/无stdout/原bytes/正常恢复全通过。成功stderr中的既有SQLite实验提示不当异常或私密反馈；两失败stderr只固定代码，不含私密marker/本地路径/堆栈，所有成功日志无合成token/password/invite/device标记。不是本人生产邀请/邮件或正式服务发布。

全新before-g16-service-startup-01为862inputs（该既有source_inputs不包含identity-service/test目录，新测试另列证据manifest），C36821684224/D413964546048bytes余量、CARGO_TARGET_DIR空，经原app.ps1/cargo固定D:/CodexBuildCache/nanfeng-zhitou-target。release Rust21.49s/exit0，既有OpenSSL warning保，binding862零差；EXE4EEE2140F1B80274DCA71F45ABFC7E34750E02A65A401C871A5B018211DDA50F/resourcesC379CDA4E40408968235B9FC320637D0D906C731E16721526B0170F7BD3EAE2F。源码/产品测试改变后必须全新before，不复用本862。

普通App窗口原身份设置DOM验收：native01错误假定独立身份tab，实际身份设置直接嵌入原设置，属于fixture失败；native02错误假定serviceReady即页面无alert，实际已知Windows安全存储错误8，不能冒产品新red；两日志/原window收据保持。仅修临时验收脚本按实际层级记录，native03在6147/9447实际原身份状态显示“本机身份服务已就绪”，正式identity_service_status前后ready、foundationProbe=false、guest金融锁定，原错误8完整呈现且systemKeyLayerBlocked=true。PID129348/window26683540实际“南枫智投 · 普通候选”Responding=true，helper122536/window0/finallyStopped=true/listeners0。未尝试登录/金融写入、旧A/B探针或密钥fallback。不是完整本人金融GUI、视觉截图/DPI、安装升级/newKey异机或生产签名。

Node2048，本新组合单进程单test且五children串行、各同堆限；无内存/timeout。protect02三入口/25保护/330正式metadata/1347WIP原路径保，当前1348；两个旧源仅在内存还原本轮start边界/listen及catalog一行后逐bytes/hash等于接管862inputs，不依Git旧baseline覆盖WIP。workflow01 hard_errors=[]。旧唯一g10-reinvestment-v2-adjacent.log事故仍historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，禁改旧manifest/log或冒恢复。

## 下一主要范围

继续完整G16生产隐私worker/完整已登录IPC及全部G01–G24，不以本检查点或局部green结束。本轮闭合实际生产服务入口普通启动Err反馈及认证HTTP/异常/恢复，不是原App完整金融IPC、其他worker、所有旧日志或生产panic。Rust worker CLI在research_pdf_scan::verify_worker_job验证精确256MiB/CPU5s/active1/kill-on-close Job，不能直接裸spawn得到exit2就冒worker业务路径/隐私通过；研究图像/扫描正常链已有证据，禁重复worker恢复/pipe绿色微枚举。生产默认panic hook/stderr、完整identity_action自身panic与普通已登录金融完整异常/成功、其他worker及全部旧日志仍未闭合。无实际public red不静态批改、不全局panic hook掩事实；保成功stdout业务协议与本人明确原件DOM。

G03 Windows新Key错误8仍P0，本轮普通实际DOM再次确认具体系统Key层而非身份服务层；禁止旧A/B四探针循环、清910或明文fallback，922/910与873归属未证。真实Endpoint/金融来源/许可/准确率/本人GUI/独立可信锚/newKey异机/生产签名只阻具体层。G23V10独立后置，房产私募保险首版不做，永久禁connected*AndroidTest。原主线只读协调，任务消息不授权回信；唯一串行持续编码链，阶段切换重核actual模型和context_gate，60仅静态收口、70前同actual模型唯一后继，不因rawTokens派发。
