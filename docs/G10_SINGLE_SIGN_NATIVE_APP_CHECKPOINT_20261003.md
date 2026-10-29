# G10 v3 Native、前端和普通 Release 分层检查点

2026-10-03；唯一串行执行者 `01a101fe-f9c3-7b30-981d-7b428d34e905`；MC-00/04/12/13。前任 ready 后独占，动态原主线与自身模型门禁 exit0/targetVerified=true，当前 gpt-6.1-sol/medium。完整 G01–G24 仍未完成；不以本检查点放行整个 G10。

生产 Native 既有通用入口直接使用版本化 storage，前端既有严格状态与字符串区间也能承载 v3，本阶段没有修改生产协议或复制数学算法。新增 `identity_single_sign_return_tests.rs` 用隔离 Runtime/合成 Keys、真实请求 JSON 反序列化→来源读取→三日期非零审阅→拒绝未勾选确认→重新审阅→确认冻结→拒绝重复 token→锁定拒读→正常离线重开→ById/完整历史字节一致，现金仍120，金额盈亏10，approximate=null。最终 `.runtime/g10-single-sign-native-final.log` 1 passed/0 failed/0 ignored，0.41秒；真实区间 `[0.090932736189,0.090932736234]`。合成 Native 不是 Windows 平台新 Key、真实账户或本人金融 GUI 验收。

初次 `.runtime/g10-single-sign-native-initial.log` 编译失败exit101：请求类型仅Deserialize，夹具试图Serialize；改为真实前端JSON边界，无生产类型改动。随后 `-native-green.log` 实际0/1失败exit101：现金核对夹具用了不支持的i64最大时间，改为同业务有效截止。两日志保留，名字green不代表通过；都不是产品行为red→green。

`SingleSignReturnNative.interaction.mjs` 读取上述实际 Native 日志DTO，不自行提供收益率/金融结果；真实 ReturnResult 预览、历史冻结与 FrozenReturnHome 展示同一严格原字符串区间、10 CNY盈亏和具体范围，近似未出现，无新增按钮且DTO未变。`.runtime/g10-single-sign-native-frontend.log` 1/1、零skip，18.38ms业务/2005.37ms总时长；Node2048/concurrency1。DOM不是OS输入或视觉截图。

普通 Release 通过唯一 `scripts/app.ps1 -Mode release`，预核C约63.3GB/D约428.7GB空闲及目标EXE零进程，复用固定D缓存/jobs1/stack8388608，不并行构建。`.runtime/g10-single-sign-app-build.log` exit0，Rust release33.04秒。真实EXE SHA `4802C1077D0D6CB78A84356877E8D14C24CBA85814F005907BDC6A147B09080D`，resources `6963B9D94D9E9E4E5F5AD4B88660F809D966BC9594AE3A85D0A4562BB63507A1`。765项源码/配置构建前快照至构建后零差，实际EXE匹配新收据；不是旧CB5D84A9或762快照。

`.runtime/g10-single-sign-app-window.json`：新独立candidate根/5993端口，普通EXE实际PID154828、标题“南枫智投 · 普通候选”、非零窗口句柄/Responding；唯一自有身份helper146348无可见窗口，finally正常关窗并定向清理自有helper，剩余监听0。只证明当前普通程序隔离启动；未做已登录金融GUI、安装升级、真实资料/平台Key或正式签名发布。25protected/330正式资料核验零差，全部WIP保留。

后续沿 [完整接续图](G01_G24_SERIAL_CONTINUATION_MAP_20261003.md) 和原24行总表继续。G09长测5480.31秒不得重跑；来源查询/恢复/原件成本需独立测量及保证全来源、冻结/当前双前缀审计，不以SQL先过滤或跳审计提速。可信锚、独立未到账金额、真实来源许可/准确率、本人GUI、旧真实发行冻结字节、新KeyP0与全部凭据/外发/正式数据/设备门禁保持。
