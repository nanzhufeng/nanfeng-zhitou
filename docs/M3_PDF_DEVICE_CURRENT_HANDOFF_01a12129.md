# M3 原 owner 保真与 PDF 设备闭环（2026-10-10）

ROOT `01a08ba0-6c5c-7be1-939c-23b22d970eac` 已转移唯一业务写权给 fresh non-fork `01a12129-4365-7950-8829-3f8c7479b46b`；ROOT 只读。写权保持到 ROOT 官方核实 idle 并明确转移。本轮不创建后继，不消息 ROOT。完整 MASTER MC00–18／11模块／G01–24／M0–M5／MC17 保持，完整 M3 后 M4。

前继交接 `M3_MIXED_PIL_CURRENT_HANDOFF_01a120e0.md` 与 closure 不改；原 fresh 诊断不覆盖。本轮权威收据 `.runtime/android-identity-qa/m3-pdf-device-01a12129-closure.json`。原 ROOT/SELF model guard 和原 SELF context_gate 保持，不继承父预算，不用 adapter，不改阈值或安全配置。

## 当前已闭合结果

- 原 OS 已解锁，但资产 lease 未授权。正常“验证并读取已授权身份”拉起 SystemUI 后，以原 service 私有 QA 凭据完成独立 App 资产挑战，读到原 1 个授权身份；正常离线进入原身份。之前 profiles0 是系统锁定时的保护性空响应，不能推断数据丢失。
- 原 627 安装包取得 17 named finance 与 private／account ordinary／guest／AI／configuration／broker 全基线，完整响应仅存 service。保数据同 QA signer 覆盖 5306，实际 base.apk 哈希与 firstInstallTime 核实；安装后、再次冷启动及最终当前包均做 8 类 owner 全量比较。原始响应非逐字节相等，查询投影／派生 fingerprint／broker-generation source stamp／新 null 字段按精确路径另列；原持久资料无未解释差异，完整源码证据绑定。不能用金融投影豁免其他 owner。
- 经真实系统文件选择器选择 **677B 无金融内容软件验收 PDF**，重验原资产授权后读取。未知模板保持 unrecognized、matched=false、authenticity_verified=false；正常确认加密隔离候选，仅新增 1 份样本 PDF 档案，没有金融事实提交或新账户／身份。ID、完整档案 metadata、原 owner 与原件 hash 前后精确；不把它称为官方 IBKR 材料。
- 原页设备真实 red 为 `PDF_VIEW_FAILED`。临时安全诊断定位到 service input 阶段；worker 在 Handler 返回后读回已被 Looper 回收的 Message。最小生产修复只改 `BrokerPdfRenderService.kt`：Handler 返回前保存请求 Bundle 与页码，worker 不再持有 Message。全部临时生产日志移除，parent renderer 恢复原字节。
- 同一档案／owner／Raw hash 的原 native seam red→green，真实 UI PNG 918×1188、1页。实际采到 App UID10209／隔离 service UID99009，service 结束、parent PDF SharedMemory FD 最后采样0。外屏412和内屏842实际 PNG 解码、无页面横向溢出，联系表已视觉检查，private 证据不复制到公开日志。
- 正常锁定后旧档案原页拒绝，私有查看树消失。实际 service 已开始、native Promise 未完成时正常锁定，请求拒绝且不返 PNG。首探针只接受 ASSET_ACCESS_CHANGED 太窄；parent epoch 检查先拒绝，经原 Rust mapper 返回 PDF_VIEW_FAILED。首记录与依据另存，不重写失败为绿。此证明仅覆盖本次实际时序，不穷举所有竞态。
- x86 Kotlin-only 编译／打包 fixed 通过（21.68s，min5848858624B，原 stop3.5GiB 未触发），复用原 Rust 与全部嵌入字节；当前 ARM Kotlin compile 通过（27.03s，min6178091008B），不是 ARM 设备运行。没有新 Rust 编译、重复收益微合同或 connected*AndroidTest。

## 唯一当前 QA 及现场

当前 APK `apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/x86_64/debug/app-x86_64-debug.apk`：562193110B，SHA `0be8d5d1af886c6eb360b40eceebfa3d324d50f3419822bb35d58b63271c00c7`；实际已安装相同 bytes，firstInstallTime 仍 `2026-10-05 05:10:19`。

原 Native／嵌入 `.so` SHA `bc7868dbc76a2b4b1cca03f416ad06147b3b25a90a24be75dd6b756ce17fb760`；QA signer `0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3`，Android Debug，**不是正式签名交付**。当前 fixed 声明767生产输入0差；相较5306只差1项 shared Kotlin service，清单不是执行依赖图。原5306保护于 `m3-before-render-diagnostic-01a12129.apk`，此前各旧包保持。

原 AVD `NanfengZhitou_Fold_API35`／emulator-5580／qemu185172 持续运行，原 D userdata、RAM4096、heap576、no-snapshot-load/save 没改变。当前内屏，App PID6921。进行中 lease 检查后已通过一次正常资产挑战恢复原 owner；未重启／关闭／清空 AVD，未重复 OS 解锁，未操作主手机。固定D缓存／单worker／原资源门槛保持，临时 N: 别名已回收。

收口时原 SELF gate 为 WARN（effective_tokens>=500000，当前精确数值见 closure），不是审批或暂停；不扩张修复下一 Terminal red。本轮结束 idle 等 ROOT 官方核实接续写权。最后页面是内屏市场，原 owner 已授权；UI 有实际终端读取错误，不能将其标成全部功能已通过。

## 保留的辅助失败

- 首次安装后的 WebView socket 尚未就绪；只等原进程，没有重复启动／安装。
- 原 cold helper 把启动中的 pidof exit1 当失败，后续 shell 管线未及时停止；实际已冷启动新PID4822，随后核就绪并逐步恢复，不重复启动。失败作为夹具时序保存，不冒生产修复。
- Kotlin-only diagnostic 实际 Gradle SUCCESS，但辅助验证误以为 APK 只有一份 native `.so`，忽略原 OCR `.so`；只修验证并核正确 Rust entry，没有重编补绿。该轮 minimum 未落收据，明确 unavailable；fixed 完整资源收据可用。
- 首分类遗漏 term-deposit snapshot 查询路径，原7项未解释记录保留；沿原 TermDepositRead 的 snapshot=ledger.read(now) 核实后用独立 v2 收据，不泛化删除字段。
- 原 PDF service ps NAME 匹配漏掉隔离进程完整名字；改 ARGS 后实际捕获 distinct UID，不用未观察到冒“服务未启动”。

## 后续

当前原 owner／同签安装／PDF 设备及两屏结果已经闭合，**完整 M3 与 MASTER 没完成**。预算收口前又定位了下一项真实平台 red，权威 `.runtime/android-identity-qa/m3-market-entry-01a12129-read-ready.json`：正常市场入口“读取账户持仓与行情状态”实际显示错误；原 native `terminal` 请求返回 `ANDROID_OPERATION_UNAVAILABLE`、finance/terminal absent。原 selected account／身份有效，没有导入行情 Raw 或请求供应商。初次读按钮在账户选择异步读取中 disabled，夹具过早点击失败；待同一按钮可用后正常点击，不把此时序失败当产品根因。

源码断点为 `mobile_identity.rs` 的原 Finance operation 路由：现有白名单没有 `Terminal`；既有 `ledger.rs` 的 Terminal 分支和 `TerminalPanel.tsx`／`terminalRead.ts` 已有公开读路径及账户／币种回包检查。这个平台路由缺口与缺真实外部报价材料分开；不是添加假行情即可通过。

下一主要结果先沿该真实 red 恢复原 Android read-only terminal 路径：以原公开 mobile Runtime seam 加针对性行为合同，保持现有身份授权／owner／lease／币种防串账，不能泛化开放全部 Finance 命令。不注 Raw 到原 AVD，不新建账户或身份，不改原收益公式。Native 源变化须真实新包再验证原入口；大型 Rust/App 构建不得与原 AVD 并行，若需要切资源须先满足完整状态保持政策，不能盲关 AVD或降门槛。然后继续完整 M3 月度链未覆盖的真实平台断点；不要重做已绿收益微合同、重建当前包加计数或新增第二账本。

真实官方 IBKR／首次真实对账、剩余完整 M3 八对象及跨 Raw／实际时钟合同、MC17 真实服务与正式签名仍分别待验；缺外部真实材料只跳该层，不造材料、身份、恢复或持久数据以冒基线。完整 M3 后才 M4。永久禁 connected*AndroidTest／主设备 Debug；无 reset／clean／stash／commit／push／release／安全配置／记忆修改。所有 DTO／Raw／原件／恢复材料仅 service 私有，stdout 只 keys／counts／hashes／布尔。
