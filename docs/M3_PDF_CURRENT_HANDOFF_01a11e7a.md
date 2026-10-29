# M3 PDF 同一主结果紧凑接续（2026-10-09）

当前唯一业务owner `01a11e7a-1719-7f20-863d-d6214aa5be6c`；ROOT只读，前继01a11e64已结束。本聊不self-fork或消息ROOT。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17，M3后M4保持。下一仍是同一官方Activity PDF手动归档主要用户结果，不另拆parser/renderer微任务。当前门禁HANDOFF/context87.95/thread effective469635/2turns，父证明真实自动刷新、非审批，安全配置未改；停止新业务/测试/构建，只做安全交接。ROOT独立核验并派发后才移写权。

## 本轮实际实现

- `docs/ADR_M3_PDF_ARCHIVE_20261009.md`：现有PDFJS文字层仅Windows，不拿基础语法夹具冒手机实现。已引入并实际编译 `lopdf =0.45.0/default-features=false`，MIT/MSRV1.88，项目1.89不用升工具链；Cargo.lock变更保留。实际新依赖和完整许可/依赖树还需收口，不拿关闭defaults当完成依赖审计。
- Core `broker_pdf.rs`：直接真实PDF bytes/文字层识别；LoadOptions严格+单流2MiB限额、原件2MiB/物理stream计数32/对象4096/页64/文字200KiB/字典深度32/几何限额，拒JS/AA/OpenAction/Launch/Embedded/XFA/AcroForm等；读取不执行动作/链接。模板/声明不认证真实性。Account只能完整数字token，已处理SubAccount/尾字母；StatementPeriod只按已知首部字段/Activity Statement标题的直接日期范围识别，不全正文扫月，未知/错配隔离。**这些新边界未在最终Core合同再运行；page tree循环、加载前递归及字体/ToUnicode资源是否全被实际限额覆盖仍须核真实库代码/必要安全样例，不能声称全恶意PDF已安全验证。**
- 原Storage `broker_pdf_archives.rs`+financial migration67：原私有Ledger/SQLCipher，Raw按owner+SHA唯一，不同月份引用不重存Raw；档案按本地账户/券商账户/月/Hash幂等，v2保v1。原件SHA读取校验、metadata scope/id/字段完整性校验，预览/取消不保存，明确confirm才归档；未知PDF也只加密隔离、不算匹配。近期修复本地账户存在性（view拒不存在id，readonly读取仍允许）与完整度不评估全局入账：`archive_only:true,financially_submitted:null`，不硬编码“此月未入账”。四态仅原件/匹配档案存在，Flex空节fixture的envelope accepted不证明数字结构/解析/对账。
- 原Native `ledger.rs`四动作`broker_pdf_inspect/archive/view/read`+Response字段，mobile_identity白名单已接；原Android系统文件选择新增`broker_pdf` 2MiB/PDF，复用只在Native内存五分钟+暂停锁私人资料+重验读取。
- 原页查看：Android `financial_pdf_page` 从当前身份及原Ledger ID取原件，原前/后系统资产scope/epoch/身份复核，不接受UI任意path；FinancialFilePlugin调用独立`BrokerPdfRenderer`/`BrokerPdfRenderService`。nonexported/isolatedProcess/shared memory Parcelable fd（不写明文文件），64页/1280×1800/PNG4MiB/8秒子进程自限/10秒父取消/256MiB私有脏页检测；只隔离helper自杀，不杀App/用户进程。父验证PNG signature/IHDR/几何及scope；初始化失败已有Raw清零/close/busy复位/single done保护。**Kotlin/ARM/实际seekable共享内存fd/异常清理/服务终态完全尚未验。API27+原页，低版本保冻结文字层，不能说minSdk24全平台原页可用；不要改低限或落明文作fallback。**
- `BrokerPdfArchive.tsx` 已实际挂在Ledger原settings与portfolio（readonly可查看）；不是只传空pdf prop。BrokerTokenSettings也有可选pdf接口但Ledger走独立原域panel，避免依赖Token配置。预览/明确确认/取消/同Hash未知先读/隔离/版本/文字层与原页dialog；编辑清旧scope视图，scope变更清private状态，Actor epoch拒迟到。月份已改为导出`previousPdfMonth`按本地getFullYear/getMonth构造YYYY-MM，未再UTC截断。功能审阅新低频条目，无常驻导航。

## 已验证及严格范围

- 真red：原Core E0432缺公开broker_pdf；Storage E0599缺原Ledger方法。旧PowerShell5 IsPathFullyQualified、第一次tsc根目录路径错、两次apply_patch匹配失败均辅助错误，不业务red。前者已改pwsh，tsc随后用app本地node_modules路径成功。旧失败保留日志/tool，不改生产配置救绿。
- `m3-pdf-01a11e7a-bounded-green.json` Core 1pass（12.01s/min5572608000B），真实synthetic PDF提取/account/month/wrong/unknown，真实性false。**早于SubAccount、完整suffix、body-range与扫描限额后续修复，不消费当前全Core source。** 后续Core合同已加三边界但未再跑。
- `m3-pdf-01a11e7a-storage-implementation.json` 1pass（109.58s/min5334491136B）隔离SDK loop；`storage-complete.json` 1pass（5.01s/min8232325120B）matched PDF/pdf_only/both/flex_only/neither+raw/archives备份readonly全对象+原账户快照不变。**complete早于本地账户存在性/flex_only改真实第二账户/financially_submitted:null及broker_pdf_record accessor，不能冒当前SDK最终green。**
- 本轮最后一次app本地 `node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit` exit0，消费当前已挂载UI及previousPdfMonth本地年月修复。ROOT随后独立读取当前函数并验证本地月份3cases绿；这仅是实际函数，未冒原页面/实际App链。Node路径错误非内存故障，未跑旧零账户失控测试。PNG validator属于Kotlin，类型检查不证明它。
- **尚无新Native合同执行、组件公开入口/Unknown保存/月份时区验证、Kotlin编译、ARM、新QA/嵌入、实际App/真实官方PDF/正式发行。** 旧PIL SDK/Native/Core/consumer/ARM/QA证据只对原相同输入复用，5506等旧包不绑定PDF新源码。

## 下一条主线动作

先核实际当前源码/下面风险；修复同一必需边界，使用已有Core/原Ledger合同完成一次当前完整测试（含真实第二scope/four-state/backup readonly及账户suffix/正文range），原SDK/Native公开通道消费真实PDF原件和完整metadata，再原Ledger settings/portfolio挂载组件合同：本地2026-10-09应默认2026-09、系统PDF选择后重验、识别→取消无写→明确保存→读回同Hash/版本/四态、readonly viewer/迟到和未知先核。不要反复跑原PIL绿历史。原Android importer和隔离viewer做必要Kotlin/ARM及一次相同生产输入的绑定QA/真实嵌入收口；安装/实际App只在fresh原17owner baseline和原AVD资源门禁允许后。

还须核：Core get_pages/reference/font解压资源与unsafe文档viewer拒绝；Parent PNG动画/额外chunk安全（当前仅signature/IHDR，无完整PNG结构验证）；renderer初始化异常、输出close及isolated UID约束；source preview跨scope/stale（当前SDKsource_stamp原vault，不额外Runtime epoch token，UI scope已清）；PDF metadata broker/manual origin及download时间应准确，不把archived_ms当实际下载。UI当前classification英文应本地化；完整错误/取消数据保留和真实页面实际可见待验。

## 永久保真与外部边界

原AVD emulator5580已closed、RAM4096/heap576/原Duserdata/no snapshots；start free commit13420441600B不降，fresh17owner全基线先于升级，禁止向原AVD注synthetic Raw。OPPO不Debug/仪器/部署/卸载/清数据，所有connected*AndroidTest禁止。固定Dtarget/jobs1、Native start6.5GiB/UI5.5/stop3.5、Node每子2048串行；不扩堆/pagefile/全局Rustflags/复制cache。C曾实核27.8GB、D336GB，新的大型操作须fresh再核。

旧APK5506/70b7/4e69/627保护，原AVD安装仍627，AndroidDebug不是formal issuer；不安装这些旧包冒PDF当前、不自签/索口令/发布。真实PDF未提供只阻真实来源层；synthetic fixtures永远不冒官方或真实金融事实。邮件OFF、不网页登录、不点击外部链接、不新真实账户/Provider。WIP初始1511保留，无reset/stash/commit/push/release，无改Codex DB/config或记忆。完整M3八对象、跨Raw、普通负股息/实钟expiry、MC17/M4M5及MASTER未完成。
