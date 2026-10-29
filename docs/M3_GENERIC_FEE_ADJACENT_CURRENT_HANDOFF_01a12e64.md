# M3公共初始化相邻：原generic fee审阅限定通过

2026-10-12；ROOT01a08ba0只读、writer01a12e64。仅完成授权原generic fee完整相邻闭环，完整MASTER/M3保持Active，不放行手机/App/发行。开始1797WIP全部保留；没有newthread/subagent/设备/真实资料/全局配置或记忆写。

## 原行为、编译面与结果

预检确认旧Fixture::new有13处调用、7个模块。mixed/EUR没有new或public_source_fixture直接引用；旧Dividend/PIL/Interest/Cashflow直接构造Fixture，不经改动初始化。因此不按综合入口列名重复旧绿。此次只运行原native_cash_order_review，其余12个new调用点仍未放行。

唯一QA生成器机械识别完整Rust实体边界，排除字符串/Raw/嵌套注释中的括号，按原字节提取Fixture struct、send/wire/reopen/cold/prepare/snapshot/new完整方法、整个原case；9段起止字节、原/生成位置与hash逐项绑定。case SHA322426a682baa7e631bd58ae7064b9d2e501d870393b9fccc15218a3aa23255e，25个原断言全部原字节保持。不是行号切片、删失败分支或SDK浅测试。原综合入口、原assertions和public bootstrap源码未改。

窄entry直接声明原11个生产Runtime模块，复用原common身份/OS夹具和public_source_fixture；仅这两个不稳定边界为合成，其余Runtime/SDK/Vault实际执行。crates/runtime-contracts/Cargo.toml只增加mobile-generic-fee-review-contract既有foundation-probe target，生成源只在.runtime；未新增features/profile/Schema/生产算法。固定D缓存、offline/jobs1/8MiB，三采样6.5GiB启动/3.5GiB停止/600秒及原WindowsJobProcess/canonical归属不变。

Native首次真实窄编译+完整执行：exit0、24.2355835秒、complete=true、kernel-job、uncertain=false；源码26/监控9前后稳定且绑定时当前0diff，最低GMS9340891136B，无stopReason/残留/Win32/cleanup错误。原Legacy Journal夹具原样保留；取消不写、完整审阅proof与前缀、原现金1000.25→999.5、确认幂等、lock/drop Runtime/cold、receipt及全部event精确原断言通过。未改生产代码，无产品红灯或本case失败轮；准备时纠正了尚未执行的重复TOML section插入，不把它称为产品故障。

实际新DTO29525B交原BrokerCashOrderReview.interaction.mjs：node2048/串行，11/11、0skip，Node4839.2608ms、Job5.2567907秒/complete；6项输入含完整DTO与8项监控依赖当前0diff。真实组件/校验器消费，bridge模拟，不是Windows/Android App或视觉证据，没有新增消费者或生产UI。

## 证据、指纹与保护

小绑定.runtime/android-identity-qa/m3-generic-fee-final-binding-01a12e64.json，SHA442b122493f40e73dcb4b5934199f0ad549f379e0b99f8d4c58f568b246bda14；对应native/ui.log、.json及service下native-dto.json，原source-map.json与生成器/monitor/binder均保留。声明输入清单不是完整编译deps图；未造349历史输入hash。

工程债务：runtime-contracts/Cargo.toml新增target指向忽略目录内带thread tag的m3-generic-fee-adjacent-01a12e64-entry.rs，生成器m3-generic-fee-extract-01a12e64.py也仅在.runtime/android-identity-qa。本地QA验收有效；干净clone/CI默认metadata及可持续再运行尚未验证，不称持久正式QA target已交付。后续整理/必要回归时由ROOT安排，本阶段不为此重构、重跑或再改Cargo令当前26/9及6/8指纹漂移。

新QA EXE793b7537f48822dd4a5a9e53bb600d77932013284f0f06864907101ec0b8300c；新DTO103ac74266f5c20363e63b5a97747451118c96a7530b78875c6a607afd273362。原NAV EXE ef550…、DTO2edc…、原receipt SHA精确不变；x86 APK76ef…精确不变，1125 SO仅沿原绑定，不称本轮再次抽验。

旧NAV当前声明输入唯一diff为runtime-contracts/Cargo.toml，剥离唯一新增QA target后逐字匹配旧bound manifest；不能继续称旧24项当前全0diff。原NAV构建与绿receipt仍是原版本证据，旧failed/resourceStop/cleanupErrors/606/其它EXEs及APK均不改。此次没有App/ABI重建、AVD/ADB/设备资格采样、connected测试、真实IBKR、签名发行或外部应用操作。Raw/材料/私有DTO不stdout/Git/外发。

## 收口与下一步

实际ROOT turn01a12e69、本turn01a12e6e同sol/medium/never/danger-full-access；fullguard SQLite同sol/medium/never/disabled/d127…且全部匹配。原JS开始33.82%、中37.91% OK，effective174815；父证明只经官方wait/真实UTC/归档整流hash刷新，继承计数/阈值/权限不改。workflow前置HARD_ERRORS none，AGENTS软警告保留。

本最小相邻闭环完成，停止源码/测试/构建及扩case，官方terminal交ROOT复核后由其继续主线；不以一个case称13点全回归。详细未验仍包括其余12调用点、实际App IPC/手机/两屏/8owner/折叠、真实Query/旧v1实物/正式发行。

收口：原JS最终OK/context40.12%/effective193372，workflow后HARD_ERRORS none，AGENTS软警告保留；当前1798WIP（1797原有加本交接1项）。真正Cargo trace为test profile/22.72秒和本窄EXE --cash-order-review；没有另起未计数构建。PROJECT_STATUS仅替换当前首段及观察时间，原正文保留，小交接4592B（收口增补前），不无限prepend历史。

状态改前快照.runtime/android-identity-qa/m3-generic-fee-before-doc-01a12e64；回滚仅撤新增QA target、生成包装及状态增量，保留原1797WIP、所有原场景/失败/包/固定缓存和本轮证据。
