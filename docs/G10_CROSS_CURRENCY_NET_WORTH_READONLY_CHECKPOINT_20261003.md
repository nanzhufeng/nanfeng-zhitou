# G10 成功跨币负债净资产、恢复只读 FX 与实际 DTO 检查点

2026-10-03；唯一串行编码者 `01a10232-5e78-7ef3-a700-157a7235daf9`；MC-00/04/12/13。ready 后独占，真实自身 envID 模型门禁 exit0/targetVerified=true，主线和本线程动态 gpt-6.1-sol/medium。完整 G01–G24 与 G10 尚未完成。本阶段只有 storage FX 写入的恢复只读门禁改变生产行为，未改金融计算、持久化 schema、冻结版本、Native DTO 或前端生产代码。

实际源码先验：`financial_summary.rs::reporting_net_worth` 已有独立本金/应计利息、FX 和 matching asset_fingerprint 的范围净资产；Native SummaryRead 同次生成资产/净资产/FX来源，CurrencySummaryPanel 拒不匹配指纹，LiabilityOverview 已展示 FX observation/context IDs。旧 net_worth 合同同币 USD1000/110/890、缺 EUR FX Unknown 已有实现，不能称负债或净资产全部缺失。

新增公开双账户独立金标：USD现金1000+EUR现金200，USD本金100/应计10、EUR本金20/应计5；直接USD→EUR 0.9资产1100、负债124、净976。逐项核对原币本金/利息、converted amount、精确FX observation/context IDs、授权来源和资产fingerprint。迟到USD5利息业务150/记录310，知识300保持净976，新知识315为负债128.5/净971.5，冲销记录320后净976；业务145无已生效FX、知识219无已记录FX、过期FX均Unknown。拒本地权限不落FX。负债读/冲销均未创建现金，USD现金仍1000/EUR仍200。

首次 `.runtime/g10-cross-currency-net-worth-initial.log` 真正发现产品red：1/2、exit101，认证只读恢复后 `archive_fx_file` 仍成功。恢复Native已有allowlist不足以保证storage入口安全。生产 `archive_fx_file` 最前加入既有 `financial_writable()?`，无需新schema或冻结ADR；缺只读写入门禁是现有恢复合同的违例。最终 `-green.log` Release2/2、零ignored、exit0/.75秒；同Keys正常重开、认证readonly恢复及readonly重开，净资产序列化bytes、旧资产冻结完整bytes一致；拒FX/负债/冻结写入，拒FX前后完整归档历史bytes零差。没有系统凭据、真实金融资料或设备操作。

相邻公开Release：`g10-cross-currency-fx-receipt-adjacent.log` FX精确只读回执1/1/.33秒；`g10-cross-currency-summary-adjacent.log` 直接汇总、权限/过期/冲突及冻结恢复1/1/.52秒，均零ignored和exit0。固定D缓存/jobs1/stack8388608/testthreads1，未重跑31来源5480.31秒或扩大性能研究。

Native `identity_cross_currency_net_worth_tests.rs` 经真实前端finance JSON反序列化→SummaryRead，独立单账户USD1000资产/110负债直接*.9→EUR900/99/801，资产fingerprint、知识截止、FX精确IDs/来源同源；明确确认资产冻结、锁定拒读、正常离线重开、净801/债99、现金1000以及完整资产冻结历史bytes一致。`g10-cross-currency-net-worth-native-initial.log` Release1/1、零ignored、exit0/.36秒，打印实际 `G10_NET_WORTH_NATIVE` DTO供前端消费。合成Runtime/Keys不冒新Windows平台Key或本人金融GUI。

`CrossCurrencyNetWorthNative.interaction.mjs` 仅读取上述成功Native日志金融结果，实际LiabilityOverview/CurrencySummaryPanel显示801/900/99、原币本金100/利息10与精确FX IDs；人为改变asset_fingerprint只用于负向完整性输入，生产面板显示Unknown而不冒同源净资产；readonly隐藏FX写入口。最终 `-frontend-final.log` 1/1、零skip、exit0，99.489ms业务/4328.356ms总时长，Node2048/concurrency1。首次 `-frontend.log` 失败为夹具误要求Unknown区域消失，实际区域正确显示Unknown；修断言后保留初次日志，不冒产品red→green。DOM不是截图、OS输入或DPI证据。

普通Release经唯一`scripts/app.ps1 -Mode release`实际exit0/Rust34.06秒；C57.95GiB/D397.51GiB与目标EXE零进程先核，767inputs构建前后零差。新EXE `1366041FCDA5C168B6EC61FED6F8EF58A8172BCF7B2F52B8FC17DF9C91EB62C9`，resources `E63BE639D6B1CE17B2FC9E18AB4825395FB5DA2DE87125B2AFBA4244BC604C43`。5997新隔离root/先建parent，真实PID156676、标题“南枫智投 · 普通候选”、非零句柄/Responding，自有helper105452无可见窗口；finally正常关窗/定向清helper/listenersAfter0。只证明当前普通程序隔离启动，非安装升级、本人金融GUI、新Key或签名发布。

边界与下一主闭环：现有 `Frozen { id, owner, created_ms, report: Report }` **只冻结资产报告，没有NetWorthReport**；本次保留它的完整bytes，不把重算的负债冒历史冻结。当前NetWorthReport只Serialize，来源绑定仅asset_fingerprint，未具有自己的完整负债prefix冻结/重放身份。继续完整24行时优先为G10明确版本化净资产冻结需求和完整来源合同：先ADR，核现有summary audit/recovery/Native/frontend历史消费，旧schema/version和失败原bytes不升级；独立负债本金/利息+FX证据、业务/知识时间、迟到/冲销、当前/冻结双来源与资产范围绑定需一起设计。不直接给旧Frozen塞重算债务，不把当前资产fingerprint当负债可信锚，不放宽恢复floor或新增第三同库hash。第一版“其他资产”按MC真实范围，有限declared收入/基金NAV贡献已实现，不沿用旧全缺判断。

独立审计`.runtime/g10-cross-currency-net-worth-audit.py`绑定本轮source/test/log/App/checkpoint和三入口981415/151949/154663bytes完整suffix；更旧各代保持。旧G09快照31SHA/core25与25protected/330正式仍零差；旧NativeApp14SHA只有identity_client新include一行有意变化，`old_app`剥除精确该行后14项全部匹配原manifest（没有重capture旧收据）。审计helper初次误用旧manifest名称已修正，不是产品行为失败。workflow hard_errors=[]。所有WIP/原24行/历史证据保留；独立未到账金额、真实许可与准确率/本人金融GUI/发行receipt/可信锚/新KeyP0/正式签名及真实数据/外发/凭据/设备门禁保持，所有环境禁connectedAndroidTest。
