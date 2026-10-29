# M3 混合资产月档部分来源审阅：工程收口

2026-10-11 21:58 +08:00；唯一writer01a12b2a，ROOT01a08ba0只读协调。最新范围摘要归PROJECT_STATUS；版本决策归ADR_M3_MIXED_MONTH_PARTIAL_POSITIONS_20261011.md。开始1763WIP保留，收口1768项（新增证据/ADR/交接等），不删除原改动，不执行继承G03任务，不子代理/新聊天/消息ROOT。HEAD53fa319892676a462533cde44be0b2b1c0b68fde + DIRTY，codex/v00-foundation。

## 本阶段成立

原公共Runtime本人月档归档/来源Rebuild先真实red：合法未知类别使整月UnsupportedSchema拒绝。新版StandardMonth v2及持仓审阅v3保留独立unsupported_positions；严格旧API保持拒绝。共用所有持仓行限额/稳定维度去重，外账户/坏金额/坏符号/跨类别重复不变，原Raw/owner/hash不可变。

Native真实公开路径归档合成月档→本人重建→受支持八类来源各1条＋未知持仓1条→相同请求幂等回读→财务快照保真→原文件/备份只读恢复授权拒绝及返回原库→冷Runtime精确parsed回读→原正常人工费用确认唯一+0.25、不产生任何持仓交易→已确认账户下覆盖来源2行、未知数量/成本Unknown→原NAV资产链明确unsupported_source_positions/unknown→释放Runtime独占锁→新cold Runtime精确parsed与原NAV receipt回读。身份/OS钥匙/传输仅隔离合成边界，生产Runtime/Ledger/加密库真实执行，无真实IBKR、无GUI/Android IPC。

正常月档组件消费本轮真实DTO，显示支持来源、未知类别/行数/中文语义缺口、默认折叠字段；原覆盖组件消费同份真实DTO含2行及unsupported。Raw切换卸载旧私人来源，原晚回复/未知回执/旧版本相邻保持。NAV源值实际保留、Native回执Unknown及中文gap映射验证；没有声称已在Android或真实完整NAV映射表单验收。

## 最终证据

- 原Runtime命令：scripts/cargo.ps1 run --profile test --offline -p nanfeng-runtime-contracts --bin mobile-broker-source-contract --features foundation-probe -- --mixed-position-month；固定D缓存/jobs1/临时子栈8MiB。
- audited-native **exit0，20.2626319秒；Rust编译17.67秒**；原6.5GiB三采样开始/3.5GiB停止/600秒门禁，instance-bound监控本轮complete=true、无unknown/残留。日志及监控JSON：.runtime/android-identity-qa/m3-mixed-month-audited-native-01a12b2a.*。
- 当前Native二进制D:/CodexBuildCache/nanfeng-zhitou-target/debug/mobile-broker-source-contract.exe，SHA **EBA1FB96E973C7FA929D5D834E7FA3D9ECDEBBC9AC5423C6575C0306CDAC3E87**；18份声明Rust输入与最终监控哈希仍匹配，非完整依赖图。实际DTO位于service/m3-mixed-month-audited-native-01a12b2a-dto.json；管线明确standard-v2/position-review-v3，未借旧APK证明新源码。
- audited-ui **12/12、0 skip，4.3097736秒**；App目录node --max-old-space-size=2048 --test src/BrokerMonthParsedSource.interaction.mjs，两个fixture环境变量均指向本轮真实DTO；日志m3-mixed-month-audited-ui-01a12b2a.log。
- TS **exit0**，App自身typescript/bin/tsc --noEmit，Node2048；m3-mixed-month-ts-01a12b2a.log。
- 最终Core相邻 **6/6、0 ignored，9.2906827秒**：原严格持仓及标准来源合同＋原Native v1来源字节序列化/原哈希实物；m3-mixed-month-final-adjacent-01a12b2a.*。旧实物源service/m3-standard-native-01a11f52.json未改；新轻量来源fixture仅取其合成source及原hash。

## 红灯与边界

red业务22.705秒/exit101，监控complete=true。首次新版green业务失败于冷读驱动并发打开同目录，独占锁正确拒绝；只修驱动先释放，不改锁。green2业务exit0/20.115秒，但候选69992 OpenProcess.identity/0x101000/Win32 87，监控complete=false/PARTIAL、残留空；原JSON不改。后续因必要子profile版本标记修正而重编获得上述final，不为监控刷绿，不回补green2或旧x86/历史PARTIAL。

前台补覆盖驱动第一轮输入未走React原生setter导致按钮disabled；按已有驱动方式修正，产品权限不变。一次源码摘要提取过宽、两次旧DTO路径取错如实保留任务输出；未将它们当产品失败，未暴露凭据。2MiB/大量未知行负例验证原Raw/总行限制仍拒绝，未单独声称达到10000行分支。旧v1测试仅来源实物的解码/原hash，不是所有历史库或None/v1/v2/v3回执重新演练。

冷审计最后补齐：新版存在unsupported_positions时，NAV回执必须为Unknown且包含unsupported_source_positions，否则拒绝；当前正向cold真实回执通过，未单独运行重算SHA删除缺口的归档腐败负例。final-native为子profile修正后的前一绿轮，最终因必要审计约束补正再得audited-native；不覆盖前轮文件。

当前ARM/x86 QA APK仍是本修改前产物；没有App/ABI重建、AVD/ADB/connected测试、主设备、浏览器/编辑器黑窗、真实资料/凭据、发布/正式交付或全局配置/记忆修改。完整Query、基金真实类别/组对应、未知资产全部字段/交易轮廓、App正常月档/两屏/8owner/折叠和完整M3仍缺。新解析只支持原通用SUMMARY字段完整且合法的未知类别，不将其它schema错误降成partial。

## 交ROOT

状态快照m3-mixed-month-01a12b2a-project-status-before.md。原JS起始OK28.81%，末阶段OK48.29%/effective246190；父证明用官方wait_threads+真UTC刷新，计数/阈值/安全/继承账未改。ROOT后续以本阶段工程证据安排当前App里程碑构建及独立即时资格下的手机月档/折叠验收；不继续基金类别猜测或监控边角刷构建。其它来源语义缺材料只阻对应层，完整M3前不转M4/M5。本writer收口后停止源码/测试/构建和目标运行，官方terminal，等待ROOT唯一派发。

最终原JS **OK52.89% / effective286347**，实际主线/self turn_context及fullguard均sol/medium/never/全权限匹配，完整fingerprint d12700b52885ce0aa254aa4a6878ffde0ed64de8349a4afbabb3bb2f7e865906；当前WIP1768、workflow HARD_ERRORS none，AGENTS长度软警告保留未改。收口证明m3-mixed-month-closure-01a12b2a.json包含18声明Rust输入/当前exe及DTO哈希、精确cold回执；App/设备/完整M3均false。此后无源码/测试/构建或新任务。
