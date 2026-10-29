# M3 EUR 存取款：原公开确认/cold/真实DTO界面限定通过

2026-10-12；ROOT只读，唯一writer01a12d90。开始1780WIP保留，HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY。范围/状态归[PROJECT_STATUS](PROJECT_STATUS.md)，MC-14.6/14.7、MC-03/09/12/13。只补EUR Deposits/Withdrawals验收；不放行Internal Transfers、FX、Bond或完整M3。

## 结果与实现

原生产同币路由首轮即绿，没有伪造产品Bug或修改Core/Storage/Runtime/UI生产规则。只新增mobile_broker_eur_cashflow_assertions.rs与明确--eur-cashflow-source QA分支，沿现mobile-mixed-trade-source-contract同package/生产模块/原identity与OS fixture；原--mixed-trade-month断言和路径保持。原bin改前WIP按旧source hash精确保存在.runtime/android-identity-qa/m3-before-eur-01a12d90-entry.rs。

正常公开账户预览/确认建立本人USD1000、EUR10；合成Flex基币USD的两条EUR存取款+25.5/-4.25，原callback归档及ParsedRebuild。本人映射EUR/External/UTC/依据→原broker_economic_preview→取消（全财务快照不变，仅排除外层读取时钟）→新预览与真实加密pending→本人明确confirm→同token重复回执精确且只一个新cash event→EUR35.5/31.25独立常数、USD完整快照仍1000→真实释放Runtime/Vault锁再cold open/正常离线重授权→receipt/pending/全部金融持久内容/parsed与Raw metadata精确。EUR来源映射USD明确拒绝，错误锁定后仅正常重新授权继续；没有SQL关系预置、伪DTO、自动选边界或新ledger/FX语义。

Native **exit0/complete，20.5943359秒（Rust18.98秒）**，m3-eur-cashflow-01a12d90-native.json及.log；原监控/固定D缓存/offline/jobs1/子栈8MiB/Node2048/三采样6.5GiB开始/3.5停止/600秒不改，无资源重试。24声明输入/7监控依赖前后稳定并收口当前0diff；清单不等于完整deps图。

## 真实DTO消费者

新BrokerEurCashFlowNativeDto.interaction.mjs独立读取本轮完整真实Native DTO，原BrokerCashFlowNativeDto消费者不改：两条原卡cancel/明确勾选/confirm/丢回执核对和共享checkpoint；另核实际冷marker由原reader恢复、页面显示EUR、以重开后新source lease查原token回执，不再次确认。独立原币/UTC/Raw hash/owner/余额/cash event/USD不变和cold字段精确断言。Finance/private bridge仍模拟，只验证当前真实DTO到真实组件，不冒实际App IPC或手机。

最终 **5/5、0skip，1.809268秒**；每Node2048、test-concurrency=1，m3-eur-cashflow-01a12d90-ui-final-clean.log。未改生产TS，无额外TS/Core旧绿重演。NativeDTO完整187725B/SHA d4451a9b74404170e3e1859f7a4cadda79c5eab250f4bedda2e8f8f028e3c573；不输出其私有material。

UI失败真实保留：首轮repo cwd使原Vite /src入口不存在；下一独立断言误把cold后新source lease与hot pending原source混比，改为原marker整个hot/cold精确，不改生产source或Raw。cold消费者新增测试服务器一轮HMR24678冲突但5/5，关闭其不需要的HMR后最终清洁5/5。以上是驱动/断言错误，不称产品Bug或丢marker；原日志不覆盖。

## 指纹、边界与接续

权威小绑定：.runtime/android-identity-qa/m3-eur-cashflow-final-binding-01a12d90.json，当前EXE606fd0bb347581287fdf11dd058d35fb08c0457263784cb9fcf8f8a46ff22bb1及新入口明确不同于旧2a6…；旧交易Native证明应以原不可变final-binding收据+保留m3-before-eur-01a12d90-native.exe为准，保留copy hash与旧2a6完整一致。旧共用EXE路径已被新QA编译覆盖，不能继续称该路径符合旧hash；旧DTO/原收据不改。

本轮未重建App/APK、未操作AVD/ADB/设备/真实IBKR/真实资料/发行；旧ARM App complete=true/x86=false及所有PARTIAL/Raw保持。原App801声明清单因QA入口/新验收脚本变化有分类差异，不是生产App编译模块修改；旧App包不冒称本新QA场景已手机验证。完整目标保持Active。

同层fullguard/actual一致，原JS最后WARN/context60.12%/effective342863（仅context>=60%），只闭合本最小阶段；停止源码/测试/构建，官方terminal交ROOT继续下一主线，不新线程/子代理或并行Bond。小状态与交接同步，workflow前后HARD_ERRORS none；AGENTS软长度警告保留，不改全局。最终1783WIP（1780原有加两QA文件与本交接3项）。binder中当前EXE/DTO/UI test及clean log/旧保留EXE hash回读全精确。Native最低观察可用提交量7918551040B、cleanupErrors=[]/ownershipUncertain=false/已证归属残留空。回滚只撤本两新QA文件与bin新增分支/动态文档；状态改前快照m3-eur-cashflow-01a12d90-project-status-before.md。保留1780原WIP、旧Native副本和所有证据。
