# M3 生产时钟与原 Runtime 月度链当前收据

2026-10-10。原 ROOT `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读协调；唯一业务写权由 ROOT 正式授予当前 `01a123be-2119-7751-b584-359b437bc26d`。前任已官方 completed/idle 并归档；没有自建线程、消息 ROOT 或并行 writer。旧 G03 业务/派发指令作废，完整 MASTER MC-00–18、11模块、G01–24、M0–M5、MC-17范围保持；M3完整前不转M4。

## 已限定验证的结果

MC-03/09/12/13/15-M3/16：用当前 `broker_flex_http::SystemClock` → `single_month_journal` → 原公开 `Runtime::broker_month_*` → 原加密 Ledger 贯通月份、故障与恢复合同，没有改生产时钟/协议/金融算法。`android_broker_month` 原调用链只读核对，没有在本轮执行 Android handler 或 AVD。借用现有 Native 身份服务/平台密钥夹具，Broker 外部 Transport 是合成协议边界；领域、库、月日志、权限回调、UTC 和实际等待都使用生产实现。不是官方 IBKR、真实身份、Keystore 或 GUI 验收。

新共享行为合同 `mobile_broker_system_clock_assertions.rs`；开发 Native bin 增加 `--system-clock-month` / `--polling-budget`，Rust 测试模块路由同一合同。独立 SystemTime 取得真实 UTC，按日历算当前/下一/上一完整月，再对照生产 Clock。实际本轮 current=2026-10、future=2026-11、previous=2026-09。

- 当前/未来月返回 Configuration，零 Transport 调用、零 Raw/金融改变。前置原 begin_bound 已显式准备月日志；拒绝本身保持 Prepared 日志精确不变，**不称整个 Native 入口零数据库写入**。
- 上一完整月 Send/Get 后，原 Ledger 归档时间为实际 UTC；两个不可变 Raw 版本、哈希、版次、owner 请求归属精确；相同 Raw 恢复去重，原件冷读精确。Fixture只证明本月合同所需 envelope，不冒称八对象全部非空或完整数值 Schema。
- 已归档任务重复执行不再 HTTP；Send 网络结果未知保持 RequestUnknown，不自动重发；已知 Reference 的 Get 网络失效保持 GetUnknown，锁定/真实关闭并冷重开后以新授权/新source恢复，只 Get 不 Send。
- 认证、限流、不可用、重定向、查询、协议、凭据回显、IP限制、Reference无效九类失败由生产分类和原日志回调处理，保持原 Raw/金融/Frozen。凭据回显不进入 Raw。
- 生产真实两秒退避期间，另一个原 Runtime 取消回调在1.5秒内完成；证明等待期间没有持有会话锁，取消阻止首个 Get。Get 返回期间锁定也阻止归档。
- `--polling-budget` 实际执行2/5/10/20/40秒等待，elapsed至少77秒；一 Send/五 Get 后 TimeoutUnknown保持已知Reference的GetUnknown、无 Raw/金融副作用。此处不是网络栈90秒实际请求超时演练，也不把协议夹具当官方 Provider。
- 错账户、错月份、缺容器 Schema 三种响应只保留隔离 Raw，原 ParsedRebuild 明确拒绝；旧 Raw metadata、原资金、Frozen均不被新来源或错误来源改写。
- 旧 source、旧 access、另一合法形状 owner key 拒绝且原日志不改；原合成 USD现金1000.25独立常数验证；原全部持久 snapshot字段逐项精确，唯 as_of_ms 读取时钟排除；Frozen序列化字节精确。

## 证据与版本

最终当前 Native：`.runtime/android-identity-qa/m3-system-clock-01a123be-polling-native.json`，exit0 / complete=true / sourceStable=true，114.58秒；9项声明输入与当前源码0差，**声明不是完整执行依赖图**。私有日志SHA `d6aa10c0ea904bf93a063f9822837619ef1a9f58031fb64034dd8f41172f77b5`。独立 Native过程合同，不伪称测试框架1/1或普通App/Android打包验收。

目标 unit：`m3-system-clock-01a123be-unit-current.json`，1 passed / 0 failed / 0 ignored / 280 filtered，22.89秒 / 总49.04秒。覆盖九失败、真实取消、三隔离归档，**在可选77秒退避分支加入前**；当前共享assertions声明输入1差，旧unit绿灯不覆盖新增可选分支，新增分支由上述当前Native证明。未跑lib-suite。

所有构建/test仅 `scripts/cargo.ps1`、固定 `D:/CodexBuildCache/nanfeng-zhitou-target`、jobs1、子环境RUST_MIN_STACK8388608/Node2048；原start6979321856/stop3758096384提交内存门槛和600秒预算未变。最终Native最小可用提交内存13116928000字节，未触发资源停止。AVD始终closed、未操作设备、未打包/签名/用户交付/部署；旧Market包与设备验收只保留前任证据，不重新冒称核验。

阶段模型guard再次exit0、targetVerified/permissionsMatched；实际模型 gpt-6.1-sol/medium，审批never，回合sandbox danger-full-access（DB disabled指纹相同）。SELF原编排/forkAdapter核父官方归档终态、完整streamSHA和逐字段继承账，首请求计费/当前上下文不扣除/门槛不降。47.34% OK、有效255104为此次同步前检查，**不是后续终态门禁**。

## 失败保留与最小兼容修正

新主能力的前三轮增量Native均exit0。Rust测试目标首次在旧 `mobile_terminal_contract.rs` 的 FxArchiveReceipt缺必需command_id而编译失败；只为该测试补字段。第一次补成String错误，第二次核真实Option接口改为Some，之后目标unit通过。生产FX没有改。两份失败私有日志及收据保留，不作行为红灯；当前行为原来已实现，本轮是补真实Clock合同，不伪造产品Bug red。

`final-native`真实进程exit0，但摘要提取错误依赖JSON第一个字段，在新增排序字段后summary=null/complete=false。原错误收据未覆盖；从原日志仅结构化提取contract键，核原日志SHA与当时源码指纹后保存`final-native-verified.json`。之后最终当前Native用不依赖字段排序的解析正常生成收据。真实DTO/Raw/详细日志均只在service私有，报告只引用元数据/计数/哈希，不上传。

## 完整 M3 余项与继续约束

当前只是生产月钟/原月日志/错误恢复这一主能力限定放行，完整M3/MASTER未完成。八对象非空标准来源完整跨Raw、Adapter候选/本人确认/首次对账等按已有证据逐项找实际断点，不能泛重跑已绿八对象旧组、Market包/旧v2/设备；真实官方IBKR及Token缺失只跳对应来源层。实际Android月命令、生产HTTP/真实源、完整实际月份/跨对象矩阵、正式发行签名与用户交付仍待验；不转M4或声称全部完成。

本轮全WIP保留，无reset/clean/stash/commit/push/release、安全或记忆修改，永久禁connected*AndroidTest/主手机Debug部署清数据/原AVD样本Raw注入。新断言、测试路由和开发bin入口可单独撤回；兼容字段仅撤本次测试Some，保留所有此前WIP和收据，禁止清数据回滚。动态入口修改前快照`service/m3-system-clock-01a123be-handoff-before.md`。
