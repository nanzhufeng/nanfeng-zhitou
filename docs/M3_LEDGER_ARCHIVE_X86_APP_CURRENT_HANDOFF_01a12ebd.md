# M3共享资产月档：当前x86 QA App限定通过

2026-10-12；ROOT01a08ba0只读、本writer01a12ebd。完整MASTER MC00–18/11模块/G01–24/M0–M5仍Active；仅当前x86内部Debug QA包更新，无设备/真实IBKR/正式发行。源码阶段见[共享月档交接](M3_LEDGER_ARCHIVE_CURRENT_HANDOFF_01a12ebd.md)。

## 当前UI证据与严格历史映射

新m3-current-ui-evidence.py复用真实最新共享月档小绑定e08204dc…的47个path/hash记录、101不同通过用例/0skip/TS0及5份既有Native DTO；当前单月失败20回归来自该真实结果。逐文件、日志数量与直接4输入before/after严格核对，不生成旧格式兼容JSON，不把旧月失败/catalog绑定冒充当前。

新小wrapper m3-ledger-archive-x86-build-01a12ebd.py复用旧main和原m3-bound-qa-build.py；旧mapping wrapper字节同时绑定其旧checkpoint与SHA72d5f82b…。执行原历史/QA/Native断言前缀的完整原字节，仅明确以新UI validator替换旧UI schema后缀。helper精确SHA57e6e2a5…在映射前后检查，原wrapper/底层/旧收据不改；helper属映射声明，不冒称额外加入原11监控图。

历史Native23输入仍21项逐字当前一致，2项仅已接受QA entry/manifest差异；NAV与generic Native既有EXE/DTO/source/monitor/receipt当前回核，保留原mixed主体和旧EXE/entry/DTO。未重新执行金融Native，不称新增QA target证明全部旧case。忽略.runtime QA复现债保留，未扩干净clone/CI。

先核C36.41GiB/D244.43GiB及固定D:/CodexBuildCache/nanfeng-zhitou-target；Cargo metadata经scripts/cargo.ps1 offline exit0，正常nanfeng-zhitou-app bin无required-feature、实际target文件存在。首precheck PASS、buildStarted=false；无本轮precheck失败或实际构建重试。

## 唯一实际构建与包绑定

tag ledger-archive-ui-job-app-01a12ebd-x86-64：原Vite→Cargo→SO→Gradle仅一次x86实际启动，exit0/**51.98秒**；complete/sourceStable/monitorSourcesStable=true。原6.5GiB三采样启动、3.5GiB停止、600秒、offline/jobs1/Node2048/8MiB、Job/保包检查未改。启动11995709440/12007243776/11970756608B，最低7963639808B，仅构建监控，不是手机资格采样。

kernel-job归属完整，uncertain=false，excluded/residual/Win32/cleanup为空；收据没有独立unknownInstances字段，不补造零计数。809声明生产源/596测试输入及11监控输入前后稳定且当前0diff；新LedgerBrokerArchive测试已纳入。当前Ledger0f299c22…/BrokerToken8ea16d73…/catalog6947ca1e…真实进入本轮before/after清单。复用原artifact binder精确x86单架构转换，原原件字节/ZIP范围/CRC/编译depfile/manifest/验签检查保留；实际3个JS/CSS/index.html编译输入当前0diff。声明输入及实际depfile证据，不是完整compiler图，也未独立从SO重构前台字节。

APK571908742B，SHA **35cfcdf0c3306604cd1ade5af52d6c79dbacd3ed0907940ebfcc8a6bc8d73f41**；SO **c3d286a796551826322707698d217cfff7155757f2dcc0f51c9c2a1abebfb801**，APK内SO流精确相同。manifest com.nanzhufeng.zhitou.poc.debug/version0.1.0/code1000/x86_64/debuggable；实际Android Debug cert0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，不是正式发行签名。最大未引用ZIP间隙4096B。

旧8d703b包精确保留于 `.runtime/android-identity-qa/ledger-archive-ui-job-app-01a12ebd-x86-64-previous.apk`；原generated app-x86_64-debug.apk现在为35cf，不能再按旧8d70称当前路径。此前76ef/ARM/失败/Raw/EXE/旧绑定均保留，不回写洗白。

小绑定 `.runtime/android-identity-qa/m3-ledger-archive-x86-final-binding-01a12ebd.json`，SHA **a80f29c5a270278e6be77317324c16f393498599ed069da46ce7f33994f3601c**；原build/log/checkpoint、mapping bridge、artifact binding及当前UI证据全有指纹。

## 收口

最近原JS门禁OK58.47%/effective296116，继承账不折扣；官方父terminal/真实UTC/只读整份归档hash仅刷新既有proof，权限/阈值未改。workflow HARD_ERRORS none，既有AGENTS长度软警告保留。App门禁通过不放行手机：没有ARM重建、Native合同重跑、AVD/ADB/资格采样、真实Query/官方原件对账或正式签名交付，完整M3不完成。

开始1802WIP全保，最终1803（本短交接1项）；状态修改前快照 `.runtime/android-identity-qa/m3-ledger-archive-app-before-doc-01a12ebd`。回滚仅撤本轮忽略QA wrapper/validator/binder与状态增量，保留原1802WIP和所有包/收据；需旧包时只从previous路径取回，不覆盖正在使用资产。此后停止源码/测试/构建与采样，官方terminal交ROOT独立回核，再决定下一阶段，不自派线程/微案例。

最终收口原JS OK59.59%/effective303305、proof无需刷新；当前3 UI源码及实际3 compiler输入回读0diff，最终绑定SHA仍a80f29c5…。workflow后HARD_ERRORS none，既有软警告保留。
