唯一串行后继已创建并实核：01a0fe79-f4f5-7e91-98d1-c30d8021a333，local同真实checkout；派发前实时读主线dispatchArguments并显式model/thinking，创建后真实ID exit0 targetVerified=true；wait确认active/inProgress/errornull，已开始模型/项目核验与partial PDF独立新keys接续。前任01a0fe62-35a0-7a71-ae11-cc221635ad5b停止产品源码/测试/构建/GUI，仅文档交接，无并行编码者。后继启动/阶段/接续实时重核，不固定未来模型。权威docs/G11_PDF_MANUAL_EMPTY_PAGE_RECEIPT_20261003.md；继续G01–G24总目标和全部安全边界，先partial PDF新keys/金融未验，再跨页非连续/机构模板/持仓基金/舍入/OCR校准。以下原全部字节保留。

# G11 真实PDF手工区域及空扫描页有限闭环收据

2026-10-03；唯一编码者 `01a0fe62-35a0-7a71-ae11-cc221635ad5b`；真实 local checkout。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`，启动、实现/构建及收尾前实时读取双方实际模型/推理强度，exit0、targetVerified=true。未来设置不固定，规则仍引用 `CODEX_TASK_MODEL_POLICY.md`。没有子代理、并行coder或worktree。

对应 MC-05/06/09/12/13，领域仍为 `nanfeng_core::archive_trade_table`。本阶段补真实可渲染PDF真页缺失区域、单空页/连续空页/封面后末尾空页的本人全字段声明，以及切页/迟到解码/重载前台边界。**G11与G01–G24尚未全部完成。** 前金融收据、区域ADR、全部原件/金标/失败日志均保留。

## 行为与兼容

实际引擎红灯：两页空扫描保持冻结正文 `\n`、两页实际200×160渲染、零OCR字段，但末尾真页报“选定行不在冻结原文中”。最初验收夹具误用身份令牌得到IDENTITY_MISMATCH，修正夹具后取得该业务红灯，二者日志均保留。

核心只补冻结PDF页映射实际存在的末尾空位置，不写新原文、OCR词框或字段跨度，不改提取版本。空PDF页必须有可见冻结原渲染、明确13字段缺失、每项手工区域绑定同一真页与当前原件哈希/原图尺寸/本人值/理由。错页、越界、错hash、缺理由、超范围行拒绝；封面真实非空正文不能抹成missing。空字段raw空、双跨度null、regions空。字段确认仅保存来源，金融事务、精确金额/毫秒、schema、自然键保持。

详见 `ADR_G11_EMPTY_PDF_MANUAL_PAGE_20261003.md`。空页的本人值不表示原件有成交文字，不是OCR结果或机构证明；前台及设置功能审阅同步说明，无新增常驻入口。整图零OCR归档未完成：现有PNG归档仍要求非空文本，本轮不改变冻结校验。

实际部分缺失PDF由保留v1/v2失败PNG像素嵌入完整可渲染PDF，真渲染2048×440，经实际PDF renderer、普通EXE worker及既有透视处理，仍缺第一笔gross。独立原PNG字形金标只用于模拟本人区域/值/理由核对，不改OCR。两份各26字段、1手工真页区域，完整跨行原文仍由实际跨度覆盖；所有字段/理由核对后仅存来源。raw空/null/无OCR框保持，真PDF页为1。来源加密重开及备份恢复通过；这里的来源标识沿保留PNG来源描述，实际document是PDF、冻结format是pdf，不能称机构准确率。

部分缺失PDF复用helper的恢复`confirm/open`仍用`r.keys.clone()`：只证明隔离新恢复根与回执重开一致，不证明这两份PDF的独立新密钥恢复；不能用既有PNG金融fresh-keys结果替代，后续需补该边界。

三种空页结构通过实际PDF引擎：两页扫描无字、单页扫描无字、文字封面后末尾扫描无字。每种13个手工字段均同一实际原页；本人声明值为隔离合成案例，不证明原件含成交。来源确认/精确重试/SQLCipher重开、全新空`Arc<Keys>`独立目录恢复与恢复后重开回执一致；未触发金融确认。少一字段核对拒绝。

## 实际证据

| 层 | 结果 | `.runtime/`证据 |
|---|---|---|
| 业务红灯 | 末尾真实空页不能选择 | `g11-manual-empty-red2-native.log`；初始夹具错误保留`-red-native.log` |
| 核心邻接 | 8/8，零ignored | `g11-manual-empty-core.log` |
| 最终Native | 8/8，零ignored，43.10s；旧6+空页三案例+缺失PDF两案例 | `g11-manual-pdf-final-native.log` |
| 最终空页DOM | 3/3，零skip，6795.4707ms | `g11-manual-pdf-final-empty-dom.log` |
| 最终部分缺失PDF DOM | 2/2，零skip，7198.0417ms | `g11-manual-pdf-final-partial-dom.log` |
| 最终PNG邻接DOM | 2/2，零skip，6706.9092ms | `g11-manual-pdf-final-png-dom.log` |
| TS/普通Release | exit0；Release 2m05s | `g11-manual-empty-types.log`、`g11-manual-empty-release.log` |
| 普通guest窗口 | 实际启动、标题/句柄/响应/11nav/设置通过、回收监听0 | `g11-manual-pdf-guest-{smoke.log,page.json,window.json}` |
| 正式数据保护 | 25 path/bytes/SHA + 四正式根330 metadata零差 | `g11-manual-empty-protection-before.json`、`g11-manual-pdf-final-protection.json` |
| 工作流 | hard_errors=[] | `g11-manual-pdf-final-workflow-audit.json` |

最终新快照前缀`g11-manual-pdf-final-`：`empty-snapshots.json`三案例、`partial-snapshots.json`两案例；旧回归`native-snapshot.json`/`multiline-snapshot.json`/`actual-snapshots.json`/`multiline-actual-snapshot.json`/`manual-snapshots.json`。不要整读含原件和页图的JSON。前台7项均直接绑定这些最终新快照；自然尺寸、load事件、显示rect为HappyDOM受控模拟，不是已登录WebView像素/DPI证据。

普通Release：`D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`；60403712B；实际SHA `9871BC0525B1916E4BB96458DC22A91E9280812E192F272E22006E67876DB19D`；资源 `DA73A64007DBDEF35DC441A501C06B9CBA8E8FAA456552EAD58E217F2A86B112`，绑定`.runtime/windows-release-build.json`。本轮生产源码有变，已新建普通Release，不沿用前轮7C4CC3CF作本轮证据。15既有lib warnings、既有Cargo产物碰撞与OpenSSL PDB链接警告保留；构建exit0。

真实窗口guest根仍为`.runtime/g11-orientation-guest-01a0fca0/data`：标题“南枫智投 · 普通候选”、handle287588588、Responding=true、pid148180/helper131068、helperWindow0、窗口960×760、11nav/settings通过、停止后listeners0。没有登录、激活、FoundationProbe或本人数据操作；不能据此声称已登录PDF手工GUI验收。

旧金融回归仍明确分层：实际系统UTC对未来第二笔返回Invalid/`invalid_trade_fields_or_date_order`，金融helper以当前Runtime身份授权后使用既有execute_context固定交收后时钟；没有改系统钟、原件或生产日期门禁。最终两份金融快照位于`.runtime/g11-manual-pdf-final-financial/`。精确1000→1004.8/PnL4.8/价格5/费税-0.2、六消费者、去重/冲突/事务故障、独立Keys恢复及破坏failclosed保持；这些是隔离引擎，不是本人已登录操作。

Git起始all998/tracked205/deleted0，阶段收据创建前all1001/tracked205/deleted0；全WIP保留。固定D缓存经cargo.ps1/app.ps1，磁盘与实际target已核、jobs1/stack8388608/testthreads1，taskArgs数组、实际LASTEXITCODE及finally恢复；Node每子进程2048、单组concurrency1。没有正式数据/凭据/设备/Endpoint/生产根改动，没有四探针、清910凭据、分页放宽、明文fallback、schema5降级删表或全局记忆修改。

## 后续闭环

继续G11跨页/非连续成交字段结构、机构本人模板持久化、持仓/基金、舍入口径及OCR导入校准，再沿总审计到G24。本阶段仅证明有限同页真实PDF跨行缺失补充与空页声明，不证明任意跨页结构、同空页多笔、整图无OCR、机构准确率、本人登录Canvas/DPI、安装/发布或移动端。缺Endpoint/金融来源只阻来源验收，不跳客户端。以最新模型门禁和当前保护现场起步，不重复无源码变化的本8Native+7DOM制造进展。
