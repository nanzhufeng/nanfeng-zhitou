# G13 普通 Release：未持有证券机会观察至本人决定与重登

2026-10-01，MC-00/03/06/09/12/13。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、前继01a0f579-904c-7653-9c54-8f57b62a6bfa、本线程01a0f587-7820-7102-8bd6-957bdf52a704，SQLite只读重核实际均gpt-6.1-sol/medium。起始832项WIP全保，唯一编码链，无子代理/worktree/reset/clean。

## 实际问题与修复

原普通Release能正常冻结完整USD仅现金组合，但为已登记且未持有的G11P证券读取机会来源时返回“冻结汇总中没有所选标的持仓”。此错误阻断建仓前观察，不能靠新增成交补来源。公开Ledger独立1234.56仅现金样例同因红灯，见g13-unheld-source-storage-red.log。来源推导现按原冻结前缀证明未持有，返回零仓位与真实空集合指纹；零分支须验证目录/证券存在、股票/ETF类型及登记不晚于冻结知识时点。缺行情/FX/账户行、不完整范围、负仓位和分类映射门禁保持；不把未知金额补零。详见[本轮ADR](ADR_G13_UNHELD_OPPORTUNITY_SOURCE_20261001.md)。

只改identity_valuation.rs来源推导、设置功能审阅已有机会说明；新增公开回归模块和ordinary-opportunity-journey驱动/普通候选显式模式。无schema、依赖、认证、金融计算算法或新常驻按键。Valuation拥有规则，Ledger/financial_summary拥有金融来源，Journal拥有本人决定。

## 分层验证与普通产物

公开来源测试红1/1→绿1/1，重登同来源、原账户完整快照相同，未知实体/目录拒绝，空集中度库存可读。身份存储完整回归94/94、0失败、62.01秒；包含既有机会确认/来源重放/恢复/研究/决定合同。日志g13-unheld-source-storage-{red,green,regression}.log。第一次Cargo命令的--exact传参被PowerShell解释，未运行测试，随后使用唯一测试名过滤；不计作行为红灯。

固定D:/CodexBuildCache/nanfeng-zhitou-target，构建前C88.56GB/D460.53GB；scripts/app.ps1 -Mode release正常构建optimized30.74秒，exit0，TypeScript/Vite经普通构建完成。临时RUST_MIN_STACK8388608、Node每子2048MiB均finally恢复，没有第二缓存。普通schema2 EXE SHA6327D49786541EE138990D2FB29130721382D87A725B9A7B7072F77871ADA571，资源E15D49BA1B08D5463F964C8A255C69688AFAE05AA52F14C3EB4FF2A598BCCE34，3184文件独立逐文件重算；全部probe false，HEAD53fa319892676a462533cde44be0b2b1c0b68fde+dirty。没有新包/安装/外发；旧运行EXE/身份/PDF资源不覆盖。

## 正常写入与最终绿轮分别计证

复用A .runtime/g06-candidate-native-gZQYlJ/data、5962、本人73afa16fa57bc14536fa39203b377ee2。合成密码只自动读取同根保护g03-synthetic-password.txt，不输出/上传；normalActivation=false，无新身份/密钥，B不动。复用G11当前v2和G13正式DCF2d1e73849527d86004e22b6d23aec1b1，不复跑DCF。

正常组合表单明确USD与UTC时点→核完整范围总值1234.56→本人确认冻结汇总d663103a03ed57c90d29dd96a4d4de5b。修复后本人正常选择精确正式估值与原汇总→读取冻结来源零仓位→价格/Thesis/证据/财报/冷静期/预算等空项保留Unknown→明确填写未知项理由→条件预览→本人确认保存观察bb5de7f5740f40ae8a6797a784466c2d→原报告低频入口交接→本人明确应用精确机会/估值→选择原账户/上市线/观察行动，填写假设、风险、失效条件、替代与验证指标→预览/本人确认决定9b12e7b4500ec3424b4e1d408d0c585d。

四个红轮完整保留：first11.4980526秒误把“官方值Unknown”当范围总值失败，未冻结；heading25.2570875秒冻结已保存，发现上述真实零仓位来源缺口；unheld-fixed11.8396064秒机会和决定已正常保存，驱动误将较晚IPC报告指纹与较早UI报告指纹比较；report-time10.6471268秒只读驱动错误传selection.owner被严格schema拒绝。后两轮未改产品；最后驱动显式catalog/entity，并精确比较持久字段、校验各自查询时点/指纹。

最终g13-ordinary-opportunity-native-selection.log：1/1、0skip、18.6693353秒，Node总18.7566195秒。按progress精确已保存对象正常只读→保存关窗前完整快照→CloseMainWindow正常退出/子服务停止→同root同本人密码重登→正常证券/机会/Journal入口读取→正常退出停服。existingWritesFromPriorRedRun=true，不称同一绿轮首次保存。progress只保存公开合成对象，不含密码、token或密钥；已存对象不重建。

## 独立核对与边界

g13-ordinary-opportunity-independent-cross-receipt.json独立核：本轮完整估值=上一DCF绿收据正式对象；账户真相=上一DCF基线；汇总ID/指纹精确，现金/组合1234.56、所选仓位0，空持仓/市场SHA4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945。11门禁独立字面值：freshness/version_review=pass，其余unknown，状态unknown、blocks_execution_record=false，无价格/价格证据。决定冻结完整观察/计算/估值/Thesis，action=watch、sources.trades=[]、无执行关联；关窗前后整个决定及可见冻结正文精确相同。

当前报告按查询时点生成；仅request.as_of_ms和input_fingerprint属于当前报告动态字段，校验安全整数/时序及64位指纹后比较其余完整报告。决定内冻结报告不排除任何字段；不能称动态报告完整字节相同。普通收据保存两次完整当前报告与UI各自完整报告。独立资源核对前两次用了不同于PowerShell契约的排序导致不匹配且未写成功收据，读取确切排序后Python hashlib全树通过，没有重建或重跑App。

原账户1234.56/独立期初来源/事件/交易/投影保持，账户真相SHA4820c5b6c6d7214924c796efe2038c5d9d504bf89a579eab0d2696a9e4e158b8；仅snapshot.as_of_ms按安全读取时钟排除。默认330项metadata5526ca84不变；旧Release129372/4F78184B与Node2244/17365前后相同并响应。普通候选真实标题/响应/11模块、独立WebView/Node、正常关窗停止通过，最终候选匹配进程0。

本轮只证明普通Release上述隔离合成无报价机会→观察决定主链。真实报价/财报/WACC、ReadyForReview全部门禁、其他估值模型完整适用性、生产身份、OS鼠键/对话框、多DPI、安装、全草稿、长期试用未验。G13/G01–G24未整体放行。B及所有新密钥仍CredWriteW8暂跳，不清凭据/增分页/明文fallback/重建。

回滚仅撤本轮来源推导/说明/驱动/公开回归模块；动态入口前快照.runtime/g13-opportunity-before-doc-sync。保留原832WIP、A/B现场、全部研究/估值/汇总/观察/决定和红绿证据，不还原库或删除事实。下一按MC-12核真正更大缺口，优先G19普通Release市场线索/本人备注→来源审阅主链；先核实际源码和最新收据，已有绿则转其他主要能力。G15/G20真实Endpoint/凭据缺失分支暂跳，不称完成，不反复扩DCF/研究格式/Journal/通知或恢复边角。
阶段已结束，本线程停止源码/测试/构建，仅交接回核。最终837项WIP（原832+新驱动、公开回归模块、ADR、本收据、旧next原字节归档5）；workflow最终hard_errors=[]，本线程精确rollout门禁69.66%WARN。唯一后继01a0f59c-4114-7743-aa6d-6f526fc9b865已显式model=gpt-6.1-sol/thinking=medium创建；SQLite只读核原主线/本线程/后继actual一致并再次回读，wait_threads确认active/inProgress且已开始只读模型、契约与最新收据核验。没有并行编码链。
